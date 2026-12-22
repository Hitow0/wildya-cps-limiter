//! Décision d'un événement de bouton, partagée par les trois systèmes.
//!
//! Appelée dans le chemin de la souris : aucune allocation, aucun verrou, aucune E/S. Elle lit des
//! atomiques, appelle le moteur (temps constant, mémoire fixe) et pousse un enregistrement dans une
//! file sans verrou.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use cps_engine::{Button, Limiter};

use crate::latency::Latency;
use crate::ring::{Kind, Record, Ring};
use crate::sys::clock;
use crate::{Health, foreground, settings};

/// Au-delà, Windows a pu livrer l'événement sans attendre la décision (environ 310 ms mesurés).
const SLOW_NS: u64 = 200_000_000;

pub(crate) static RING: Ring = Ring::new();
static LATENCY: Latency = Latency::new();
static SLOW: AtomicU32 = AtomicU32::new(0);
pub(crate) static REINSTALLS: AtomicU32 = AtomicU32::new(0);
/// Vrai si l'écoute est perdue et que la relance a échoué.
pub(crate) static FAILED: AtomicBool = AtomicBool::new(false);
static RESETS: AtomicU32 = AtomicU32::new(0);

struct LimiterCell(UnsafeCell<Limiter>);

// SAFETY: le moteur n'est lu et écrit que par le thread qui écoute la souris (contrat de `decide` et
// de `reset`) ; `crate::acquire` garantit qu'il n'y en a qu'un. Les tests y accèdent sous
// `crate::test_lock`, sans écoute démarrée.
unsafe impl Sync for LimiterCell {}

static LIMITER: LimiterCell = LimiterCell(UnsafeCell::new(Limiter::new()));

/// Décide d'un événement du bouton gauche ou droit, vu à l'instant `entry`. Vrai : le supprimer.
/// Jamais vrai pour un relâchement.
///
/// Bouton non limité ou hors périmètre : transmis tel quel. Injecté par un logiciel : transmis et
/// signalé. Sinon, le moteur décide.
///
/// # Safety
///
/// À appeler depuis le seul thread qui écoute la souris.
#[inline]
pub(crate) unsafe fn decide(button: Button, press: bool, injected: bool, entry: i64) -> bool {
    let (engine, left, right) = settings::load();
    let limited = match button {
        Button::Left => left,
        Button::Right => right,
    };
    if !limited || !foreground::in_scope() {
        return false;
    }
    let (kind, block) = if injected {
        (Kind::Injected, false)
    } else {
        // SAFETY: seul ce thread touche au moteur (contrat de la fonction).
        let limiter = unsafe { &mut *LIMITER.0.get() };
        let t = clock::to_ms(entry);
        let reason = if press {
            limiter.on_press(button, t, &engine)
        } else {
            limiter.on_release(button, t)
        };
        (Kind::Decided(reason), reason.is_blocked())
    };
    RING.push(Record {
        ticks: entry,
        button,
        press,
        kind,
    });
    let spent = clock::elapsed_ns(entry, clock::now_ticks());
    LATENCY.add(spent);
    if spent >= SLOW_NS {
        SLOW.fetch_add(1, Ordering::Relaxed);
    }
    block
}

/// Remet le moteur à zéro.
///
/// # Safety
///
/// Depuis le thread qui écoute la souris, ou sans écoute démarrée.
pub(crate) unsafe fn reset() {
    // SAFETY: contrat de la fonction.
    unsafe { (*LIMITER.0.get()).reset() };
    RESETS.fetch_add(1, Ordering::Relaxed);
}

/// Moteur, file et compteurs à zéro, avant un démarrage.
///
/// # Safety
///
/// Sans écoute démarrée.
pub(crate) unsafe fn prepare() {
    // SAFETY: contrat de la fonction.
    unsafe { reset() };
    RING.drain(&mut Vec::new());
    LATENCY.reset();
    for counter in [&SLOW, &REINSTALLS, &RESETS] {
        counter.store(0, Ordering::Relaxed);
    }
    FAILED.store(false, Ordering::Relaxed);
}

