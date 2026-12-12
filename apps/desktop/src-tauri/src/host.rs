//! État de l'hôte : réglages, statut, totaux et abonnés aux instantanés.
//!
//! Les verrous de ce module ne sont jamais pris par le thread du hook : les réglages lui
//! parviendront par valeurs atomiques (WCL-031), les décisions par la file SPSC.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tauri::ipc::Channel;

use crate::contract::{
    AppState, Config, ConfigError, ConfigPatch, Cps, EngineState, HostMessage, MinecraftState,
    SNAPSHOT_HZ, SessionTotals, Snapshot, Status,
};

/// Verrouille sans paniquer : un thread mort en tenant le verrou ne doit pas arrêter l'hôte.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// État partagé de l'hôte, géré par Tauri (`app.manage`).
pub struct Host {
    config: Mutex<Config>,
    enabled: AtomicBool,
    status: Mutex<Status>,
    totals: Mutex<SessionTotals>,
    session_start: Mutex<Instant>,
    subscribers: Mutex<Vec<Channel<HostMessage>>>,
    last_sent_cps: Mutex<Option<Cps>>,
}

impl std::fmt::Debug for Host {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Host")
            .field("config", &*lock(&self.config))
            .field("enabled", &self.enabled.load(Ordering::Relaxed))
            .field("status", &*lock(&self.status))
            .field("subscribers", &lock(&self.subscribers).len())
            .finish_non_exhaustive()
    }
}

impl Host {
    pub fn new(elevated: bool) -> Self {
        Self {
            config: Mutex::new(Config::default()),
            // Le limiteur démarre actif (réglage « Filtrage au lancement », WCL-028).
            enabled: AtomicBool::new(true),
            status: Mutex::new(Status {
                engine: EngineState::Active,
                minecraft: MinecraftState::NotDetected,
                elevated,
                injected_clicks_seen: false,
            }),
            totals: Mutex::new(SessionTotals::default()),
            session_start: Mutex::new(Instant::now()),
            subscribers: Mutex::new(Vec::new()),
            last_sent_cps: Mutex::new(None),
        }
    }

    pub fn state(&self) -> AppState {
        AppState {
            config: *lock(&self.config),
            status: lock(&self.status).clone(),
            totals: *lock(&self.totals),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        }
    }

    /// Valide et applique une modification ; les réglages restent inchangés en cas de refus.
    pub fn set_config(&self, patch: &ConfigPatch) -> Result<Config, ConfigError> {
        let mut config = lock(&self.config);
        let next = config.apply(patch)?;
        *config = next;
        Ok(next)
    }

    /// Active ou coupe le limiteur. Le hook sera installé ou retiré ici à partir de WCL-031.
    pub fn set_enabled(&self, enabled: bool) -> Status {
        self.enabled.store(enabled, Ordering::Release);
        let engine = if enabled {
            EngineState::Active
        } else {
            EngineState::Stopped
        };
        self.update_status(|s| s.engine = engine)
    }

    /// Remet les totaux à zéro. La fenêtre d'une seconde du moteur n'est pas touchée.
    pub fn reset_stats(&self) -> SessionTotals {
        let mut totals = lock(&self.totals);
        *totals = SessionTotals::default();
        *totals
    }

    /// Ajoute un abonné ; il reçoit tout de suite le statut, puis les instantanés.
    pub fn subscribe(&self, channel: Channel<HostMessage>) {
        let status = lock(&self.status).clone();
        if channel.send(HostMessage::Status(status)).is_ok() {
            lock(&self.subscribers).push(channel);
            // Le prochain instantané part même si rien n'a bougé : le nouvel abonné doit l'avoir.
            *lock(&self.last_sent_cps) = None;
        }
    }

    /// Modifie le statut et le pousse aux abonnés s'il a changé.
    pub fn update_status(&self, change: impl FnOnce(&mut Status)) -> Status {
        let (before, after) = {
            let mut status = lock(&self.status);
            let before = status.clone();
            change(&mut status);
            (before, status.clone())
        };
        if before != after {
            self.broadcast(&HostMessage::Status(after.clone()));
        }
        after
    }

    /// Construit l'instantané courant. Les appuis viendront du thread de statistiques (WCL-031).
    fn snapshot(&self) -> Snapshot {
        let t_ms = lock(&self.session_start).elapsed().as_secs_f64() * 1000.0;
        Snapshot {
            t_ms,
            cps: Cps::default(),
            clicks: Vec::new(),
            totals: *lock(&self.totals),
        }
    }

