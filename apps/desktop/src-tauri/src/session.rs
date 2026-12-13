//! Session : l'entrée Windows démarrée et les statistiques affichées (WCL-031).
//!
//! Lu par le thread d'instantanés, jamais par le thread du hook : les décisions arrivent par la
//! file SPSC de `win-input`, vidée à chaque instantané.

use std::time::{SystemTime, UNIX_EPOCH};

use cps_engine::{Stats, stats};
use win_input::{Game, Input, Kind, Process, Record, ScopeRules, clock};

use crate::contract::{
    Button, Click, Config, Cps, EngineState, HookTiming, MinecraftState, Mode, Reason, Scope,
    SessionTotals, Smoothing,
};

/// Durée pendant laquelle le moteur reste affiché « dégradé » après une réinstallation du hook.
const DEGRADED_MS: f64 = 2000.0;

/// Réglages du contrat traduits pour l'entrée Windows.
pub fn input_settings(c: &Config) -> win_input::Settings {
    win_input::Settings {
        engine: cps_engine::Settings {
            mode: match c.mode {
                Mode::Smart => cps_engine::Mode::Smart,
                Mode::NoDebounce => cps_engine::Mode::NoDebounce,
            },
            limit: u32::from(c.limit),
            smoothing: match c.smoothing {
                Smoothing::Off => cps_engine::Smoothing::Off,
                Smoothing::Standard => cps_engine::Smoothing::Standard,
                Smoothing::Strong => cps_engine::Smoothing::Strong,
            },
            debounce_ms: f64::from(c.debounce_ms),
        },
        left: c.left_button,
        right: c.right_button,
        scope: match c.scope {
            Scope::Minecraft => win_input::Scope::Minecraft,
            Scope::Global => win_input::Scope::Global,
        },
    }
}

/// Raison affichée d'une décision du moteur ; `None` pour un relâchement.
pub fn engine_reason(r: cps_engine::Reason) -> Option<Reason> {
    Some(match r {
        cps_engine::Reason::Passed => Reason::Passed,
        cps_engine::Reason::Unfiltered => Reason::Unfiltered,
        cps_engine::Reason::Limit => Reason::Limit,
        cps_engine::Reason::SameTick => Reason::SameTick,
        cps_engine::Reason::Burst => Reason::Burst,
        cps_engine::Reason::Bounce => Reason::Bounce,
        cps_engine::Reason::Released => return None,
    })
}

/// Raison affichée d'un appui ; `None` pour un relâchement.
fn reason_of(kind: Kind) -> Option<Reason> {
    match kind {
        Kind::Injected => Some(Reason::Injected),
        Kind::Decided(r) => engine_reason(r),
    }
}

fn stats_outcome(reason: Reason) -> stats::Outcome {
    match reason.outcome() {
        crate::contract::Outcome::Passed => stats::Outcome::Passed,
        crate::contract::Outcome::Blocked => stats::Outcome::Blocked,
        crate::contract::Outcome::Ignored => stats::Outcome::Ignored,
    }
}

/// Ce que l'hôte montre du jeu au premier plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameInfo {
    pub state: MinecraftState,
    pub process: Option<String>,
    pub version: Option<String>,
    /// Jeu élevé, limiteur non élevé : Windows cache ses clics au hook (UIPI).
    pub out_of_reach: bool,
}

impl GameInfo {
    const NONE: GameInfo = GameInfo {
        state: MinecraftState::NotDetected,
        process: None,
        version: None,
        out_of_reach: false,
    };
}

/// Un processus suivi jusqu'à sa fin (`win_input::Process`, ou un faux dans les tests).
pub trait Watched {
    fn pid(&self) -> u32;
    fn alive(&self) -> bool;
}

impl Watched for Process {
    fn pid(&self) -> u32 {
        Process::pid(self)
    }

    fn alive(&self) -> bool {
        Process::alive(self)
    }
}

/// Jeu hors de portée (UIPI), retenu quand il quitte le premier plan.
///
/// Le hook ne voit pas les clics d'un jeu élevé, et l'alerte propose de relancer le limiteur en
/// administrateur. Liée au seul premier plan, elle disparaissait dès que le joueur passait sur le
/// limiteur pour cliquer le bouton (trouvé en jeu, WCL-035). Elle reste donc tant que ce jeu
/// tourne ; un jeu à portée revenu au premier plan, ou la fin du processus, l'efface.
#[derive(Debug)]
pub struct Unreachable<P> {
    /// Le jeu au premier plan est hors de portée.
    front: bool,
    /// Le dernier jeu vu hors de portée, suivi jusqu'à sa fin.
    kept: Option<P>,
}

