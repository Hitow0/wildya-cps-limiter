//! CPS affichés, calculés par le thread d'instantanés, jamais dans le callback de la souris.

use std::collections::VecDeque;

use crate::WINDOW_MS;

/// CPS sur la dernière seconde glissante.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cps {
    pub detected: u32,
    pub passed: u32,
    pub blocked: u32,
}

/// Appuis physiques de la dernière seconde.
#[derive(Debug, Clone, Default)]
pub struct Stats {
    /// Instant de l'appui, et s'il a été bloqué.
    recent: VecDeque<(f64, bool)>,
}

impl Stats {
    /// Enregistre un appui. Les instants doivent être croissants.
    pub fn record(&mut self, t: f64, blocked: bool) {
        self.recent.push_back((t, blocked));
        while self
            .recent
            .front()
            .is_some_and(|&(x, _)| x <= t - WINDOW_MS)
        {
            self.recent.pop_front();
        }
    }

    /// CPS détectés, transmis et bloqués dans ]t − 1000, t].
    pub fn cps(&self, t: f64) -> Cps {
        let mut cps = Cps::default();
        for &(x, blocked) in &self.recent {
            if x > t - WINDOW_MS && x <= t {
                cps.detected += 1;
                if blocked {
                    cps.blocked += 1;
                } else {
                    cps.passed += 1;
                }
            }
        }
        cps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_last_second_only() {
        let mut s = Stats::default();
        assert_eq!(s.cps(0.0), Cps::default());
        for i in 0..30 {
            s.record(f64::from(i) * 50.0, i % 5 == 0);
        }
        // Dernier appui à 1450 ms : la fenêtre va de 451 à 1450, soit 20 appuis dont 4 bloqués.
        let now = s.cps(1450.0);
        assert_eq!((now.detected, now.passed, now.blocked), (20, 16, 4));
        assert_eq!(s.cps(1950.0).detected, 10);
        assert_eq!(s.cps(2450.0), Cps::default());
    }
}
