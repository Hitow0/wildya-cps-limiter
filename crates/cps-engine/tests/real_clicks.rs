//! Rejeu de vrais clics enregistrés en jeu (Lunar 1.8.9, prototype de l'étape 4).
//!
//! Voir `docs/development/PROTOTYPE.md` et `docs/architecture/CPS_ALGORITHM.md`
//! (« Mesures sur de vrais clics »).

// Les données sont versionnées avec le test : un fichier mal formé doit faire échouer le test.
#![allow(clippy::expect_used)]

use cps_engine::{Button, Limiter, Reason, Settings, Smoothing};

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

fn replay(events: &[Event], settings: &Settings) -> Vec<Reason> {
    let mut limiter = Limiter::new();
    events
        .iter()
        .filter(|e| e.press)
        .map(|e| limiter.on_press(Button::Left, e.t, settings))
        .collect()
}

/// Session décidée en jeu par la règle actuelle : le moteur retrouve chaque décision.
#[test]
fn limit_12_standard_matches_every_in_game_decision() {
    let events = load(include_str!("data/lunar189-limit12-standard.txt"));
    let settings = Settings {
        limit: 12,
        smoothing: Smoothing::Standard,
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
                limit: 18,
                smoothing,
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