impl<P: Watched> Unreachable<P> {
    pub const fn new() -> Self {
        Self {
            front: false,
            kept: None,
        }
    }

    /// Le premier plan a changé. Un jeu au premier plan décide : retenu s'il est hors de portée,
    /// oublié sinon. Une autre fenêtre (le limiteur, Discord…) ne change rien au jeu retenu.
    pub fn foreground(
        &mut self,
        game: bool,
        out_of_reach: bool,
        pid: u32,
        open: impl FnOnce(u32) -> Option<P>,
    ) {
        if !game {
            self.front = false;
            return;
        }
        self.front = out_of_reach;
        self.kept = if out_of_reach {
            match self.kept.take() {
                Some(kept) if kept.pid() == pid => Some(kept),
                _ => open(pid),
            }
        } else {
            None
        };
    }

    /// Vrai si un jeu hors de portée est au premier plan, ou tourne encore derrière.
    pub fn now(&mut self) -> bool {
        if self.kept.as_ref().is_some_and(|kept| !kept.alive()) {
            self.kept = None;
        }
        self.front || self.kept.is_some()
    }
}

/// Ce que l'état du moteur lit sur l'entrée Windows démarrée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probe {
    /// La dernière installation du hook a échoué.
    pub hook_failed: bool,
    /// Réinstallations du hook depuis le démarrage de l'entrée.
    pub reinstalls: u32,
}

/// Cycle de vie du moteur (OVERVIEW.md) : décide l'état à partir de l'activation, de l'entrée
/// et du jeu au premier plan. Retient seulement ce qu'il faut pour l'état dégradé.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lifecycle {
    reinstalls_seen: u32,
    degraded_until: f64,
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self {
            reinstalls_seen: 0,
            degraded_until: f64::NEG_INFINITY,
        }
    }
}

impl Lifecycle {
    /// État à l'instant `t_ms`. `probe` est `None` si l'entrée n'a pas pu démarrer.
    pub fn next(
        &mut self,
        enabled: bool,
        probe: Option<Probe>,
        scope: Scope,
        game: MinecraftState,
        t_ms: f64,
    ) -> EngineState {
        if !enabled {
            return EngineState::Stopped;
        }
        let Some(probe) = probe else {
            return EngineState::Error;
        };
        if probe.hook_failed {
            return EngineState::Error;
        }
        if probe.reinstalls != self.reinstalls_seen {
            self.reinstalls_seen = probe.reinstalls;
            self.degraded_until = t_ms + DEGRADED_MS;
        }
        if t_ms < self.degraded_until {
            return EngineState::Degraded;
        }
        if scope == Scope::Minecraft && game != MinecraftState::Detected {
            return EngineState::Idle;
        }
        EngineState::Active
    }
}

/// Appuis transformés en clics affichés, statistiques à jour.
#[derive(Debug)]
pub struct Session {
    input: Option<Input>,
    start_error: Option<String>,
    /// Origine des instants affichés, en millisecondes QPC.
    origin_ms: f64,
    /// Heure Unix de cette origine, en millisecondes.
    origin_epoch_ms: f64,
    /// Début de la session affichée (lancement ou remise à zéro), en millisecondes de session.
    started_ms: f64,
    /// Numéro du dernier appui transmis à l'interface.
    last_id: u32,
    stats: Stats,
    last_press: [Option<f64>; 2],
    records: Vec<Record>,
    injected_seen: bool,
    /// Enregistrements perdus par les entrées précédentes de la session.
    dropped_before: u32,
    /// Compteur de l'entrée courante au moment de la dernière remise à zéro.
    dropped_offset: u32,
    lifecycle: Lifecycle,
    foreground_changes: u32,
    game: GameInfo,
    unreachable: Unreachable<Process>,
}

impl Session {
    pub fn new() -> Self {
        let origin_ms = clock::to_ms(clock::now_ticks());
        let origin_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
        Self {
            input: None,
            start_error: None,
            origin_ms,
            origin_epoch_ms,
            started_ms: 0.0,
            last_id: 0,
            stats: Stats::new(),
            last_press: [None; 2],
            records: Vec::with_capacity(1024),
            injected_seen: false,
            dropped_before: 0,
            dropped_offset: 0,
            lifecycle: Lifecycle::default(),
            foreground_changes: u32::MAX,
            game: GameInfo::NONE,
            unreachable: Unreachable::new(),
        }
    }