    /// Un tour de la boucle d'instantanés : envoie si quelque chose a changé.
    pub fn pump_once(&self) {
        if lock(&self.subscribers).is_empty() {
            return;
        }
        let snap = self.snapshot();
        let mut last = lock(&self.last_sent_cps);
        if snap.clicks.is_empty() && *last == Some(snap.cps) {
            return;
        }
        *last = Some(snap.cps);
        drop(last);
        self.broadcast(&HostMessage::Snapshot(snap));
    }

    /// Envoie à tous les abonnés et oublie ceux dont la fenêtre a été détruite.
    fn broadcast(&self, msg: &HostMessage) {
        lock(&self.subscribers).retain(|ch| ch.send(msg.clone()).is_ok());
    }
}

/// Cadence les instantanés : deux envois sont toujours séparés d'au moins `1 / SNAPSHOT_HZ`.
#[derive(Debug)]
pub struct Pacer {
    period: Duration,
    next: Instant,
}

impl Pacer {
    pub fn new(start: Instant) -> Self {
        Self {
            period: Duration::from_secs(1) / SNAPSHOT_HZ,
            next: start,
        }
    }

    /// Instant du prochain envoi, jamais moins d'une période après le précédent. Après un retard
    /// (veille de Windows, thread retenu), la cadence repart de `now` sans rattraper.
    pub fn next_deadline(&mut self, now: Instant) -> Instant {
        self.next = if now > self.next + self.period {
            now
        } else {
            self.next + self.period
        };
        self.next
    }
}

/// Démarre le thread d'instantanés. Il vit autant que l'application.
pub fn spawn_pump(app: tauri::AppHandle) {
    use tauri::Manager;
    let spawned = std::thread::Builder::new()
        .name("wcl-snapshots".into())
        .spawn(move || {
            let mut pacer = Pacer::new(Instant::now());
            loop {
                let deadline = pacer.next_deadline(Instant::now());
                if let Some(wait) = deadline.checked_duration_since(Instant::now()) {
                    std::thread::sleep(wait);
                }
                app.state::<Host>().pump_once();
            }
        });
    if let Err(err) = spawned {
        eprintln!("thread d'instantanés non démarré : {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pacer_never_exceeds_thirty_per_second() {
        let start = Instant::now();
        let mut pacer = Pacer::new(start);
        let period = Duration::from_secs(1) / SNAPSHOT_HZ;
        let mut last = start;
        // Appels en avance, pile à l'heure et en retard : l'écart reste au moins d'une période.
        for i in 0..200u32 {
            let now = start + Duration::from_millis(u64::from(i % 7) * 9 + u64::from(i) * 20);
            let next = pacer.next_deadline(now);
            assert!(
                next >= last + period || i == 0,
                "écart trop court au tour {i}"
            );
            assert!(next >= now || next + period > now);
            last = next;
        }
        // Sur une seconde pile d'appels immédiats, au plus 30 échéances.
        let mut pacer = Pacer::new(start);
        let count = (0..100)
            .map(|_| pacer.next_deadline(start))
            .take_while(|d| *d <= start + Duration::from_secs(1))
            .count();
        assert!(
            count <= SNAPSHOT_HZ as usize,
            "{count} échéances en une seconde"
        );
    }

    #[test]
    fn pacer_restarts_after_a_long_delay() {
        let start = Instant::now();
        let mut pacer = Pacer::new(start);
        let late = start + Duration::from_secs(5);
        assert_eq!(pacer.next_deadline(late), late);
    }

    #[test]
    fn rejected_config_keeps_the_previous_one() {
        let host = Host::new(false);
        let before = host.state().config;
        let err = host
            .set_config(&ConfigPatch {
                limit: Some(0),
                ..ConfigPatch::default()
            })
            .unwrap_err();
        assert_eq!(err.field, "limit");
        assert_eq!(host.state().config, before);
        let ok = host
            .set_config(&ConfigPatch {
                limit: Some(12),
                ..ConfigPatch::default()
            })
            .unwrap();
        assert_eq!(ok.limit, 12);
        assert_eq!(host.state().config.limit, 12);
    }

    #[test]
    fn enable_and_reset() {
        let host = Host::new(false);
        assert_eq!(host.set_enabled(false).engine, EngineState::Stopped);
        assert_eq!(host.set_enabled(true).engine, EngineState::Active);
        assert_eq!(host.reset_stats(), SessionTotals::default());
    }
}