/// Santé commune ; Windows y ajoute son chien de garde.
pub(crate) fn health() -> Health {
    Health {
        failed: FAILED.load(Ordering::Relaxed),
        reinstalls: REINSTALLS.load(Ordering::Relaxed),
        resets: RESETS.load(Ordering::Relaxed),
        dropped_records: RING.dropped(),
        slow_callbacks: SLOW.load(Ordering::Relaxed),
        latency: LATENCY.summary(),
        ..Health::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Scope, Settings};
    use cps_engine::{Mode, Reason};

    /// Périmètre global, moteur remis à zéro ; tout est rétabli à la fin.
    struct Bench(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

    impl Bench {
        fn new(settings: Settings) -> Self {
            let bench = Self(crate::test_lock());
            // SAFETY: aucune écoute pendant les tests unitaires, accès sous test_lock.
            unsafe { prepare() };
            bench.set(settings);
            bench
        }

        fn set(&self, settings: Settings) {
            settings::publish(&settings);
            foreground::refresh();
        }

        fn at(&self, button: Button, press: bool, injected: bool, ms: f64) -> bool {
            // SAFETY: idem.
            unsafe { decide(button, press, injected, clock::ms_to_ticks(ms)) }
        }

        fn kinds(&self) -> Vec<Kind> {
            let mut out = Vec::new();
            RING.drain(&mut out);
            out.iter().map(|r| r.kind).collect()
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            settings::publish(&Settings::default());
            foreground::refresh();
            // SAFETY: idem.
            unsafe { prepare() };
        }
    }

    fn global(engine: cps_engine::Settings) -> Settings {
        Settings {
            engine,
            scope: Scope::Global,
            ..Settings::default()
        }
    }

    fn debounce(ms: f64) -> Settings {
        global(cps_engine::Settings {
            mode: Mode::Debounce,
            debounce_ms: ms,
            ..cps_engine::Settings::default()
        })
    }

    #[test]
    fn presses_are_decided_and_releases_always_pass() {
        let b = Bench::new(debounce(10.0));
        assert!(!b.at(Button::Left, true, false, 100.0));
        assert!(b.at(Button::Left, true, false, 105.0));
        assert!(!b.at(Button::Left, false, false, 106.0));
        assert!(!b.at(Button::Right, true, false, 107.0), "non limité");
        assert_eq!(
            b.kinds(),
            [
                Kind::Decided(Reason::Passed),
                Kind::Decided(Reason::Bounce),
                Kind::Decided(Reason::Released)
            ]
        );
        assert_eq!(health().latency.count, 3);
    }

    #[test]
    fn injected_clicks_pass_without_counting() {
        let b = Bench::new(debounce(10.0));
        for i in 0..50 {
            assert!(!b.at(Button::Left, true, true, f64::from(i)));
        }
        assert!(b.kinds().iter().all(|k| *k == Kind::Injected));
        assert!(!b.at(Button::Left, true, false, 50.0));
    }

    #[test]
    fn out_of_scope_nothing_is_seen() {
        let b = Bench::new(Settings {
            scope: Scope::Minecraft,
            ..debounce(20.0)
        });
        for i in 0..10 {
            assert!(!b.at(Button::Left, true, false, f64::from(i)));
        }
        assert!(b.kinds().is_empty());
    }

    #[test]
    fn a_new_setting_applies_to_the_next_press() {
        let b = Bench::new(debounce(10.0));
        assert!(!b.at(Button::Left, true, false, 100.0));
        assert!(b.at(Button::Left, true, false, 105.0));
        b.set(debounce(0.0));
        assert!(!b.at(Button::Left, true, false, 106.0));
        b.set(Settings {
            left: false,
            ..debounce(20.0)
        });
        assert!(!b.at(Button::Left, true, false, 107.0));
    }

    #[test]
    fn decide_never_allocates() {
        let b = Bench::new(Settings {
            right: true,
            ..global(cps_engine::Settings {
                limit: 10,
                ..cps_engine::Settings::default()
            })
        });
        // Hors mesure : l'horloge peut mettre sa fréquence en cache au premier appel.
        b.at(Button::Left, true, false, 0.0);
        let before = crate::alloc_count::count();
        let (mut t, mut blocked) = (10.0, 0);
        for i in 0..6000 {
            t += f64::from(1 + i % 19);
            let button = if i % 5 == 0 {
                Button::Right
            } else {
                Button::Left
            };
            blocked += u32::from(b.at(button, i % 2 == 0, i % 97 == 0, t));
        }
        assert_eq!(crate::alloc_count::count() - before, 0, "allocation");
        assert!(blocked > 0);
    }

    /// Coût de la décision sur un butterfly autour de 25 CPS :
    /// `cargo test --release -p mouse-input --lib decision_cost -- --ignored --nocapture`
    #[test]
    #[ignore = "mesure de performance, à lancer en release avec --ignored"]
    fn decision_cost() {
        let b = Bench::new(global(cps_engine::Settings::default()));
        let mut costs: Vec<u64> = Vec::with_capacity(200_000);
        let (mut t, mut seed) = (0.0, 12_345_u32);
        for i in 0..100_000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            t += 25.0 + f64::from(seed >> 24) / 255.0 * 30.0;
            for (press, at) in [(true, t), (false, t + 8.0)] {
                let start = clock::now_ticks();
                std::hint::black_box(b.at(Button::Left, press, false, at));
                costs.push(clock::elapsed_ns(start, clock::now_ticks()));
            }
            if i % 4096 == 0 {
                RING.drain(&mut Vec::new());
            }
        }
        costs.sort_unstable();
        let at = |q: f64| costs[((costs.len() - 1) as f64 * q) as usize];
        eprintln!(
            "p50 {} ns, p99 {} ns, max {} ns",
            at(0.5),
            at(0.99),
            at(1.0)
        );
        assert!(at(0.99) < 1_000_000, "p99 au-delà de 1 ms");
    }
}
