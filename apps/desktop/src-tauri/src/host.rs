//! État de l'hôte : réglages, statut et abonnés aux instantanés.
//!
//! Les verrous de ce module ne sont jamais pris par le thread qui écoute la souris : les réglages
//! lui parviennent par valeurs atomiques, les décisions reviennent par la file de `mouse-input`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::session::{Session, engine_reason, input_settings};

use tauri::ipc::Channel;

use crate::contract::{
    AppState, Button, Config, ConfigError, ConfigPatch, Cps, EngineState, HostMessage,
    MinecraftState, Platform, Preferences, PreferencesPatch, Reason, SNAPSHOT_HZ, Snapshot, Status,
    TrialPress,
};

/// Écart entre deux essais tant que l'autorisation du système manque.
const PERMISSION_RETRY: Duration = Duration::from_secs(2);

/// Écrit le démarrage automatique ; remplacé dans les tests pour ne pas toucher au système.
type AutostartWriter = fn(bool) -> Result<(), String>;

/// Verrouille sans paniquer : un thread mort en tenant le verrou ne doit pas arrêter l'hôte.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// État partagé de l'hôte, géré par Tauri (`app.manage`).
pub struct Host {
    config: Mutex<Config>,
    preferences: Mutex<Preferences>,
    autostart_writer: AutostartWriter,
    /// Dossier où les réglages sont enregistrés ; `None` : rien n'est écrit (tests).
    store: Option<PathBuf>,
    enabled: AtomicBool,
    status: Mutex<Status>,
    session: Mutex<Session>,
    subscribers: Mutex<Vec<Channel<HostMessage>>>,
    last_sent_cps: Mutex<Option<Cps>>,
    /// CPS de la dernière seconde au dernier tour de la boucle, pour la zone de notification.
    live_cps: Mutex<Cps>,
    trial: Mutex<Trial>,
    next_try: Mutex<Instant>,
}

/// Zone d'essai : une instance du moteur à part, sans lien avec la souris filtrée.
#[derive(Debug, Default)]
struct Trial {
    limiter: cps_engine::Limiter,
    /// Dernier instant reçu ; un instant plus ancien (fenêtre rechargée) remet le moteur à zéro.
    last_t_ms: f64,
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
    pub fn new(config: Config, preferences: Preferences, store: Option<PathBuf>) -> Self {
        Self {
            config: Mutex::new(config),
            preferences: Mutex::new(preferences),
            autostart_writer: crate::autostart::set,
            store,
            enabled: AtomicBool::new(true),
            status: Mutex::new(Status {
                engine: EngineState::Starting,
                minecraft: MinecraftState::NotDetected,
                minecraft_version: None,
                game_out_of_reach: false,
                update: None,
            }),
            session: Mutex::new(Session::new()),
            subscribers: Mutex::new(Vec::new()),
            last_sent_cps: Mutex::new(None),
            live_cps: Mutex::new(Cps::default()),
            trial: Mutex::new(Trial::default()),
            next_try: Mutex::new(Instant::now()),
        }
    }

    /// Décide un front de la zone d'essai avec les réglages en vigueur, comme en jeu, mais dans
    /// une instance du moteur à part : rien n'entre dans les CPS affichés.
    /// `None` pour un relâchement (toujours transmis) ou un instant invalide.
    pub fn trial_press(&self, press: &TrialPress) -> Option<Reason> {
        if !press.t_ms.is_finite() {
            return None;
        }
        let config = *lock(&self.config);
        let settings = input_settings(&config).engine;
        let (button, limited) = match press.button {
            Button::Left => (cps_engine::Button::Left, config.left_button),
            Button::Right => (cps_engine::Button::Right, config.right_button),
        };
        let mut trial = lock(&self.trial);
        if press.t_ms < trial.last_t_ms {
            trial.limiter.reset();
        }
        trial.last_t_ms = press.t_ms;
        if !press.down {
            trial.limiter.on_release(button, press.t_ms);
            return None;
        }
        // Limiteur désactivé ou bouton hors limitation : en jeu, l'appui passerait sans filtre.
        if !self.enabled.load(Ordering::Acquire) || !limited {
            return Some(Reason::Passed);
        }
        engine_reason(trial.limiter.on_press(button, press.t_ms, &settings))
    }

    pub fn preferences(&self) -> Preferences {
        *lock(&self.preferences)
    }

    /// Applique une modification des préférences, puis l'enregistre. Le démarrage automatique est
    /// écrit d'abord : un refus du système laisse tout inchangé.
    pub fn set_preferences(&self, patch: &PreferencesPatch) -> Result<Preferences, ConfigError> {
        let mut preferences = lock(&self.preferences);
        let next = preferences.apply(patch);
        if next.autostart != preferences.autostart {
            (self.autostart_writer)(next.autostart).map_err(|err| {
                ConfigError::new(
                    "autostart",
                    format!("Le démarrage automatique a été refusé : {err}"),
                )
            })?;
        }
        *preferences = next;
        if let Some(dir) = &self.store
            && let Err(err) = crate::store::save(dir, &next)
        {
            eprintln!("préférences non enregistrées : {err}");
        }
        Ok(next)
    }

