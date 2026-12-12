//! Logique de limitation de Wildya CPS Limiter.
//!
//! Cette crate décide, pour chaque appui, s'il est transmis ou supprimé, et avec quelle raison.
//! Elle ne dépend que de la bibliothèque standard : aucun appel système, aucune lecture d'horloge
//! (l'instant est toujours un paramètre), aucun `unsafe`. Elle se compile et se teste sous Linux.
//!
//! Règles : `docs/architecture/CPS_ALGORITHM.md`. Décisions : `docs/adr/ADR-001.md`.

#![forbid(unsafe_code)]

/// Largeur de la fenêtre glissante, en millisecondes : 20 ticks du jeu.
pub const WINDOW_MS: f64 = 1000.0;

/// Limite maximale réglable, en appuis par seconde.
pub const MAX_LIMIT: u32 = 20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_is_twenty_ticks() {
        assert!((WINDOW_MS / 50.0 - 20.0).abs() < f64::EPSILON);
        assert_eq!(MAX_LIMIT, 20);
    }
}
