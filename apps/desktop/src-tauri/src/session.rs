//! Session : l'entrée souris démarrée et les CPS affichés (WCL-031).
//!
//! Lu par le thread d'instantanés, jamais par le thread qui écoute la souris : les décisions arrivent par la
//! file SPSC de `mouse-input`, vidée à chaque instantané.

use cps_engine::Stats;
use mouse_input::{Game, Input, Kind, Process, Record, StartError, clock};

use crate::contract::{Click, Config, Cps, EngineState, MinecraftState, Mode, Reason, Scope};

/// Durée pendant laquelle le moteur reste affiché « dégradé » après une écoute rétablie.
const DEGRADED_MS: f64 = 2000.0;

/// Réglages du contrat traduits pour l'entrée souris.
pub fn input_settings(c: &Config) -> mouse_input::Settings {
    mouse_input::Settings {
        engine: cps_engine::Settings {
            mode: match c.mode {
                Mode::Smart => cps_engine::Mode::Smart,
                Mode::Debounce => cps_engine::Mode::Debounce,
            },
            limit: u32::from(c.limit),
            debounce_ms: f64::from(c.debounce_ms),
        },
        left: c.left_button,
        right: c.right_button,
        scope: match c.scope {
            Scope::Minecraft => mouse_input::Scope::Minecraft,
            Scope::Global => mouse_input::Scope::Global,
        },
    }
}

/// Raison affichée d'une décision du moteur ; `None` pour un relâchement.
pub fn engine_reason(r: cps_engine::Reason) -> Option<Reason> {
    Some(match r {
        cps_engine::Reason::Passed => Reason::Passed,
        cps_engine::Reason::KeptSwinging => Reason::KeptSwinging,
        cps_engine::Reason::Limit => Reason::Limit,
        cps_engine::Reason::SameTick => Reason::SameTick,
        cps_engine::Reason::Spread => Reason::Spread,
        cps_engine::Reason::Bounce => Reason::Bounce,
        cps_engine::Reason::Released => return None,
    })
}

/// Ce que l'hôte montre du jeu au premier plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameInfo {
    pub state: MinecraftState,
    pub version: Option<String>,
    /// Jeu élevé, limiteur non élevé : Windows cache ses clics au hook (UIPI).
    pub out_of_reach: bool,
}

impl GameInfo {
    const NONE: GameInfo = GameInfo {
        state: MinecraftState::NotDetected,
        version: None,
        out_of_reach: false,
    };
}

/// Un processus suivi jusqu'à sa fin (`mouse_input::Process`, ou un faux dans les tests).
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

