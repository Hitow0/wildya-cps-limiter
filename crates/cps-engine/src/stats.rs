//! Statistiques affichées (WCL-015), calculées par le thread de statistiques, jamais dans le hook.
//!
//! Ce module peut allouer : il garde les appuis des 10 dernières secondes. Les formules sont celles
//! de la maquette validée et de `docs/architecture/CPS_ALGORITHM.md` (« Statistiques affichées »).

use std::collections::VecDeque;

use crate::WINDOW_MS;

/// Période couverte par la fluidité et la régularité.
pub const RECENT_MS: f64 = 10_000.0;
/// Tranche de la fluidité : un tick du jeu.
pub const SLOT_MS: f64 = 50.0;
/// Un écart plus long est une pause, pas un intervalle de rafale : hors régularité.
pub const PAUSE_MS: f64 = 300.0;
/// Intervalles nécessaires pour afficher une régularité.
pub const MIN_INTERVALS: usize = 5;

/// Sort d'un appui pour l'affichage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Blocked,
    /// Clic injecté par un logiciel : ni compté dans les CPS, ni filtré.
    Ignored,
}

/// CPS sur la dernière seconde glissante.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cps {
    pub detected: u32,
    pub passed: u32,
    pub blocked: u32,
}

/// Totaux de la session.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totals {
    pub detected: u32,
    pub passed: u32,
    pub blocked: u32,
    pub ignored: u32,
}

/// Agrégateur des appuis récents.
#[derive(Debug, Clone, Default)]
pub struct Stats {
    recent: VecDeque<(f64, Outcome)>,
    totals: Totals,
    peak: u32,
}

impl Stats {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enregistre un appui. Les instants doivent être croissants.
    pub fn record(&mut self, t: f64, outcome: Outcome) {
        let totals = &mut self.totals;
        match outcome {
            Outcome::Passed => {
                totals.detected = totals.detected.saturating_add(1);
                totals.passed = totals.passed.saturating_add(1);
            }
            Outcome::Blocked => {
                totals.detected = totals.detected.saturating_add(1);
                totals.blocked = totals.blocked.saturating_add(1);
            }
            Outcome::Ignored => totals.ignored = totals.ignored.saturating_add(1),
        }
        self.recent.push_back((t, outcome));
        self.forget_before(t - RECENT_MS);
        if outcome != Outcome::Ignored {
            self.peak = self.peak.max(self.cps(t).detected);
        }
    }

    fn forget_before(&mut self, limit: f64) {
        while self.recent.front().is_some_and(|&(t, _)| t < limit) {
            self.recent.pop_front();
        }
    }

    fn within(&self, from_excluded: f64, to: f64) -> impl Iterator<Item = &(f64, Outcome)> {
        self.recent
            .iter()
            .filter(move |&&(t, _)| t > from_excluded && t <= to)
    }

    /// CPS détectés, transmis et bloqués dans ]t − 1000, t]. Les clics ignorés ne comptent pas.
    pub fn cps(&self, t: f64) -> Cps {
        let mut cps = Cps::default();
        for &(_, outcome) in self.within(t - WINDOW_MS, t) {
            match outcome {
                Outcome::Passed => {
                    cps.detected += 1;
                    cps.passed += 1;
                }
                Outcome::Blocked => {
                    cps.detected += 1;
                    cps.blocked += 1;
                }
                Outcome::Ignored => {}
            }
        }
        cps
    }

    /// Fluidité sur 10 s, en pour cent : part des tranches de 50 ms contenant un appui détecté
    /// qui contiennent aussi un appui transmis. Aucune valeur sans appui détecté.
    pub fn fluidity(&self, t: f64) -> Option<u32> {
        // Les tranches sont comptées depuis t : au plus 201 sur 10 s.
        let mut with_press = [false; 201];
        let mut with_pass = [false; 201];
        for &(at, outcome) in &self.recent {
            if at > t || at < t - RECENT_MS || outcome == Outcome::Ignored {
                continue;
            }
            let k = ((t - at) / SLOT_MS) as usize;
            if let (Some(press), Some(pass)) = (with_press.get_mut(k), with_pass.get_mut(k)) {
                *press = true;
                if outcome == Outcome::Passed {
                    *pass = true;
                }
            }
        }
        let slots = with_press.iter().filter(|&&p| p).count();
        if slots == 0 {
            return None;
        }
        let served = with_press
            .iter()
            .zip(&with_pass)
            .filter(|&(&p, &s)| p && s)
            .count();
        Some(((served * 100) as f64 / slots as f64).round() as u32)
    }

    /// Régularité sur 10 s : écart-type des intervalles entre appuis transmis, en ms. Les pauses
    /// (300 ms et plus) sont exclues ; il faut au moins 5 intervalles.
    pub fn regularity(&self, t: f64) -> Option<f64> {
        let mut previous: Option<f64> = None;
        let mut intervals = Vec::new();
        for &(at, outcome) in &self.recent {
            if at < t - RECENT_MS || at > t || outcome != Outcome::Passed {
                continue;
            }
            if let Some(p) = previous
                && at - p < PAUSE_MS
            {
                intervals.push(at - p);
            }
            previous = Some(at);
        }
        if intervals.len() < MIN_INTERVALS {
            return None;
        }
        let n = intervals.len() as f64;
        let mean = intervals.iter().sum::<f64>() / n;
        let variance = intervals.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        Some(variance.sqrt())
    }

