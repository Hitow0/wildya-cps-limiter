//! Réglages lus par le callback du hook : publiés dans des atomiques, effet sur l'événement suivant.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use cps_engine::{Mode, Smoothing};

/// Fenêtres où le limiteur filtre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Seulement quand une fenêtre Minecraft prise en charge est au premier plan.
    Minecraft,
    /// Partout.
    Global,
}

/// Réglages de l'entrée Windows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub engine: cps_engine::Settings,
    /// Bouton gauche limité.
    pub left: bool,
    /// Bouton droit limité.
    pub right: bool,
    pub scope: Scope,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            engine: cps_engine::Settings::default(),
            left: true,
            right: false,
            scope: Scope::Minecraft,
        }
    }
}

static MODE: AtomicU8 = AtomicU8::new(0);
static LIMIT: AtomicU32 = AtomicU32::new(cps_engine::MAX_LIMIT);
static SMOOTHING: AtomicU8 = AtomicU8::new(1);
static DEBOUNCE_US: AtomicU32 = AtomicU32::new(0);
static LEFT: AtomicBool = AtomicBool::new(true);
static RIGHT: AtomicBool = AtomicBool::new(false);
pub(crate) static GLOBAL: AtomicBool = AtomicBool::new(false);

/// Publie des réglages. Le callback les lit au prochain événement.
pub(crate) fn publish(s: &Settings) {
    MODE.store(
        match s.engine.mode {
            Mode::Smart => 0,
            Mode::NoDebounce => 1,
        },
        Ordering::Relaxed,
    );
    LIMIT.store(s.engine.limit, Ordering::Relaxed);
    SMOOTHING.store(
        match s.engine.smoothing {
            Smoothing::Off => 0,
            Smoothing::Standard => 1,
            Smoothing::Strong => 2,
        },
        Ordering::Relaxed,
    );
    // Ramené dans 0–10 ms avant conversion : la valeur tient toujours dans un u32.
    let debounce_us = (s.engine.debounce_ms.clamp(0.0, 10.0) * 1000.0).round() as u32;
    DEBOUNCE_US.store(debounce_us, Ordering::Relaxed);
    LEFT.store(s.left, Ordering::Relaxed);
    RIGHT.store(s.right, Ordering::Relaxed);
    GLOBAL.store(s.scope == Scope::Global, Ordering::Relaxed);
}

/// Réglages du moteur et boutons limités, lus par le callback. Sans allocation ni verrou.
#[inline]
pub(crate) fn load() -> (cps_engine::Settings, bool, bool) {
    let engine = cps_engine::Settings {
        mode: match MODE.load(Ordering::Relaxed) {
            1 => Mode::NoDebounce,
            _ => Mode::Smart,
        },
        limit: LIMIT.load(Ordering::Relaxed),
        smoothing: match SMOOTHING.load(Ordering::Relaxed) {
            0 => Smoothing::Off,
            2 => Smoothing::Strong,
            _ => Smoothing::Standard,
        },
        debounce_ms: f64::from(DEBOUNCE_US.load(Ordering::Relaxed)) / 1000.0,
    };
    (
        engine,
        LEFT.load(Ordering::Relaxed),
        RIGHT.load(Ordering::Relaxed),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publish_then_load_round_trips() {
        let _guard = crate::test_lock();
        let s = Settings {
            engine: cps_engine::Settings {
                mode: Mode::NoDebounce,
                limit: 12,
                smoothing: Smoothing::Strong,
                debounce_ms: 4.0,
            },
            left: false,
            right: true,
            scope: Scope::Global,
        };
        publish(&s);
        assert_eq!(load(), (s.engine, false, true));
        assert!(GLOBAL.load(Ordering::Relaxed));
        // Debounce hors bornes ramené à 10 ms.
        publish(&Settings {
            engine: cps_engine::Settings {
                debounce_ms: 50.0,
                ..cps_engine::Settings::default()
            },
            ..Settings::default()
        });
        assert_eq!(load().0.debounce_ms, 10.0);
        publish(&Settings::default());
        assert_eq!(load(), (cps_engine::Settings::default(), true, false));
    }
}
