//! Les sept propriétés de `docs/development/TESTING.md`, vérifiées sur des flux aléatoires :
//! rafales, butterfly, rebonds, deux boutons et changements de réglages en cours de flux.

use cps_engine::{Button, Limiter, Mode, Reason, Settings, Smoothing};
use proptest::prelude::*;

const HALF_TICK_MS: f64 = 25.0;
const NEAR_LIMIT: u32 = 3;

#[derive(Debug, Clone)]
enum Step {
    Press { gap: f64, button: Button },
    Release { gap: f64, button: Button },
    Settings(Settings),
}

fn gap() -> impl Strategy<Value = f64> {
    prop_oneof![
        // Rebonds de quelques millisecondes.
        4 => 0.0..6.0f64,
        // Butterfly et rafales.
        6 => 6.0..90.0f64,
        // Pauses.
        1 => 90.0..1500.0f64,
    ]
}

fn button() -> impl Strategy<Value = Button> {
    prop_oneof![5 => Just(Button::Left), 1 => Just(Button::Right)]
}

fn settings() -> impl Strategy<Value = Settings> {
    (
        prop_oneof![5 => Just(Mode::Smart), 1 => Just(Mode::NoDebounce)],
        1u32..=20,
        prop_oneof![
            Just(Smoothing::Off),
            Just(Smoothing::Standard),
            Just(Smoothing::Strong)
        ],
        prop_oneof![2 => Just(0.0), 1 => 0.0..=10.0f64],
    )
        .prop_map(|(mode, limit, smoothing, debounce_ms)| Settings {
            mode,
            limit,
            smoothing,
            debounce_ms,
        })
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        10 => (gap(), button()).prop_map(|(gap, button)| Step::Press { gap, button }),
        8 => (gap(), button()).prop_map(|(gap, button)| Step::Release { gap, button }),
        1 => settings().prop_map(Step::Settings),
    ]
}

/// Un événement rejoué, avec tout ce qu'il faut pour vérifier les propriétés.
#[derive(Debug, Clone, Copy)]
struct Played {
    t: f64,
    button: Button,
    press: bool,
    settings: Settings,
    reason: Reason,
}

fn play(initial: Settings, steps: &[Step]) -> Vec<Played> {
    let mut limiter = Limiter::new();
    let mut s = initial;
    let mut t = 0.0;
    let mut out = Vec::new();
    for step in steps {
        match *step {
            Step::Settings(next) => s = next,
            Step::Press { gap, button } => {
                t += gap;
                let reason = limiter.on_press(button, t, &s);
                out.push(Played {
                    t,
                    button,
                    press: true,
                    settings: s,
                    reason,
                });
            }
            Step::Release { gap, button } => {
                t += gap;
                let reason = limiter.on_release(button, t, &s);
                out.push(Played {
                    t,
                    button,
                    press: false,
                    settings: s,
                    reason,
                });
            }
        }
    }
    out
}