    /// Heure Unix de l'instant 0 de la session, en millisecondes.
    pub fn origin_epoch_ms(&self) -> f64 {
        self.origin_epoch_ms
    }

    /// Instant courant, en millisecondes depuis le début de la session.
    pub fn now_ms(&self) -> f64 {
        clock::to_ms(clock::now_ticks()) - self.origin_ms
    }

    /// Démarre l'entrée avec ces réglages. Sans effet si elle tourne déjà.
    pub fn start(&mut self, config: &Config) {
        if self.input.is_some() {
            return;
        }
        match Input::start(&input_settings(config), ScopeRules::default()) {
            Ok(input) => {
                self.input = Some(input);
                self.start_error = None;
                self.dropped_offset = 0;
                self.lifecycle = Lifecycle::default();
                self.foreground_changes = u32::MAX;
            }
            Err(err) => self.start_error = Some(err.to_string()),
        }
    }

    /// Retire le hook et arrête les threads de l'entrée. Les décisions déjà prises restent comptées.
    pub fn stop(&mut self) {
        if let Some(mut input) = self.input.take() {
            self.drain(&mut input);
            self.dropped_before = self.dropped_before.saturating_add(
                input
                    .health()
                    .dropped_records
                    .saturating_sub(self.dropped_offset),
            );
            self.dropped_offset = 0;
            input.stop();
        }
        self.game = GameInfo::NONE;
        self.foreground_changes = u32::MAX;
    }

    /// Nouveaux réglages : effet sur l'événement suivant.
    pub fn apply(&self, config: &Config) {
        if let Some(input) = &self.input {
            input.set_settings(&input_settings(config));
        }
    }

    /// Remet les totaux et les CPS affichés à zéro. Le moteur garde sa fenêtre : la limite reste
    /// tenue sur la dernière seconde.
    pub fn reset_stats(&mut self) {
        let mut discard = Vec::new();
        if let Some(input) = &mut self.input {
            input.drain(&mut discard);
        }
        self.stats.reset();
        self.started_ms = self.now_ms();
        self.last_id = 0;
        self.injected_seen = false;
        self.dropped_before = 0;
        self.dropped_offset = self
            .input
            .as_ref()
            .map_or(0, |input| input.health().dropped_records);
    }

    fn drain(&mut self, input: &mut Input) -> Vec<Click> {
        self.records.clear();
        input.drain(&mut self.records);
        let mut clicks = Vec::new();
        for record in &self.records {
            if !record.press {
                continue;
            }
            let Some(reason) = reason_of(record.kind) else {
                continue;
            };
            let t_ms = clock::to_ms(record.ticks) - self.origin_ms;
            let (button, slot) = match record.button {
                cps_engine::Button::Left => (Button::Left, 0),
                cps_engine::Button::Right => (Button::Right, 1),
            };
            let gap_ms = if reason == Reason::Injected {
                self.injected_seen = true;
                None
            } else {
                let last = self.last_press.get_mut(slot);
                let gap = last.as_ref().and_then(|l| l.map(|p| t_ms - p));
                if let Some(last) = last {
                    *last = Some(t_ms);
                }
                gap
            };
            self.stats.record(t_ms, stats_outcome(reason));
            self.last_id = self.last_id.wrapping_add(1);
            let d = record.detail;
            clicks.push(Click {
                id: self.last_id,
                t_ms,
                button,
                reason,
                gap_ms,
                transmitted: d.transmitted,
                limit: d.limit,
                debounce_ms: f64::from(d.debounce_us) / 1000.0,
                cause_ms: d.cause_us.map(|us| f64::from(us) / 1000.0),
            });
        }
        clicks
    }

    /// Appuis arrivés depuis l'appel précédent, du plus ancien au plus récent.
    pub fn collect(&mut self) -> Vec<Click> {
        match self.input.take() {
            Some(mut input) => {
                let clicks = self.drain(&mut input);
                self.input = Some(input);
                clicks
            }
            None => Vec::new(),
        }
    }

    pub fn cps(&self, t_ms: f64) -> Cps {
        let c = self.stats.cps(t_ms);
        Cps {
            detected: c.detected,
            passed: c.passed,
            blocked: c.blocked,
        }
    }