    pub fn state(&self) -> AppState {
        let t_ms = lock(&self.session).now_ms();
        AppState {
            config: *lock(&self.config),
            preferences: *lock(&self.preferences),
            status: lock(&self.status).clone(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            platform: Platform::CURRENT,
            t_ms,
        }
    }

    /// Valide et applique une modification, puis l'enregistre ; les réglages restent inchangés en
    /// cas de refus. Un échec d'écriture n'annule pas le réglage : il s'applique pour la session.
    pub fn set_config(&self, patch: &ConfigPatch) -> Result<Config, ConfigError> {
        let mut config = lock(&self.config);
        let next = config.apply(patch)?;
        *config = next;
        if let Some(dir) = &self.store
            && let Err(err) = crate::store::save(dir, &next)
        {
            eprintln!("réglages non enregistrés : {err}");
        }
        drop(config);
        lock(&self.session).apply(&next);
        self.refresh_status();
        // La zone de notification change aussi le mode : la fenêtre ouverte doit le voir.
        self.broadcast(&HostMessage::Config(next));
        Ok(next)
    }

    /// Active le limiteur, ou le coupe : la souris n'est alors plus écoutée du tout.
    pub fn set_enabled(&self, enabled: bool) -> Status {
        self.enabled.store(enabled, Ordering::Release);
        {
            let mut session = lock(&self.session);
            if enabled {
                // Depuis l'erreur (écoute perdue, relance échouée), activer relance l'entrée.
                if lock(&self.status).engine == EngineState::Error {
                    session.stop();
                }
                let config = *lock(&self.config);
                session.start(&config);
                if let Some(err) = session.start_error() {
                    eprintln!("limiteur non démarré : {err}");
                }
            } else {
                session.stop();
            }
        }
        self.refresh_status()
    }

    /// Statut, réglages et CPS de la dernière seconde, pour la zone de notification.
    pub fn live(&self) -> (Status, Config, Cps) {
        (
            lock(&self.status).clone(),
            *lock(&self.config),
            *lock(&self.live_cps),
        )
    }

    /// Dossier des réglages, absent en test.
    pub fn store_dir(&self) -> Option<&std::path::Path> {
        self.store.as_deref()
    }

    /// Arrêt de l'application : rend la souris au système.
    pub fn shutdown(&self) {
        lock(&self.session).stop();
    }

    /// L'autorisation a pu être accordée dans les réglages du système : nouvel essai toutes les deux
    /// secondes, sans action du joueur.
    fn retry_after_permission(&self) {
        if lock(&self.status).engine != EngineState::NeedsPermission {
            return;
        }
        let now = Instant::now();
        let mut next_try = lock(&self.next_try);
        if now >= *next_try {
            *next_try = now + PERMISSION_RETRY;
            let config = *lock(&self.config);
            lock(&self.session).start(&config);
        }
    }

    /// Recalcule l'état du moteur et de Minecraft, et le pousse s'il a changé.
    fn refresh_status(&self) -> Status {
        let enabled = self.enabled.load(Ordering::Acquire);
        let scope = lock(&self.config).scope;
        let (engine, game) = {
            let mut session = lock(&self.session);
            let now = session.now_ms();
            (
                session.engine_state(enabled, scope, now),
                session.game().clone(),
            )
        };
        self.update_status(|s| {
            s.engine = engine;
            s.minecraft = game.state;
            s.minecraft_version = game.version;
            s.game_out_of_reach = game.out_of_reach && enabled;
        })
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

    /// Vide la file de l'entrée et construit l'instantané courant.
    fn snapshot(&self) -> Snapshot {
        let mut session = lock(&self.session);
        let clicks = session.collect();
        let t_ms = session.now_ms();
        Snapshot {
            t_ms,
            cps: session.cps(t_ms),
            clicks,
        }
    }

    /// Un tour de la boucle d'instantanés : vide la file de l'entrée (même sans abonné, pour que les
    /// CPS de la zone de notification restent justes), met le statut à jour, envoie si quelque chose a
    /// changé.
    pub fn pump_once(&self) {
        let snap = self.snapshot();
        *lock(&self.live_cps) = snap.cps;
        self.retry_after_permission();
        self.refresh_status();
        if lock(&self.subscribers).is_empty() {
            return;
        }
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
    /// (veille, thread retenu), la cadence repart de `now` sans rattraper.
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

    fn host() -> Host {
        Host::new(Config::default(), Preferences::default(), None)
    }

    #[test]
    fn rejected_config_keeps_the_previous_one() {
        let host = host();
        let before = host.state().config;
        let limit = |limit| {
            host.set_config(&ConfigPatch {
                limit: Some(limit),
                ..ConfigPatch::default()
            })
        };
        assert_eq!(limit(9).unwrap_err().field, "limit");
        assert_eq!(host.state().config, before);
        assert_eq!(limit(12).unwrap().limit, 12);
        assert_eq!(host.state().config.limit, 12);
    }

    #[test]
    fn autostart_goes_through_the_system_first() {
        let mut host = host();
        host.autostart_writer = |on| {
            if on {
                Err("accès refusé".into())
            } else {
                Ok(())
            }
        };
        let err = host
            .set_preferences(&PreferencesPatch {
                autostart: Some(true),
                close_to_tray: Some(false),
                ..PreferencesPatch::default()
            })
            .unwrap_err();
        assert_eq!(err.field, "autostart");
        // Refus du système : rien n'a changé, pas même l'autre champ.
        assert_eq!(host.preferences(), Preferences::default());
        let next = host
            .set_preferences(&PreferencesPatch {
                check_updates: Some(false),
                ..PreferencesPatch::default()
            })
            .unwrap();
        assert!(!next.check_updates);
        assert_eq!(host.state().preferences, next);
    }

    #[test]
    fn every_change_is_saved() {
        let dir = std::env::temp_dir().join(format!("wcl-host-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let host = Host::new(Config::default(), Preferences::default(), Some(dir.clone()));
        let config = host
            .set_config(&ConfigPatch {
                mode: Some(crate::contract::Mode::Debounce),
                debounce_ms: Some(20),
                ..ConfigPatch::default()
            })
            .unwrap();
        let saved = crate::store::load::<Config>(&dir).value;
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(saved, config);
    }

    #[test]
    fn trial_zone_uses_the_current_settings() {
        let host = host();
        let trial = |button, down, t_ms| host.trial_press(&TrialPress { button, down, t_ms });
        host.set_config(&ConfigPatch {
            mode: Some(crate::contract::Mode::Debounce),
            debounce_ms: Some(20),
            ..ConfigPatch::default()
        })
        .unwrap();
        assert_eq!(trial(Button::Left, true, 1000.0), Some(Reason::Passed));
        assert_eq!(trial(Button::Left, false, 1060.0), None);
        assert_eq!(trial(Button::Left, true, 1063.0), Some(Reason::Bounce));
        assert_eq!(trial(Button::Left, true, 1200.0), Some(Reason::Passed));
        // Clic droit hors limitation par défaut, comme en jeu.
        assert_eq!(trial(Button::Right, true, 1201.0), Some(Reason::Passed));
        assert_eq!(trial(Button::Right, true, 1202.0), Some(Reason::Passed));
        // Fenêtre rechargée : ses instants repartent de zéro, le moteur d'essai aussi.
        assert_eq!(trial(Button::Left, true, 5.0), Some(Reason::Passed));
        assert_eq!(trial(Button::Left, true, f64::NAN), None);
        // Limiteur désactivé : rien n'est filtré.
        host.set_enabled(false);
        assert_eq!(trial(Button::Left, true, 6.0), Some(Reason::Passed));
    }

    /// Avec une vraie entrée souris quand le système l'autorise ; sinon, l'état doit le dire.
    #[test]
    fn enable_listens_and_disable_stops() {
        let host = host();
        assert_eq!(host.state().status.engine, EngineState::Starting);
        assert_eq!(host.set_enabled(false).engine, EngineState::Stopped);
        let engine = host.set_enabled(true).engine;
        if engine == EngineState::NeedsPermission && !cfg!(windows) {
            eprintln!("souris inaccessible sur cette machine : la suite n'est pas vérifiée");
            host.pump_once();
            assert_eq!(host.live().0.engine, EngineState::NeedsPermission);
            assert_eq!(host.set_enabled(false).engine, EngineState::Stopped);
            return;
        }
        // Périmètre Minecraft sans jeu au premier plan : en veille ; avec le jeu : actif.
        assert!(
            matches!(engine, EngineState::Idle | EngineState::Active),
            "{engine:?}"
        );
        // Périmètre global : actif partout.
        host.set_config(&ConfigPatch {
            scope: Some(crate::contract::Scope::Global),
            ..ConfigPatch::default()
        })
        .unwrap();
        assert_eq!(host.state().status.engine, EngineState::Active);
        host.pump_once();
        assert_eq!(host.set_enabled(false).engine, EngineState::Stopped);
        assert_eq!(host.set_enabled(true).engine, EngineState::Active);
        host.shutdown();
    }
}
