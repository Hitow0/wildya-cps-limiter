//! Propriétés du limiteur (`docs/development/TESTING.md`), vérifiées sur des flux aléatoires :
//! rafales, butterfly, rebonds, deux boutons et changements de réglages en cours de flux.

use cps_engine::{Button, Limiter, MAX_LIMIT, Mode, Reason, Settings};
use proptest::prelude::*;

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
        prop_oneof![3 => Just(Mode::Smart), 1 => Just(Mode::Debounce)],
        10u32..=20,
        prop_oneof![1 => Just(0.0), 3 => 0.0..=20.0f64],
    )
        .prop_map(|(mode, limit, debounce_ms)| Settings {
            mode,
            limit,
            debounce_ms,
        })
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    prop::collection::vec(
        prop_oneof![
            10 => (gap(), button()).prop_map(|(gap, button)| Step::Press { gap, button }),
            8 => (gap(), button()).prop_map(|(gap, button)| Step::Release { gap, button }),
            1 => settings().prop_map(Step::Settings),
        ],
        1..400,
    )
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
        let (gap, button, press) = match *step {
            Step::Settings(next) => {
                s = next;
                continue;
            }
            Step::Press { gap, button } => (gap, button, true),
            Step::Release { gap, button } => (gap, button, false),
        };
        t += gap;
        let reason = if press {
            limiter.on_press(button, t, &s)
        } else {
            limiter.on_release(button, t)
        };
        out.push(Played {
            t,
            button,
            press,
            settings: s,
            reason,
        });
    }
    out
}

/// Appuis du même bouton que `p` dans ]p.t − 1000, p.t], jusqu'à `p` compris (indice `i`).
fn last_second(played: &[Played], i: usize) -> impl Iterator<Item = &Played> {
    let p = played[i];
    played[..=i]
        .iter()
        .filter(move |q| q.press && q.button == p.button && q.t > p.t - 1000.0)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, ..ProptestConfig::default() })]

    /// 1. Smart CPS : tant que le joueur n'a pas dépassé sa limite, aucun appui n'est retiré.
    #[test]
    fn p1_nothing_removed_under_the_limit(initial in settings(), steps in steps()) {
        let played = play(initial, &steps);
        for (i, p) in played.iter().enumerate() {
            if p.press
                && p.settings.mode == Mode::Smart
                && last_second(&played, i).count() <= p.settings.limit as usize
            {
                prop_assert_eq!(p.reason, Reason::Passed, "appui à {}", p.t);
            }
        }
    }

    /// 2. Smart CPS : un appui n'est bloqué que si un autre a été transmis dans les 200 ms
    ///    d'avant, ou si 20 sont déjà passés dans la seconde. L'épée ne s'arrête pas.
    #[test]
    fn p2_no_hole(initial in settings(), steps in steps()) {
        let played = play(initial, &steps);
        for (i, p) in played.iter().enumerate() {
            if p.settings.mode != Mode::Smart || !p.reason.is_blocked() {
                continue;
            }
            let passed: Vec<_> = last_second(&played, i).filter(|q| !q.reason.is_blocked()).collect();
            prop_assert!(
                passed.len() >= MAX_LIMIT as usize || passed.last().is_some_and(|q| p.t - q.t < 200.0),
                "appui bloqué à {} après un trou", p.t
            );
        }
    }

    /// 3. Smart CPS : un appui transmis laisse au plus N transmis dans sa seconde, ou 20 s'il
    ///    fallait garder l'épée en mouvement.
    #[test]
    fn p3_the_limit_holds(initial in settings(), steps in steps()) {
        let played = play(initial, &steps);
        for (i, p) in played.iter().enumerate() {
            if !p.press || p.settings.mode != Mode::Smart || p.reason.is_blocked() {
                continue;
            }
            let max = if p.reason == Reason::KeptSwinging { MAX_LIMIT } else { p.settings.limit };
            let passed = last_second(&played, i).filter(|q| !q.reason.is_blocked()).count();
            prop_assert!(passed <= max as usize, "{} transmis à {}", passed, p.t);
        }
    }

    /// 4. Un relâchement est toujours transmis, un appui n'est jamais « relâché ».
    #[test]
    fn p4_releases_always_pass(initial in settings(), steps in steps()) {
        for p in play(initial, &steps) {
            prop_assert_eq!(p.press, p.reason != Reason::Released);
        }
    }

    /// 5. Une décision ne dépend que du passé.
    #[test]
    fn p5_decisions_are_causal(initial in settings(), steps in steps(), cut in 0usize..400) {
        let full = play(initial, &steps);
        let prefix = play(initial, &steps[..cut.min(steps.len())]);
        for (a, b) in prefix.iter().zip(&full) {
            prop_assert_eq!(a.reason, b.reason);
        }
    }

    /// 6. Debounce : bloqué si et seulement si le front précédent (appui transmis, ou relâchement
    ///    d'un appui transmis) date de moins de d.
    #[test]
    fn p6_debounce_distance(initial in settings(), steps in steps()) {
        let played = play(initial, &steps);
        for (i, p) in played.iter().enumerate() {
            if !p.press || p.settings.mode != Mode::Debounce {
                continue;
            }
            let mut edge = f64::NEG_INFINITY;
            let mut seen = true;
            for q in played[..i].iter().filter(|q| q.button == p.button) {
                if q.press {
                    seen = !q.reason.is_blocked();
                }
                if seen {
                    edge = q.t;
                }
            }
            let bounce = p.t - edge < p.settings.debounce_ms;
            prop_assert_eq!(p.reason, if bounce { Reason::Bounce } else { Reason::Passed });
        }
    }
}
