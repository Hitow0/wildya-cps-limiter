//! Rejeu de vrais clics enregistrés en jeu (Lunar 1.8.9, prototype) : `docs/development/PROTOTYPE.md`.

// Les données sont versionnées avec le test : un fichier mal formé doit faire échouer le test.
#![allow(clippy::expect_used)]

use cps_engine::{Button, Limiter, MAX_LIMIT, MIN_LIMIT, Mode, Settings};

const LIMIT_18: &str = include_str!("data/lunar189-limit18.txt");
const LIMIT_12: &str = include_str!("data/lunar189-limit12-standard.txt");

/// (instant, appui ?) ; `speed` accélère le flux.
fn load(data: &str, speed: f64) -> Vec<(f64, bool)> {
    data.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|line| {
            let mut cols = line.split(';');
            let t: f64 = cols.next().and_then(|v| v.parse().ok()).expect("t_ms");
            (t / speed, cols.next() == Some("p"))
        })
        .collect()
}

/// Rejoue le flux ; renvoie (instant, bloqué ?) pour chaque appui.
fn replay(events: &[(f64, bool)], settings: &Settings) -> Vec<(f64, bool)> {
    let mut limiter = Limiter::new();
    let mut out = Vec::new();
    for &(t, press) in events {
        if press {
            let reason = limiter.on_press(Button::Left, t, settings);
            out.push((t, reason.is_blocked()));
        } else {
            limiter.on_release(Button::Left, t);
        }
    }
    out
}

fn smart(limit: u32) -> Settings {
    Settings {
        mode: Mode::Smart,
        limit,
        debounce_ms: 0.0,
    }
}

/// Un butterfly jusqu'à 18 CPS, limite 18 : pas un seul des 489 appuis n'est retiré.
#[test]
fn a_butterfly_under_the_limit_loses_nothing() {
    let presses = replay(&load(LIMIT_18, 1.0), &smart(18));
    assert_eq!(presses.len(), 489);
    assert_eq!(presses.iter().filter(|(_, blocked)| *blocked).count(), 0);
}

/// Les deux enregistrements, à vitesse réelle et accélérés jusqu'à dépasser 20 CPS : aucun appui
/// bloqué n'est à 200 ms ou plus du dernier transmis, et jamais plus de 20 ne passent par seconde.
#[test]
fn the_sword_keeps_swinging_on_real_clicks() {
    for (name, data) in [("limite 18", LIMIT_18), ("limite 12", LIMIT_12)] {
        for speed in [1.0, 1.25, 1.5] {
            let events = load(data, speed);
            for limit in MIN_LIMIT..=MAX_LIMIT {
                let presses = replay(&events, &smart(limit));
                let mut passed: Vec<f64> = Vec::new();
                for &(t, blocked) in &presses {
                    let full = passed.iter().filter(|x| **x > t - 1000.0).count();
                    if blocked {
                        let gap = t - passed.last().copied().unwrap_or(f64::NEG_INFINITY);
                        assert!(
                            gap < 200.0 || full == MAX_LIMIT as usize,
                            "{name} ×{speed}, limite {limit}, t = {t} : {gap} ms sans coup"
                        );
                    } else {
                        assert!(full < MAX_LIMIT as usize);
                        passed.push(t);
                    }
                }
            }
        }
    }
}

/// Debounce sur un vrai butterfly : plus il est long, plus il coupe, sans jamais couper une série.
#[test]
fn debounce_on_a_real_butterfly() {
    let events = load(LIMIT_18, 1.0);
    let cut = |ms: u32| {
        let settings = Settings {
            mode: Mode::Debounce,
            limit: 18,
            debounce_ms: f64::from(ms),
        };
        let presses = replay(&events, &settings);
        assert!(
            !presses.windows(2).any(|w| w[0].1 && w[1].1),
            "{ms} ms : deux appuis de suite coupés"
        );
        presses.iter().filter(|(_, blocked)| *blocked).count()
    };
    let counts: Vec<usize> = (0..=20).map(cut).collect();
    println!("appuis coupés sur 489, de 0 à 20 ms : {counts:?}");
    assert_eq!(counts[0], 0);
    assert!(counts[20] > counts[10]);
}