    pub fn totals(&self) -> SessionTotals {
        let t = self.stats.totals();
        let dropped_now = self
            .input
            .as_ref()
            .map_or(0, |input| input.health().dropped_records);
        SessionTotals {
            detected: t.detected,
            passed: t.passed,
            blocked: t.blocked,
            ignored: t.ignored,
            peak_cps: self.stats.peak(),
            dropped_records: self
                .dropped_before
                .saturating_add(dropped_now.saturating_sub(self.dropped_offset)),
            started_ms: self.started_ms,
            hook: self
                .input
                .as_ref()
                .map_or_else(HookTiming::default, |input| {
                    let health = input.health();
                    let narrow = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
                    HookTiming {
                        calls: narrow(health.latency.count),
                        p50_ns: narrow(health.latency.p50_ns),
                        p99_ns: narrow(health.latency.p99_ns),
                        max_ns: narrow(health.latency.max_ns),
                        over_1ms: health.latency.over_1ms,
                        slow_callbacks: health.slow_callbacks,
                    }
                }),
        }
    }

    pub fn injected_seen(&self) -> bool {
        self.injected_seen
    }

    /// Ce que l'entrée sait du jeu au premier plan, relu seulement quand le premier plan change.
    pub fn game(&mut self) -> &GameInfo {
        if let Some(input) = &self.input {
            let changes = input.foreground_changes();
            if changes != self.foreground_changes {
                self.foreground_changes = changes;
                let fg = input.foreground();
                let out_of_reach = fg.out_of_reach(win_input::self_elevated());
                self.unreachable.foreground(
                    fg.game != Game::None,
                    out_of_reach,
                    fg.pid,
                    Process::open,
                );
                self.game = match fg.game {
                    Game::None => GameInfo::NONE,
                    game => GameInfo {
                        state: if game == Game::Supported {
                            MinecraftState::Detected
                        } else {
                            MinecraftState::Unsupported
                        },
                        out_of_reach,
                        process: (!fg.process.is_empty()).then_some(fg.process),
                        version: fg.version,
                    },
                };
            }
        }
        self.game.out_of_reach = self.unreachable.now();
        &self.game
    }

    /// Réinstallations du hook depuis l'activation.
    pub fn hook_restores(&self) -> u32 {
        self.input
            .as_ref()
            .map_or(0, |input| input.health().reinstalls)
    }

    /// État du moteur d'après le cycle de vie d'OVERVIEW.md.
    pub fn engine_state(&mut self, enabled: bool, scope: Scope, t_ms: f64) -> EngineState {
        let probe = self.input.as_ref().map(|input| {
            let health = input.health();
            Probe {
                hook_failed: health.hook_failed,
                reinstalls: health.reinstalls,
            }
        });
        let game = if enabled && probe.is_some() {
            self.game().state
        } else {
            MinecraftState::NotDetected
        };
        self.lifecycle.next(enabled, probe, scope, game, t_ms)
    }