    /// Plus haut CPS détecté de la session.
    pub fn peak(&self) -> u32 {
        self.peak
    }

    pub fn totals(&self) -> Totals {
        self.totals
    }

    /// Remet la session à zéro. La fenêtre du moteur, elle, n'est pas touchée.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(stats: &mut Stats, from: f64, gap: f64, count: u32, outcome: Outcome) -> f64 {
        let mut t = from;
        for _ in 0..count {
            stats.record(t, outcome);
            t += gap;
        }
        t - gap
    }

    #[test]
    fn cps_counts_three_categories_on_the_sliding_second() {
        let mut s = Stats::new();
        // 0 à 900 : 10 appuis, un sur deux bloqué ; 2 clics injectés.
        for i in 0..10 {
            let outcome = if i % 2 == 0 {
                Outcome::Passed
            } else {
                Outcome::Blocked
            };
            s.record(f64::from(i) * 100.0, outcome);
        }
        s.record(950.0, Outcome::Ignored);
        s.record(960.0, Outcome::Ignored);
        assert_eq!(
            s.cps(960.0),
            Cps {
                detected: 10,
                passed: 5,
                blocked: 5
            }
        );
        // À 1000, l'appui de 0 sort (borne exclue).
        assert_eq!(s.cps(1000.0).detected, 9);
        assert_eq!(s.cps(1000.0).passed, 4);
        assert_eq!(s.cps(3000.0), Cps::default());
        assert_eq!(
            s.totals(),
            Totals {
                detected: 10,
                passed: 5,
                blocked: 5,
                ignored: 2
            }
        );
    }

    #[test]
    fn peak_is_the_highest_detected_cps() {
        let mut s = Stats::new();
        stream(&mut s, 0.0, 50.0, 20, Outcome::Passed); // 20 CPS
        stream(&mut s, 5000.0, 100.0, 10, Outcome::Blocked); // 10 CPS
        assert_eq!(s.peak(), 20);
        // Les clics injectés ne font pas monter le pic.
        stream(&mut s, 9000.0, 10.0, 50, Outcome::Ignored);
        assert_eq!(s.peak(), 20);
    }

    #[test]
    fn fluidity_is_the_share_of_served_slots() {
        let mut s = Stats::new();
        assert_eq!(s.fluidity(0.0), None);
        // Un appui toutes les 50 ms pendant 1 s, tous transmis : 100 %.
        let end = stream(&mut s, 25.0, 50.0, 20, Outcome::Passed);
        assert_eq!(s.fluidity(end), Some(100));
        // 20 appuis de plus, tous bloqués, dans d'autres tranches : 50 %.
        let end = stream(&mut s, end + 50.0, 50.0, 20, Outcome::Blocked);
        assert_eq!(s.fluidity(end), Some(50));
        // Plus de 10 s après : plus rien à mesurer.
        assert_eq!(s.fluidity(end + 10_001.0), None);
    }

    #[test]
    fn fluidity_counts_a_slot_served_by_any_press() {
        let mut s = Stats::new();
        // Même tranche : un bloqué puis un transmis, la tranche est servie.
        s.record(1000.0, Outcome::Blocked);
        s.record(1010.0, Outcome::Passed);
        assert_eq!(s.fluidity(1010.0), Some(100));
    }

    #[test]
    fn regularity_is_the_spread_of_burst_intervals() {
        let mut s = Stats::new();
        // Intervalles réguliers de 60 ms : écart-type nul.
        let end = stream(&mut s, 0.0, 60.0, 10, Outcome::Passed);
        assert_eq!(s.regularity(end), Some(0.0));
        // Une pause de 2 s ne compte pas.
        let end = stream(&mut s, end + 2000.0, 60.0, 3, Outcome::Passed);
        assert_eq!(s.regularity(end), Some(0.0));
        // 40 et 80 ms en alternance : moyenne 60, écart-type 20.
        let mut s = Stats::new();
        let mut t = 0.0;
        for i in 0..11 {
            s.record(t, Outcome::Passed);
            t += if i % 2 == 0 { 40.0 } else { 80.0 };
        }
        let r = s.regularity(t).unwrap_or(f64::NAN);
        assert!((r - 20.0).abs() < 1e-9, "{r}");
    }

    #[test]
    fn regularity_needs_five_intervals_of_passed_presses() {
        let mut s = Stats::new();
        let end = stream(&mut s, 0.0, 60.0, 5, Outcome::Passed);
        assert_eq!(s.regularity(end), None);
        stream(&mut s, end + 60.0, 60.0, 10, Outcome::Blocked);
        assert_eq!(s.regularity(end + 600.0), None);
    }

    #[test]
    fn only_ten_seconds_are_kept() {
        let mut s = Stats::new();
        stream(&mut s, 0.0, 10.0, 5000, Outcome::Passed);
        assert!(s.recent.len() <= 1001, "{}", s.recent.len());
        assert_eq!(s.totals().passed, 5000);
    }

    #[test]
    fn reset_clears_the_session() {
        let mut s = Stats::new();
        stream(&mut s, 0.0, 50.0, 20, Outcome::Passed);
        s.reset();
        assert_eq!(s.totals(), Totals::default());
        assert_eq!(s.peak(), 0);
        assert_eq!(s.cps(950.0), Cps::default());
    }
}
