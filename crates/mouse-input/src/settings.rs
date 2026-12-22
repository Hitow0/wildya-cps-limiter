//! Réglages lus à chaque appui : publiés dans des atomiques, effet sur l'événement suivant.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use cps_engine::{MAX_DEBOUNCE_MS, Mode};

/// Fenêtres où le limiteur filtre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Seulement quand une fenêtre Minecraft prise en charge est au premier plan.
    Minecraft,
    /// Partout.
    Global,
}

/// Réglages de l'entrée.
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
static DEBOUNCE_US: AtomicU32 = AtomicU32::new(0);
static LEFT: AtomicBool = AtomicBool::new(true);
static RIGHT: AtomicBool = AtomicBool::new(false);
static GLOBAL: AtomicBool = AtomicBool::new(false);

/// Publie des réglages. Effet sur l'événement suivant.
pub(crate) fn publish(s: &Settings) {
    MODE.store(
        match s.engine.mode {
            Mode::Smart => 0,
            Mode::Debounce => 1,
        },
        Ordering::Relaxed,
    );
    LIMIT.store(s.engine.limit, Ordering::Relaxed);
    // Borné avant conversion : la valeur tient toujours dans un u32.
    let debounce_us = (s.engine.debounce_ms.clamp(0.0, MAX_DEBOUNCE_MS) * 1000.0).round() as u32;
    DEBOUNCE_US.store(debounce_us, Ordering::Relaxed);
    LEFT.store(s.left, Ordering::Relaxed);
    RIGHT.store(s.right, Ordering::Relaxed);
    GLOBAL.store(s.scope == Scope::Global, Ordering::Relaxed);
}

/// Périmètre global ?
pub(crate) fn is_global() -> bool {
    GLOBAL.load(Ordering::Relaxed)
}

/// Réglages du moteur et boutons limités, lus à chaque appui. Sans allocation ni verrou.
#[inline]
pub(crate) fn load() -> (cps_engine::Settings, bool, bool) {
    let engine = cps_engine::Settings {
        mode: match MODE.load(Ordering::Relaxed) {
            1 => Mode::Debounce,
            _ => Mode::Smart,
        },
        limit: LIMIT.load(Ordering::Relaxed),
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
                mode: Mode::Debounce,
                limit: 12,
                debounce_ms: 4.0,
            },
            left: false,
            right: true,
            scope: Scope::Global,
        };
        publish(&s);
        assert_eq!(load(), (s.engine, false, true));
        assert!(is_global());
        // Debounce hors bornes ramené à 20 ms.
        publish(&Settings {
            engine: cps_engine::Settings {
                debounce_ms: 50.0,
                ..cps_engine::Settings::default()
            },
            ..Settings::default()
        });
        assert_eq!(load().0.debounce_ms, 20.0);
        publish(&Settings::default());
        assert_eq!(load(), (cps_engine::Settings::default(), true, false));
    }
}
