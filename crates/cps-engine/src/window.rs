//! Fenêtre glissante des appuis transmis (WCL-016).
//!
//! Un anneau préalloué garde les [`RING`] derniers horodatages transmis. « Au moins N appuis
//! transmis dans ]t − 1000, t] » équivaut à « le N-ième transmis le plus récent date de moins de
//! 1000 ms » : le test lit une seule case, en temps constant, sans purge ni allocation.

use crate::{MAX_LIMIT, WINDOW_MS};

/// Taille de l'anneau : au moins la limite maximale.
pub const RING: usize = 32;

const _: () = assert!(RING >= MAX_LIMIT as usize);

/// Horodatages des derniers appuis transmis d'un bouton, en millisecondes.
#[derive(Debug, Clone)]
pub struct Window {
    times: [f64; RING],
    /// Case du prochain ajout.
    head: usize,
    /// Nombre de cases remplies, jusqu'à `RING`.
    len: usize,
}

impl Default for Window {
    fn default() -> Self {
        Self::new()
    }
}

impl Window {
    pub const fn new() -> Self {
        Self {
            times: [0.0; RING],
            head: 0,
            len: 0,
        }
    }

    /// Enregistre un appui transmis à l'instant `t`. Les instants doivent être croissants.
    pub fn push(&mut self, t: f64) {
        self.times[self.head] = t;
        self.head = (self.head + 1) % RING;
        if self.len < RING {
            self.len += 1;
        }
    }

    /// Le `k`-ième appui transmis le plus récent (`k` = 1 pour le dernier), s'il existe.
    pub fn nth_latest(&self, k: usize) -> Option<f64> {
        if k == 0 || k > self.len {
            return None;
        }
        Some(self.times[(self.head + RING - k) % RING])
    }

    /// Au moins `n` appuis transmis dans ]t − 1000, t] ? Borne t − 1000 exclue. Temps constant.
    /// `n` au-delà de [`RING`] n'est jamais atteint (la limite maximale est 20).
    pub fn has_at_least(&self, n: usize, t: f64) -> bool {
        if n == 0 {
            return true;
        }
        self.nth_latest(n).is_some_and(|tn| tn > t - WINDOW_MS)
    }

    /// Nombre d'appuis transmis dans ]t − 1000, t], au plus [`RING`]. Pour l'affichage et les
    /// tests ; la décision utilise [`Window::has_at_least`].
    pub fn count(&self, t: f64) -> usize {
        (1..=self.len)
            .take_while(|&k| self.nth_latest(k).is_some_and(|tk| tk > t - WINDOW_MS))
            .count()
    }

    /// Dernier appui transmis, s'il y en a un.
    pub fn last(&self) -> Option<f64> {
        self.nth_latest(1)
    }

    /// Vide la fenêtre (sortie de veille de Windows).
    pub fn clear(&mut self) {
        self.len = 0;
        self.head = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_window() {
        let w = Window::new();
        assert!(w.has_at_least(0, 0.0));
        assert!(!w.has_at_least(1, 0.0));
        assert_eq!(w.count(0.0), 0);
        assert_eq!(w.last(), None);
    }

    #[test]
    fn nth_latest_counts_from_the_newest() {
        let mut w = Window::new();
        for t in [10.0, 20.0, 30.0] {
            w.push(t);
        }
        assert_eq!(w.nth_latest(1), Some(30.0));
        assert_eq!(w.nth_latest(3), Some(10.0));
        assert_eq!(w.nth_latest(4), None);
        assert_eq!(w.nth_latest(0), None);
    }

    #[test]
    fn lower_bound_is_excluded() {
        let mut w = Window::new();
        w.push(0.0);
        assert!(w.has_at_least(1, 999.9));
        // L'appui de 0 est exactement à t − 1000 : hors de ]t − 1000, t].
        assert!(!w.has_at_least(1, 1000.0));
        assert_eq!(w.count(1000.0), 0);
    }

    #[test]
    fn ring_wraps_without_growing() {
        let mut w = Window::new();
        for i in 0..100 {
            w.push(f64::from(i) * 10.0);
        }
        // 32 cases : les 32 derniers appuis (de 680 à 990) restent lisibles.
        assert_eq!(w.nth_latest(1), Some(990.0));
        assert_eq!(w.nth_latest(RING), Some(680.0));
        assert_eq!(w.nth_latest(RING + 1), None);
        assert!(w.has_at_least(20, 990.0));
        assert_eq!(w.count(990.0), RING);
    }

    #[test]
    fn has_at_least_matches_count() {
        let mut w = Window::new();
        let mut t = 0.0;
        for i in 0..400u32 {
            t += f64::from(5 + (i * 37) % 90);
            w.push(t);
            for probe in [t, t + 200.0, t + 700.0, t + 999.0, t + 1000.0] {
                let c = w.count(probe);
                for n in 1..=20 {
                    assert_eq!(w.has_at_least(n, probe), c >= n, "n {n}, t {probe}");
                }
            }
        }
    }

    /// Générateur pseudo-aléatoire déterministe (xorshift), pour rejouer un échec à l'identique.
    fn next(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    #[test]
    fn gate_never_lets_more_than_n_per_second() {
        for start in 1..=200u64 {
            let mut seed = start.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let n = 1 + (next(&mut seed) % 20) as usize;
            let mut w = Window::new();
            let mut passed = Vec::new();
            let mut t = 0.0;
            for _ in 0..600 {
                // Rafales serrées, butterfly et pauses, au hasard.
                t += match next(&mut seed) % 10 {
                    0 => 200.0 + (next(&mut seed) % 800) as f64,
                    1..=4 => (next(&mut seed) % 8) as f64 + 0.5,
                    _ => 20.0 + (next(&mut seed) % 60) as f64,
                };
                if !w.has_at_least(n, t) {
                    w.push(t);
                    passed.push(t);
                }
            }
            for &end in &passed {
                let inside = passed
                    .iter()
                    .filter(|&&p| p > end - WINDOW_MS && p <= end)
                    .count();
                assert!(
                    inside <= n,
                    "graine {start}, limite {n} : {inside} transmis avant {end}"
                );
            }
        }
    }

    #[test]
    fn clear_empties_the_window() {
        let mut w = Window::new();
        w.push(5.0);
        w.clear();
        assert_eq!(w.last(), None);
        assert!(!w.has_at_least(1, 5.0));
    }
}