/// Ce que l'état du moteur lit sur l'entrée souris.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    /// L'entrée n'a pas pu démarrer.
    NotStarted { needs_permission: bool },
    /// Elle tourne.
    Running { failed: bool, reinstalls: u32 },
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
    /// État à l'instant `t_ms`.
    pub fn next(
        &mut self,
        enabled: bool,
        probe: Probe,
        scope: Scope,
        game: MinecraftState,
        t_ms: f64,
    ) -> EngineState {
        if !enabled {
            return EngineState::Stopped;
        }
        let (failed, reinstalls) = match probe {
            Probe::NotStarted {
                needs_permission: true,
            } => return EngineState::NeedsPermission,
            Probe::NotStarted { .. } => return EngineState::Error,
            Probe::Running { failed, reinstalls } => (failed, reinstalls),
        };
        if failed {
            return EngineState::Error;
        }
        if reinstalls != self.reinstalls_seen {
            self.reinstalls_seen = reinstalls;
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

/// L'entrée, les CPS et le jeu au premier plan.
#[derive(Debug)]
pub struct Session {
    input: Option<Input>,
    start_error: Option<StartError>,
    /// Origine des instants affichés, en millisecondes de `clock`.
    origin_ms: f64,
    /// Numéro du dernier appui transmis à l'interface.
    last_id: u32,
    stats: Stats,
    records: Vec<Record>,
    lifecycle: Lifecycle,
    foreground_changes: u32,
    game: GameInfo,
    unreachable: Unreachable<Process>,
}

impl Session {
    pub fn new() -> Self {
        Self {
            input: None,
            start_error: None,
            origin_ms: clock::to_ms(clock::now_ticks()),
            last_id: 0,
            stats: Stats::default(),
            records: Vec::with_capacity(1024),
            lifecycle: Lifecycle::default(),
            foreground_changes: u32::MAX,
            game: GameInfo::NONE,
            unreachable: Unreachable::new(),
        }
    }

    /// Instant courant, en millisecondes depuis le lancement.
    pub fn now_ms(&self) -> f64 {
        clock::to_ms(clock::now_ticks()) - self.origin_ms
    }

    /// Démarre l'entrée avec ces réglages. Sans effet si elle tourne déjà.
    pub fn start(&mut self, config: &Config) {
        if self.input.is_some() {
            return;
        }
        match Input::start(&input_settings(config)) {
            Ok(input) => {
                self.input = Some(input);
                self.start_error = None;
                self.lifecycle = Lifecycle::default();
                self.foreground_changes = u32::MAX;
            }
            Err(err) => self.start_error = Some(err),
        }
    }

    /// Rend la souris au système et arrête l'entrée.
    pub fn stop(&mut self) {
        if let Some(input) = self.input.take() {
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

    /// Appuis arrivés depuis l'appel précédent, du plus ancien au plus récent.
    pub fn collect(&mut self) -> Vec<Click> {
        let Some(input) = &mut self.input else {
            return Vec::new();
        };
        self.records.clear();
        input.drain(&mut self.records);
        let mut clicks = Vec::new();
        for record in self.records.iter().filter(|record| record.press) {
            let t_ms = clock::to_ms(record.ticks) - self.origin_ms;
            let reason = match record.kind {
                Kind::Injected => Reason::Injected,
                Kind::Decided(decision) => {
                    let Some(reason) = engine_reason(decision) else {
                        continue;
                    };
                    self.stats.record(t_ms, decision.is_blocked());
                    reason
                }
            };
            self.last_id = self.last_id.wrapping_add(1);
            clicks.push(Click {
                id: self.last_id,
                t_ms,
                reason,
            });
        }
        clicks
    }

    pub fn cps(&self, t_ms: f64) -> Cps {
        let c = self.stats.cps(t_ms);
        Cps {
            detected: c.detected,
            passed: c.passed,
            blocked: c.blocked,
        }
    }

    /// Ce que l'entrée sait du jeu au premier plan, relu seulement quand le premier plan change.
    pub fn game(&mut self) -> &GameInfo {
        if let Some(input) = &self.input {
            let changes = input.foreground_changes();
            if changes != self.foreground_changes {
                self.foreground_changes = changes;
                let fg = input.foreground();
                let out_of_reach = fg.out_of_reach(mouse_input::self_elevated());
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
                        version: fg.version,
                    },
                };
            }
        }
        self.game.out_of_reach = self.unreachable.now();
        &self.game
    }

    /// État du moteur d'après le cycle de vie d'OVERVIEW.md.
    pub fn engine_state(&mut self, enabled: bool, scope: Scope, t_ms: f64) -> EngineState {
        let probe = match &self.input {
            Some(input) => {
                let health = input.health();
                Probe::Running {
                    failed: health.failed,
                    reinstalls: health.reinstalls,
                }
            }
            None => Probe::NotStarted {
                needs_permission: self.start_error == Some(StartError::Permission),
            },
        };
        let game = if enabled && self.input.is_some() {
            self.game().state
        } else {
            MinecraftState::NotDetected
        };
        self.lifecycle.next(enabled, probe, scope, game, t_ms)
    }

    /// Dernière erreur de démarrage.
    pub fn start_error(&self) -> Option<&StartError> {
        self.start_error.as_ref()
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
        let running = |failed, reinstalls| Probe::Running { failed, reinstalls };
        let not_started = |needs_permission| Probe::NotStarted { needs_permission };
        let ok = running(false, 0);
        let mc = Scope::Minecraft;
        let detected = MinecraftState::Detected;
        let absent = MinecraftState::NotDetected;
        let mut l = Lifecycle::default();
        // Arrêté, quel que soit le reste.
        assert_eq!(l.next(false, ok, mc, detected, 0.0), EngineState::Stopped);
        // Démarrage refusé : erreur.
        assert_eq!(
            l.next(true, not_started(false), mc, detected, 0.0),
            EngineState::Error
        );
        assert_eq!(
            l.next(true, not_started(true), mc, detected, 0.0),
            EngineState::NeedsPermission
        );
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
        let restored = running(false, 1);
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
        let failed = running(true, 2);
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
            mode: Mode::Debounce,
            limit: 12,
            debounce_ms: 4,
            scope: Scope::Global,
            left_button: false,
            right_button: true,
        };
        let s = input_settings(&config);
        assert_eq!(s.engine.mode, cps_engine::Mode::Debounce);
        assert_eq!(s.engine.limit, 12);
        assert_eq!(s.engine.debounce_ms, 4.0);
        assert_eq!(s.scope, mouse_input::Scope::Global);
        assert!(!s.left && s.right);
    }
}