fn transmitted(reason: Reason) -> bool {
    matches!(reason, Reason::Passed | Reason::Unfiltered)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, ..ProptestConfig::default() })]

    /// 1. Sur toute fenêtre ]t − 1000, t], les appuis transmis ne dépassent pas la limite en
    ///    vigueur : chaque appui transmis en Smart laisse au plus N transmis dans sa seconde.
    #[test]
    fn p1_never_above_the_limit(initial in settings(), steps in prop::collection::vec(step(), 1..400)) {
        let played = play(initial, &steps);
        for p in played.iter().filter(|p| p.press && p.reason == Reason::Passed) {
            let inside = played
                .iter()
                .filter(|q| q.press && q.button == p.button && transmitted(q.reason))
                .filter(|q| q.t > p.t - 1000.0 && q.t <= p.t)
                .count();
            prop_assert!(inside <= p.settings.limit.clamp(1, 20) as usize,
                "{} transmis dans la seconde avant {} (limite {})", inside, p.t, p.settings.limit);
        }
    }

    /// 2. Chaque relâchement est transmis.
    #[test]
    fn p2_releases_always_pass(initial in settings(), steps in prop::collection::vec(step(), 1..400)) {
        for p in play(initial, &steps).iter().filter(|p| !p.press) {
            prop_assert_eq!(p.reason, Reason::Released);
        }
    }

    /// 3. Chaque événement reçu obtient exactement une décision ; un appui n'est jamais
    ///    « relâché », un relâchement jamais bloqué.
    #[test]
    fn p3_one_decision_per_event(initial in settings(), steps in prop::collection::vec(step(), 1..400)) {
        let events = steps.iter().filter(|s| !matches!(s, Step::Settings(_))).count();
        let played = play(initial, &steps);
        prop_assert_eq!(played.len(), events);
        for p in &played {
            prop_assert_eq!(p.press, p.reason != Reason::Released);
        }
    }

    /// 4. Une décision ne dépend que des événements passés : rejouer un début de flux donne les
    ///    mêmes décisions que le flux entier sur ce début.
    #[test]
    fn p4_decisions_are_causal(
        initial in settings(),
        steps in prop::collection::vec(step(), 1..400),
        cut in 0usize..400,
    ) {
        let full = play(initial, &steps);
        let prefix = play(initial, &steps[..cut.min(steps.len())]);
        for (a, b) in prefix.iter().zip(&full) {
            prop_assert_eq!(a.reason, b.reason);
            prop_assert_eq!(a.t, b.t);
        }
    }

    /// 5. En No Debounce, tout est transmis.
    #[test]
    fn p5_no_debounce_passes_everything(initial in settings(), steps in prop::collection::vec(step(), 1..400)) {
        for p in play(initial, &steps).iter().filter(|p| p.press && p.settings.mode == Mode::NoDebounce) {
            prop_assert_eq!(p.reason, Reason::Unfiltered);
        }
    }

    /// 6. Lissage actif et au moins N − 3 appuis transmis dans la seconde : l'appui transmis est
    ///    à au moins 25 ms du précédent transmis.
    #[test]
    fn p6_half_tick_near_the_limit(initial in settings(), steps in prop::collection::vec(step(), 1..400)) {
        let played = play(initial, &steps);
        for (i, p) in played.iter().enumerate() {
            let s = p.settings;
            if !p.press || p.reason != Reason::Passed || s.smoothing == Smoothing::Off {
                continue;
            }
            let before: Vec<&Played> = played[..i]
                .iter()
                .filter(|q| q.press && q.button == p.button && transmitted(q.reason))
                .collect();
            let near = s.limit.clamp(1, 20).saturating_sub(NEAR_LIMIT) as usize;
            let in_window = before.iter().filter(|q| q.t > p.t - 1000.0).count();
            if in_window >= near && let Some(last) = before.last() {
                prop_assert!(p.t - last.t >= HALF_TICK_MS,
                    "appui à {} transmis {} ms après le précédent", p.t, p.t - last.t);
            }
        }
    }

    /// 7. Avec debounce d, un appui transmis est à au moins d du front précédent (dernier appui non
    ///    rejeté ou dernier relâchement du même bouton).
    #[test]
    fn p7_debounce_distance(initial in settings(), steps in prop::collection::vec(step(), 1..400)) {
        let played = play(initial, &steps);
        for (i, p) in played.iter().enumerate() {
            let d = p.settings.debounce_ms.clamp(0.0, 10.0);
            if !p.press || p.reason != Reason::Passed || d == 0.0 {
                continue;
            }
            let edge = played[..i]
                .iter()
                .rev()
                .find(|q| q.button == p.button && q.reason != Reason::Bounce);
            if let Some(edge) = edge {
                prop_assert!(p.t - edge.t >= d, "appui à {} : front à {}, debounce {}", p.t, edge.t, d);
            }
        }
    }
}