    /// Message de la dernière erreur de démarrage.
    pub fn start_error(&self) -> Option<&str> {
        self.start_error.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Fake {
        pid: u32,
        alive: std::rc::Rc<std::cell::Cell<bool>>,
    }

    impl Watched for Fake {
        fn pid(&self) -> u32 {
            self.pid
        }

        fn alive(&self) -> bool {
            self.alive.get()
        }
    }

    /// Le scénario du test en jeu : jeu élevé au premier plan, passage sur le limiteur pour
    /// cliquer « Relancer en administrateur », puis fin du jeu.
    #[test]
    fn an_elevated_game_stays_out_of_reach_while_it_runs() {
        let alive = std::rc::Rc::new(std::cell::Cell::new(true));
        let open = |pid| {
            Some(Fake {
                pid,
                alive: alive.clone(),
            })
        };
        let mut reach = Unreachable::new();
        assert!(!reach.now());

        reach.foreground(true, true, 42, open);
        assert!(reach.now(), "jeu élevé au premier plan");
        reach.foreground(false, false, 7, open);
        assert!(
            reach.now(),
            "le limiteur au premier plan, le jeu élevé tourne"
        );
        reach.foreground(true, true, 42, |_| {
            panic!("déjà suivi : pas de réouverture")
        });
        assert!(reach.now());
        reach.foreground(false, false, 7, open);
        alive.set(false);
        assert!(!reach.now(), "le jeu élevé s'est fermé");

        alive.set(true);
        reach.foreground(true, true, 42, open);
        reach.foreground(true, false, 43, open);
        assert!(
            !reach.now(),
            "un jeu à portée au premier plan efface l'alerte"
        );

        reach.foreground(true, true, 44, |_| None::<Fake>);
        assert!(
            reach.now(),
            "processus illisible : signalé tant qu'il est au premier plan"
        );
        reach.foreground(false, false, 7, open);
        assert!(!reach.now());
    }

    /// Chaque transition du diagramme d'OVERVIEW.md, sans hook réel.
    #[test]
    fn lifecycle_follows_the_diagram() {
        let ok = Some(Probe {
            hook_failed: false,
            reinstalls: 0,
        });
        let mc = Scope::Minecraft;
        let detected = MinecraftState::Detected;
        let absent = MinecraftState::NotDetected;
        let mut l = Lifecycle::default();
        // Arrêté, quel que soit le reste.
        assert_eq!(l.next(false, ok, mc, detected, 0.0), EngineState::Stopped);
        // Démarrage refusé : erreur.
        assert_eq!(l.next(true, None, mc, detected, 0.0), EngineState::Error);
        // En service : actif avec le jeu au premier plan, en veille sans lui, actif en global.
        assert_eq!(l.next(true, ok, mc, detected, 0.0), EngineState::Active);
        assert_eq!(l.next(true, ok, mc, absent, 0.0), EngineState::Idle);
        assert_eq!(
            l.next(true, ok, mc, MinecraftState::Unsupported, 0.0),
            EngineState::Idle
        );
        assert_eq!(
            l.next(true, ok, Scope::Global, absent, 0.0),
            EngineState::Active
        );
        // Hook réinstallé par le chien de garde : dégradé 2 s, même en veille, puis en service.
        let restored = Some(Probe {
            hook_failed: false,
            reinstalls: 1,
        });
        assert_eq!(
            l.next(true, restored, mc, absent, 100.0),
            EngineState::Degraded
        );
        assert_eq!(
            l.next(true, restored, mc, detected, 2099.0),
            EngineState::Degraded
        );
        assert_eq!(
            l.next(true, restored, mc, detected, 2100.0),
            EngineState::Active
        );
        // Réinstallation impossible : erreur, avant tout le reste.
        let failed = Some(Probe {
            hook_failed: true,
            reinstalls: 2,
        });
        assert_eq!(
            l.next(true, failed, mc, detected, 3000.0),
            EngineState::Error
        );
        // Arrêt : la souris est rendue, même depuis l'erreur.
        assert_eq!(
            l.next(false, failed, mc, detected, 3000.0),
            EngineState::Stopped
        );
    }

    #[test]
    fn contract_settings_map_to_input_settings() {
        let config = Config {
            mode: Mode::NoDebounce,
            limit: 12,
            smoothing: Smoothing::Strong,
            debounce_ms: 4,
            scope: Scope::Global,
            left_button: false,
            right_button: true,
        };
        let s = input_settings(&config);
        assert_eq!(s.engine.mode, cps_engine::Mode::NoDebounce);
        assert_eq!(s.engine.limit, 12);
        assert_eq!(s.engine.smoothing, cps_engine::Smoothing::Strong);
        assert_eq!(s.engine.debounce_ms, 4.0);
        assert_eq!(s.scope, win_input::Scope::Global);
        assert!(!s.left && s.right);
        assert_eq!(
            input_settings(&Config::default()),
            win_input::Settings::default()
        );
    }

    #[test]
    fn every_press_reason_has_a_display_reason() {
        use cps_engine::Reason as R;
        for (engine, shown) in [
            (R::Passed, Reason::Passed),
            (R::Unfiltered, Reason::Unfiltered),
            (R::Limit, Reason::Limit),
            (R::SameTick, Reason::SameTick),
            (R::Burst, Reason::Burst),
            (R::Bounce, Reason::Bounce),
        ] {
            assert_eq!(reason_of(Kind::Decided(engine)), Some(shown));
            assert_eq!(
                engine.is_blocked(),
                shown.outcome() == crate::contract::Outcome::Blocked
            );
        }
        assert_eq!(reason_of(Kind::Decided(R::Released)), None);
        assert_eq!(reason_of(Kind::Injected), Some(Reason::Injected));
    }
}
