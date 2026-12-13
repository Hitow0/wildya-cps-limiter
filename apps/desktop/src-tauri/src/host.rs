//! État de l'hôte : réglages, statut, totaux et abonnés aux instantanés.
//!
//! Les verrous de ce module ne sont jamais pris par le thread du hook : les réglages lui
//! parviennent par valeurs atomiques, les décisions reviennent par la file SPSC de `win-input`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::session::{Session, engine_reason, input_settings};

use tauri::ipc::Channel;

use crate::contract::{
    AppState, Button, Config, ConfigError, ConfigPatch, Cps, EngineState, HostMessage,
    MinecraftState, Preferences, PreferencesPatch, Reason, SNAPSHOT_HZ, SessionTotals, Snapshot,
    Status, TrialPress,
};

/// Écrit le démarrage avec Windows ; remplacé dans les tests pour ne pas toucher au registre.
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
}

/// Zone d'essai : une instance du moteur à part, sans lien avec le hook ni la session.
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
    pub fn new(elevated: bool, config: Config, store: Option<PathBuf>) -> Self {
        Self {
            config: Mutex::new(config),
            preferences: Mutex::new(Preferences::default()),
            autostart_writer: crate::autostart::set,
            store,
            // Le limiteur démarre actif (réglage « Filtrage au lancement », WCL-028).
            enabled: AtomicBool::new(true),
            status: Mutex::new(Status {
                engine: EngineState::Starting,
                minecraft: MinecraftState::NotDetected,
                process: None,
                minecraft_version: None,
                elevated,
                injected_clicks_seen: false,
                game_out_of_reach: false,
                hook_restores: 0,
                update: None,
            }),
            session: Mutex::new(Session::new()),
            subscribers: Mutex::new(Vec::new()),
            last_sent_cps: Mutex::new(None),
            live_cps: Mutex::new(Cps::default()),
            trial: Mutex::new(Trial::default()),
        }
    }

    /// Décide un front de la zone d'essai avec les réglages en vigueur, comme en jeu, mais dans
    /// une instance du moteur à part : rien n'entre dans la session ni dans ses statistiques.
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
            trial.limiter.on_release(button, press.t_ms, &settings);
            return None;
        }
        // Limiteur désactivé ou bouton hors limitation : en jeu, l'appui passerait sans filtre.
        if !self.enabled.load(Ordering::Acquire) || !limited {
            return Some(Reason::Unfiltered);
        }
        engine_reason(trial.limiter.on_press(button, press.t_ms, &settings))
    }

    /// Préférences chargées au lancement.
    pub fn with_preferences(self, preferences: Preferences) -> Self {
        *lock(&self.preferences) = preferences;
        self
    }

    pub fn preferences(&self) -> Preferences {
        *lock(&self.preferences)
    }

    /// Valide et applique une modification des préférences, puis l'enregistre. Le démarrage avec
    /// Windows est écrit dans le registre d'abord : un refus de Windows laisse tout inchangé.
    pub fn set_preferences(&self, patch: &PreferencesPatch) -> Result<Preferences, ConfigError> {
        let mut preferences = lock(&self.preferences);
        let next = preferences.apply(patch)?;
        if next.autostart != preferences.autostart {
            (self.autostart_writer)(next.autostart).map_err(|err| {
                ConfigError::new(
                    "autostart",
                    format!("Windows a refusé le démarrage automatique : {err}"),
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
        let session = lock(&self.session);
        let (totals, t_ms, origin_epoch_ms) = (
            session.totals(),
            session.now_ms(),
            session.origin_epoch_ms(),
        );
        drop(session);
        AppState {
            config: *lock(&self.config),
            preferences: *lock(&self.preferences),
            status: lock(&self.status).clone(),
            totals,
            version: env!("CARGO_PKG_VERSION").to_owned(),
            t_ms,
            origin_epoch_ms,
        }
    }

    /// Enregistre les réglages en cours, que la relance en administrateur reprend tels quels. Ils
    /// peuvent différer du fichier : les défauts de lancement ne sont pas enregistrés.
    pub fn save_config(&self) -> std::io::Result<()> {
        match &self.store {
            Some(dir) => crate::store::save(dir, &*lock(&self.config)),
            None => Ok(()),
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

    /// Active le limiteur (installe le hook) ou le coupe (retire le hook : la souris n'est plus
    /// filtrée du tout).
    pub fn set_enabled(&self, enabled: bool) -> Status {
        self.enabled.store(enabled, Ordering::Release);
        {
            let mut session = lock(&self.session);
            if enabled {
                // Depuis l'erreur (hook perdu, relance échouée), activer relance l'entrée.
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

    /// Arrêt de l'application : retire le hook.
    pub fn shutdown(&self) {
        lock(&self.session).stop();
    }

    /// Remet les totaux et les CPS affichés à zéro. La fenêtre d'une seconde du moteur n'est pas
    /// touchée : la limite reste tenue.
    pub fn reset_stats(&self) -> SessionTotals {
        let mut session = lock(&self.session);
        session.reset_stats();
        session.totals()
    }

    /// Recalcule l'état du moteur, Minecraft et les clics injectés, et le pousse s'il a changé.
    fn refresh_status(&self) -> Status {
        let enabled = self.enabled.load(Ordering::Acquire);
        let scope = lock(&self.config).scope;
        let (engine, game, injected, restores) = {
            let mut session = lock(&self.session);
            let now = session.now_ms();
            let engine = session.engine_state(enabled, scope, now);
            let game = session.game().clone();
            (
                engine,
                game,
                session.injected_seen(),
                session.hook_restores(),
            )
        };
        self.update_status(|s| {
            s.engine = engine;
            s.minecraft = game.state;
            s.process = game.process;
            s.minecraft_version = game.version;
            s.game_out_of_reach = game.out_of_reach && enabled;
            s.injected_clicks_seen = injected;
            s.hook_restores = restores;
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

    /// Vide la file du hook et construit l'instantané courant.
    fn snapshot(&self) -> Snapshot {
        let mut session = lock(&self.session);
        let clicks = session.collect();
        let t_ms = session.now_ms();
        Snapshot {
            t_ms,
            cps: session.cps(t_ms),
            clicks,
            totals: session.totals(),
        }
    }

    /// Un tour de la boucle d'instantanés : vide la file du hook (même sans abonné, pour que les
    /// statistiques et les totaux restent justes), met le statut à jour, envoie si quelque chose a
    /// changé.
    pub fn pump_once(&self) {
        let snap = self.snapshot();
        *lock(&self.live_cps) = snap.cps;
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
        let host = Host::new(false, Config::default(), None);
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
    fn preferences_validate_and_autostart_goes_through_windows_first() {
        let mut host = Host::new(false, Config::default(), None);
        host.autostart_writer = |on| {
            if on {
                Err("accès refusé".into())
            } else {
                Ok(())
            }
        };
        let err = host
            .set_preferences(&PreferencesPatch {
                default_limit: Some(21),
                ..PreferencesPatch::default()
            })
            .unwrap_err();
        assert_eq!(err.field, "defaultLimit");
        let err = host
            .set_preferences(&PreferencesPatch {
                autostart: Some(true),
                close_to_tray: Some(false),
                ..PreferencesPatch::default()
            })
            .unwrap_err();
        assert_eq!(err.field, "autostart");
        // Refus de Windows : rien n'a changé, pas même l'autre champ.
        assert_eq!(host.preferences(), Preferences::default());
        let next = host
            .set_preferences(&PreferencesPatch {
                default_mode: Some(crate::contract::Mode::NoDebounce),
                default_limit: Some(15),
                ..PreferencesPatch::default()
            })
            .unwrap();
        assert_eq!(next.default_limit, 15);
        assert_eq!(host.state().preferences, next);
        // Les valeurs par défaut s'appliquent au lancement, pas pendant la session.
        assert_eq!(host.state().config, Config::default());
        let launch = next.launch_config(&Config {
            debounce_ms: 4,
            ..Config::default()
        });
        assert_eq!((launch.limit, launch.debounce_ms), (15, 4));
        assert_eq!(launch.mode, crate::contract::Mode::NoDebounce);
    }

    /// Le scénario du test en jeu : limite 5 pendant la partie, relance en administrateur.
    #[test]
    fn a_relaunch_keeps_the_running_settings() {
        let dir = std::env::temp_dir().join(format!("wcl-host-relaunch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let running = Config {
            limit: 5,
            ..Config::default()
        };
        let host = Host::new(false, running, Some(dir.clone()));
        host.save_config().unwrap();
        let saved = crate::store::load::<Config>(&dir).value;
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(saved, running);

        let preferences = Preferences::default();
        assert_eq!(crate::startup_config(&preferences, saved, true), running);
        let launch = crate::startup_config(&preferences, saved, false);
        assert_eq!(launch.limit, preferences.default_limit);
    }

    fn trial(host: &Host, button: Button, down: bool, t_ms: f64) -> Option<Reason> {
        host.trial_press(&TrialPress { button, down, t_ms })
    }

    #[test]
    fn trial_zone_uses_the_current_settings_outside_the_session() {
        let host = Host::new(false, Config::default(), None);
        host.set_config(&ConfigPatch {
            limit: Some(2),
            smoothing: Some(crate::contract::Smoothing::Off),
            debounce_ms: Some(5),
            ..ConfigPatch::default()
        })
        .unwrap();
        assert_eq!(
            trial(&host, Button::Left, true, 1000.0),
            Some(Reason::Passed)
        );
        assert_eq!(trial(&host, Button::Left, false, 1060.0), None);
        // Rebond : 3 ms après le relâchement, sous le debounce de 5 ms.
        assert_eq!(
            trial(&host, Button::Left, true, 1063.0),
            Some(Reason::Bounce)
        );
        assert_eq!(
            trial(&host, Button::Left, true, 1200.0),
            Some(Reason::Passed)
        );
        assert_eq!(
            trial(&host, Button::Left, true, 1400.0),
            Some(Reason::Limit)
        );
        // Clic droit hors limitation par défaut, comme en jeu.
        assert_eq!(
            trial(&host, Button::Right, true, 1410.0),
            Some(Reason::Unfiltered)
        );
        // Fenêtre rechargée : ses instants repartent de zéro, le moteur d'essai aussi.
        assert_eq!(trial(&host, Button::Left, true, 5.0), Some(Reason::Passed));
        assert_eq!(trial(&host, Button::Left, true, f64::NAN), None);
        // Limiteur désactivé : rien n'est filtré.
        host.set_enabled(false);
        assert_eq!(
            trial(&host, Button::Left, true, 20.0),
            Some(Reason::Unfiltered)
        );
        // La session n'a rien vu.
        assert_eq!(host.state().totals.detected, 0);
        host.shutdown();
    }

    #[test]
    fn enable_installs_the_hook_and_disable_removes_it() {
        let host = Host::new(false, Config::default(), None);
        assert_eq!(host.state().status.engine, EngineState::Starting);
        assert_eq!(host.set_enabled(false).engine, EngineState::Stopped);
        // Périmètre Minecraft sans jeu au premier plan : en veille ; avec le jeu : actif.
        let engine = host.set_enabled(true).engine;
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
        let totals = host.reset_stats();
        assert!(totals.started_ms > 0.0);
        assert_eq!(
            totals,
            SessionTotals {
                started_ms: totals.started_ms,
                hook: totals.hook,
                ..SessionTotals::default()
            }
        );
        assert_eq!(host.set_enabled(false).engine, EngineState::Stopped);
        // Redémarrage après arrêt : le hook se réinstalle.
        assert_eq!(host.set_enabled(true).engine, EngineState::Active);
        host.shutdown();
    }
}
