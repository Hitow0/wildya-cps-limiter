//! Rejeu de vrais clics enregistrés en jeu (Lunar 1.8.9, prototype de l'étape 4).
//!
//! Voir `docs/development/PROTOTYPE.md` et `docs/architecture/CPS_ALGORITHM.md`
//! (« Mesures sur de vrais clics »).

// Les données sont versionnées avec le test : un fichier mal formé doit faire échouer le test.
#![allow(clippy::expect_used)]

use cps_engine::{Button, Limiter, Mode, Outcome, Reason, Settings, Smoothing, Stats};

struct Event {
    t: f64,
    press: bool,
    in_game: Option<Reason>,
}

fn load(data: &str) -> Vec<Event> {
    data.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|line| {
            let mut cols = line.split(';');
            let t = cols.next().and_then(|v| v.parse().ok()).expect("t_ms");
            let press = cols.next() == Some("p");
            let _decision = cols.next();
            let in_game = match cols.next() {
                Some("transmis") => Some(Reason::Passed),
                Some("limite atteinte") => Some(Reason::Limit),
                Some("même tick") => Some(Reason::SameTick),
                Some("rafale trop serrée") => Some(Reason::Burst),
                _ => None,
            };
            Event { t, press, in_game }
        })
        .collect()
}

/// Rejoue appuis et relâchements ; renvoie les décisions des appuis seulement.
fn replay(events: &[Event], settings: &Settings) -> Vec<Reason> {
    let mut limiter = Limiter::new();
    let mut decisions = Vec::new();
    for e in events {
        if e.press {
            decisions.push(limiter.on_press(Button::Left, e.t, settings));
        } else {
            assert_eq!(
                limiter.on_release(Button::Left, e.t, settings),
                Reason::Released
            );
        }
    }
    decisions
}

/// Session décidée en jeu par la règle actuelle : le moteur retrouve chaque décision.
#[test]
fn limit_12_standard_matches_every_in_game_decision() {
    let events = load(include_str!("data/lunar189-limit12-standard.txt"));
    let settings = Settings {
        mode: Mode::Smart,
        limit: 12,
        smoothing: Smoothing::Standard,
        debounce_ms: 0.0,
    };
    let decisions = replay(&events, &settings);
    let expected: Vec<Reason> = events
        .iter()
        .filter(|e| e.press)
        .map(|e| e.in_game.expect("raison en jeu"))
        .collect();
    assert_eq!(decisions.len(), 373);
    for (i, (got, want)) in decisions.iter().zip(&expected).enumerate() {
        assert_eq!(got, want, "appui {i}");
    }
    assert_eq!(
        decisions.iter().filter(|r| **r == Reason::Passed).count(),
        296
    );
}

/// Butterfly jusqu'à 18 CPS, limite 18 : la règle « près de la limite » transmet 99,6 % des
/// appuis (487 sur 489), contre 90,2 % quand le lissage agissait dès le premier appui.
#[test]
fn limit_18_butterfly_keeps_almost_every_press() {
    let events = load(include_str!("data/lunar189-limit18.txt"));
    let passed = |smoothing| {
        replay(
            &events,
            &Settings {
                mode: Mode::Smart,
                limit: 18,
                smoothing,
                debounce_ms: 0.0,
            },
        )
        .iter()
        .filter(|r| **r == Reason::Passed)
        .count()
    };
    assert_eq!(events.iter().filter(|e| e.press).count(), 489);
    assert_eq!(passed(Smoothing::Off), 489);
    assert_eq!(passed(Smoothing::Standard), 487);
}

/// Debounce sur un vrai butterfly (limite 18, sans lissage pour isoler le debounce) : un appui
/// transmis est toujours à au moins d ms du front précédent, et plus d est long, plus il coupe.
#[test]
fn debounce_on_a_real_butterfly() {
    let events = load(include_str!("data/lunar189-limit18.txt"));
    let mut previous_cut = 0;
    for d in 0..=10u32 {
        let settings = Settings {
            mode: Mode::Smart,
            limit: 18,
            smoothing: Smoothing::Off,
            debounce_ms: f64::from(d),
        };
        let decisions = replay(&events, &settings);
        let cut = decisions.iter().filter(|r| **r == Reason::Bounce).count();
        assert!(
            cut >= previous_cut,
            "debounce {d} ms : {cut} coupés, moins qu'avant"
        );
        previous_cut = cut;
        // Propriété 7 de TESTING.md : appui transmis à au moins d du front précédent.
        let mut edge = f64::NEG_INFINITY;
        let mut presses = decisions.iter();
        for e in &events {
            if e.press {
                let reason = presses.next().copied().expect("une décision par appui");
                if reason != Reason::Bounce {
                    if reason == Reason::Passed {
                        assert!(e.t - edge >= f64::from(d), "debounce {d} ms, t = {}", e.t);
                    }
                    edge = e.t;
                }
            } else {
                edge = e.t;
            }
        }
        println!("debounce {d:>2} ms : {cut:>3} appuis sur 489 coupés");
    }
    assert_eq!(
        replay(
            &events,
            &Settings {
                mode: Mode::Smart,
                limit: 18,
                smoothing: Smoothing::Off,
                debounce_ms: 0.0
            }
        )
        .iter()
        .filter(|r| **r == Reason::Bounce)
        .count(),
        0
    );
}

/// Flux de référence complet : vrais clics → limiteur → statistiques.
#[test]
fn stats_on_the_limit_12_session() {
    let events = load(include_str!("data/lunar189-limit12-standard.txt"));
    let settings = Settings {
        mode: Mode::Smart,
        limit: 12,
        smoothing: Smoothing::Standard,
        debounce_ms: 0.0,
    };
    let presses: Vec<f64> = events.iter().filter(|e| e.press).map(|e| e.t).collect();
    let decisions = replay(&events, &settings);
    let mut stats = Stats::new();
    let mut max_passed_cps = 0;
    for (&t, reason) in presses.iter().zip(&decisions) {
        let outcome = if reason.is_blocked() {
            Outcome::Blocked
        } else {
            Outcome::Passed
        };
        stats.record(t, outcome);
        // Jamais plus de 12 transmis sur la seconde glissante, vu par les statistiques aussi.
        max_passed_cps = max_passed_cps.max(stats.cps(t).passed);
    }
    let totals = stats.totals();
    assert_eq!(
        (totals.detected, totals.passed, totals.blocked),
        (373, 296, 77)
    );
    assert_eq!(max_passed_cps, 12);
    // Pic : recalculé ici directement sur le flux.
    let brute_peak = presses
        .iter()
        .map(|&t| {
            presses
                .iter()
                .filter(|&&p| p > t - 1000.0 && p <= t)
                .count()
        })
        .max()
        .unwrap_or(0);
    assert_eq!(stats.peak() as usize, brute_peak);
    println!(
        "pic {} CPS, fluidité finale {:?} %, régularité finale {:?} ms",
        stats.peak(),
        stats.fluidity(*presses.last().unwrap_or(&0.0)),
        stats.regularity(*presses.last().unwrap_or(&0.0))
    );
}
