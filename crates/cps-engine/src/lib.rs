//! Logique de limitation de Wildya CPS Limiter.
//!
//! Cette crate décide, pour chaque appui, s'il est transmis ou supprimé, et avec quelle raison.
//! Elle ne dépend que de la bibliothèque standard : aucun appel système, aucune lecture d'horloge
//! (l'instant est toujours un paramètre), aucun `unsafe`. Elle se compile et se teste sous Linux.
//!
//! Règles : `docs/architecture/CPS_ALGORITHM.md`. Décisions : `docs/adr/ADR-001.md`.

#![forbid(unsafe_code)]

pub mod limiter;
pub mod stats;
pub mod window;

pub use limiter::{Limiter, MAX_DEBOUNCE_MS, Mode, Reason, Settings, Smoothing};
pub use stats::{Cps, Outcome, Stats, Totals};
pub use window::Window;

/// Largeur de la fenêtre glissante, en millisecondes : 20 ticks du jeu.
pub const WINDOW_MS: f64 = 1000.0;

/// Limite maximale réglable, en appuis par seconde.
pub const MAX_LIMIT: u32 = 20;

/// Bouton limité. Chacun a son propre état : le clic gauche et le clic droit ne partagent ni
/// leur fenêtre, ni leur front, ni leur seau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    Left,
    Right,
}

/// Une valeur par bouton.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ByButton<T> {
    pub left: T,
    pub right: T,
}

impl<T> ByButton<T> {
    pub fn get(&self, button: Button) -> &T {
        match button {
            Button::Left => &self.left,
            Button::Right => &self.right,
        }
    }

    pub fn get_mut(&mut self, button: Button) -> &mut T {
        match button {
            Button::Left => &mut self.left,
            Button::Right => &mut self.right,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_have_separate_state() {
        let mut w: ByButton<Window> = ByButton::default();
        w.get_mut(Button::Left).push(10.0);
        assert_eq!(w.get(Button::Left).last(), Some(10.0));
        assert_eq!(w.get(Button::Right).last(), None);
    }

    #[test]
    fn window_is_twenty_ticks() {
        assert!((WINDOW_MS / 50.0 - 20.0).abs() < f64::EPSILON);
        assert_eq!(MAX_LIMIT, 20);
    }
}
