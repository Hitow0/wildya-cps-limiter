//! Décision sur chaque appui et chaque relâchement.
//!
//! Ordre de décision : `docs/architecture/CPS_ALGORITHM.md`. Aucune allocation, aucun appel
//! système, aucune lecture d'horloge : l'instant `t` (millisecondes, horloge monotone) et les
//! réglages sont fournis à chaque appel, pour qu'un changement de réglage s'applique à l'appui
//! suivant.

use crate::window::Window;
use crate::{Button, ByButton, MAX_LIMIT, MIN_LIMIT};

/// Limite proposée par défaut.
pub const DEFAULT_LIMIT: u32 = 18;

/// Debounce le plus long réglable, en millisecondes.
pub const MAX_DEBOUNCE_MS: f64 = 20.0;

/// Smart CPS : écart au-delà duquel un appui passe même si la limite est atteinte, pour que l'épée
/// ne s'arrête pas. L'animation d'un coup dure 6 ticks (300 ms) en 1.8.9
/// (`EntityLivingBase.getArmSwingAnimationEnd`), 4 avec Célérité II.
pub const MAX_HOLE_MS: f64 = 200.0;

/// Smart CPS : rafale permise au-dessus de la limite, en appuis.
const BUCKET: f64 = 3.0;

/// Mode du limiteur. Les deux sont exclusifs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Plafonne les CPS ; ne touche à rien tant que le joueur reste sous sa limite.
    Smart,
    /// Ignore un appui trop proche du précédent ; ne plafonne pas les CPS.
    Debounce,
}

/// Réglages lus à chaque décision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    /// Smart CPS : appuis par seconde glissante, de 10 à 20 (ramenée dans ces bornes).
    pub limit: u32,
    /// Debounce : écart minimal avec le front précédent du même bouton, de 0 à 20 ms ; 0 laisse
    /// tout passer.
    pub debounce_ms: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Smart,
            limit: DEFAULT_LIMIT,
            debounce_ms: 0.0,
        }
    }
}

/// Décision, avec sa raison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Appui transmis.
    Passed,
    /// Appui transmis, limite atteinte : sans lui, l'épée s'arrêterait.
    KeptSwinging,
    /// Relâchement : toujours transmis.
    Released,
    /// Bloqué : la limite est déjà atteinte sur la seconde glissante.
    Limit,
    /// Bloqué : au-dessus de la limite, appuis étalés sur la seconde.
    Spread,
    /// Bloqué par le debounce.
    Bounce,
}

impl Reason {
    /// L'événement est-il supprimé ?
    pub fn is_blocked(self) -> bool {
        matches!(self, Reason::Limit | Reason::Spread | Reason::Bounce)
    }
}

/// État d'un bouton.
#[derive(Debug, Clone)]
struct ButtonState {
    /// Tous les appuis physiques.
    detected: Window,
    /// Les appuis transmis.
    passed: Window,
    /// Front : dernier appui transmis, ou relâchement d'un appui transmis.
    last_edge: f64,
    /// Le dernier appui a été bloqué : son relâchement n'est pas un front.
    press_blocked: bool,
    /// Rafale restante. Infinie au départ : le premier remplissage la ramène au plafond.
    tokens: f64,
    tokens_at: f64,
}

impl ButtonState {
    const fn new() -> Self {
        Self {
            detected: Window::new(),
            passed: Window::new(),
            last_edge: f64::NEG_INFINITY,
            press_blocked: false,
            tokens: f64::INFINITY,
            tokens_at: f64::NEG_INFINITY,
        }
    }

    fn last_pass(&self) -> f64 {
        self.passed.last().unwrap_or(f64::NEG_INFINITY)
    }

    fn on_press(&mut self, t: f64, settings: &Settings) -> Reason {
        let limit = settings.limit.clamp(MIN_LIMIT, MAX_LIMIT);
        // Les fenêtres et la rafale suivent aussi en mode Debounce : un passage en Smart CPS tient
        // compte de la dernière seconde.
        self.detected.push(t);
        let elapsed = (t - self.tokens_at).max(0.0);
        self.tokens = (self.tokens + elapsed * f64::from(limit) / 1000.0).min(BUCKET);
        self.tokens_at = t;

        let reason = match settings.mode {
            Mode::Smart => self.smart(t, limit as usize),
            Mode::Debounce => self.debounce(t, settings.debounce_ms.clamp(0.0, MAX_DEBOUNCE_MS)),
        };
        self.press_blocked = reason.is_blocked();
        if !self.press_blocked {
            self.passed.push(t);
            self.tokens = (self.tokens - 1.0).max(0.0);
            self.last_edge = t;
        }
        reason
    }

    fn debounce(&self, t: f64, debounce_ms: f64) -> Reason {
        if t - self.last_edge < debounce_ms {
            Reason::Bounce
        } else {
            Reason::Passed
        }
    }

    fn smart(&self, t: f64, limit: usize) -> Reason {
        if !self.detected.has_at_least(limit + 1, t) {
            // Le joueur n'a pas dépassé sa limite sur la dernière seconde : rien n'est retiré.
            return Reason::Passed;
        }
        let gap = t - self.last_pass();
        let full = self.passed.has_at_least(limit, t);
        if gap >= MAX_HOLE_MS && !self.passed.has_at_least(MAX_LIMIT as usize, t) {
            return if full {
                Reason::KeptSwinging
            } else {
                Reason::Passed
            };
        }
        if full {
            Reason::Limit
        } else if self.tokens < 1.0 {
            Reason::Spread
        } else {
            Reason::Passed
        }
    }

    fn on_release(&mut self, t: f64) {
        // Le jeu n'a pas vu un appui bloqué : son relâchement n'est pas un front. Sans cela, des
        // clics rapides et longs seraient tous pris pour des rebonds, et l'épée s'arrêterait.
        if !self.press_blocked {
            self.last_edge = t;
        }
    }
}

/// Limiteur des deux boutons.
#[derive(Debug, Clone)]
pub struct Limiter {
    buttons: ByButton<ButtonState>,
}

impl Default for Limiter {
    fn default() -> Self {
        Self::new()
    }
}

impl Limiter {
    pub const fn new() -> Self {
        Self {
            buttons: ByButton {
                left: ButtonState::new(),
                right: ButtonState::new(),
            },
        }
    }

    /// Décide pour un appui à l'instant `t`. Temps constant, aucune allocation.
    pub fn on_press(&mut self, button: Button, t: f64, settings: &Settings) -> Reason {
        self.buttons.get_mut(button).on_press(t, settings)
    }

    /// Un relâchement est toujours transmis.
    pub fn on_release(&mut self, button: Button, t: f64) -> Reason {
        self.buttons.get_mut(button).on_release(t);
        Reason::Released
    }

    /// Appuis transmis dans ]t − 1000, t] pour un bouton.
    pub fn transmitted(&self, button: Button, t: f64) -> usize {
        self.buttons.get(button).passed.count(t)
    }

    /// Remet tout à zéro (sortie de veille).
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: Button = Button::Left;

    fn smart(limit: u32) -> Settings {
        Settings {
            mode: Mode::Smart,
            limit,
            debounce_ms: 0.0,
        }
    }

    fn debounce(ms: f64) -> Settings {
        Settings {
            mode: Mode::Debounce,
            limit: DEFAULT_LIMIT,
            debounce_ms: ms,
        }
    }

    /// Un appui toutes les `every` ms pendant `ms` ; renvoie (instant, décision).
    fn hold_rate(l: &mut Limiter, s: &Settings, every: f64, ms: f64) -> Vec<(f64, Reason)> {
        let n = (ms / every) as u32;
        (0..n)
            .map(|i| {
                let t = f64::from(i) * every;
                (t, l.on_press(L, t, s))
            })
            .collect()
    }

    fn passes(decisions: &[(f64, Reason)]) -> Vec<f64> {
        decisions
            .iter()
            .filter(|(_, r)| !r.is_blocked())
            .map(|(t, _)| *t)
            .collect()
    }

    #[test]
    fn under_the_limit_nothing_is_removed() {
        for limit in MIN_LIMIT..=MAX_LIMIT {
            // Un peu plus que 1000 / N : l'arrondi ne doit pas ajouter un appui à la seconde.
            let every = 1000.001 / f64::from(limit);
            let d = hold_rate(&mut Limiter::new(), &smart(limit), every, 5000.0);
            assert!(d.iter().all(|(_, r)| *r == Reason::Passed), "{limit}");
        }
    }

    /// Une rafale très serrée passe entière tant qu'elle ne dépasse pas la limite.
    #[test]
    fn a_tight_burst_up_to_the_limit_passes() {
        let mut l = Limiter::new();
        for i in 0..18 {
            assert_eq!(
                l.on_press(L, f64::from(i) * 5.0, &smart(18)),
                Reason::Passed
            );
        }
        assert_eq!(l.on_press(L, 90.0, &smart(18)), Reason::Limit);
    }

    /// Exemple « Smart CPS, limite 18 » de CPS_ALGORITHM.md : 33 CPS.
    #[test]
    fn smart_18_example() {
        let d = hold_rate(&mut Limiter::new(), &smart(18), 30.0, 1200.0);
        let at = |t: f64| d.iter().find(|(x, _)| *x == t).map(|(_, r)| *r);
        assert_eq!(at(510.0), Some(Reason::Passed));
        assert_eq!(at(540.0), Some(Reason::Limit));
        assert_eq!(at(690.0), Some(Reason::Limit));
        assert_eq!(at(720.0), Some(Reason::KeptSwinging));
        assert_eq!(at(930.0), Some(Reason::KeptSwinging));
    }

    /// Jusqu'à 40 CPS, l'épée ne s'arrête pas et le serveur ne voit jamais plus de 20 CPS. À 19 et
    /// 20, il reste trop peu de marge sous le serveur pour le garantir à toute cadence.
    #[test]
    fn the_sword_never_stops() {
        for limit in MIN_LIMIT..=DEFAULT_LIMIT {
            for rate in 11..=40 {
                let every = 1000.0 / f64::from(rate);
                let d = hold_rate(&mut Limiter::new(), &smart(limit), every, 10_000.0);
                let p = passes(&d);
                let hole = p.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
                assert!(
                    hole < 300.0,
                    "limite {limit}, {rate} CPS : trou de {hole} ms"
                );
                for (i, t) in p.iter().enumerate() {
                    let inside = p[..=i].iter().filter(|x| **x > t - 1000.0).count();
                    assert!(
                        inside <= 20,
                        "limite {limit}, {rate} CPS : {inside} transmis"
                    );
                }
            }
        }
    }

    /// Passé la première seconde, la cadence transmise reste proche de la limite.
    #[test]
    fn sustained_rate_settles_at_the_limit() {
        for (limit, rate) in [(10, 20), (14, 25), (18, 25), (18, 30), (20, 30)] {
            let every = 1000.0 / f64::from(rate);
            let d = hold_rate(&mut Limiter::new(), &smart(limit), every, 21_000.0);
            let kept = passes(&d).iter().filter(|t| **t >= 1000.0).count() as f64 / 20.0;
            let limit = f64::from(limit);
            assert!(
                kept > limit * 0.93 && kept < limit * 1.03,
                "{limit} : {kept}"
            );
        }
    }

    /// Butterfly : deux doigts, appuis par paires serrées. Sur chaque seconde, le jeu reçoit au
    /// plus 2 appuis de moins que la limite.
    #[test]
    fn a_butterfly_over_the_limit_stays_close_to_it() {
        let mut l = Limiter::new();
        for i in 0..240 {
            let t = f64::from(i / 2) * 90.0 + f64::from(i % 2) * 20.0;
            l.on_press(L, t, &smart(18));
            if t >= 1000.0 {
                let kept = l.transmitted(L, t);
                assert!((16..=18).contains(&kept), "{t} ms : {kept} transmis");
            }
        }
    }

    #[test]
    fn limit_is_clamped_to_10_and_20() {
        for (asked, kept) in [(0, 10), (9, 10), (99, 20)] {
            let mut l = Limiter::new();
            let passed = (0..40)
                .filter(|&i| l.on_press(L, f64::from(i), &smart(asked)) == Reason::Passed)
                .count();
            assert_eq!(passed, kept);
        }
    }

    #[test]
    fn a_new_limit_applies_to_the_next_press() {
        let mut l = Limiter::new();
        for i in 0..15 {
            assert_eq!(
                l.on_press(L, f64::from(i) * 40.0, &smart(18)),
                Reason::Passed
            );
        }
        assert_eq!(l.on_press(L, 600.0, &smart(10)), Reason::Limit);
        assert_eq!(l.on_press(L, 630.0, &smart(20)), Reason::Passed);
    }

    /// Exemple « Debounce 10 ms » de CPS_ALGORITHM.md.
    #[test]
    fn debounce_example() {
        let s = debounce(10.0);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &s), Reason::Passed);
        assert_eq!(l.on_press(L, 4.0, &s), Reason::Bounce);
        l.on_release(L, 6.0);
        assert_eq!(l.on_press(L, 12.0, &s), Reason::Passed);
        l.on_release(L, 40.0);
        assert_eq!(l.on_press(L, 45.0, &s), Reason::Bounce);
        assert_eq!(l.on_press(L, 80.0, &s), Reason::Passed);
    }

    /// Clics rapides et longs : 15 ms seulement entre un relâchement et l'appui suivant. Au plus un
    /// appui sur deux est pris pour un rebond, jamais toute la série.
    #[test]
    fn debounce_never_blocks_a_whole_series() {
        let s = debounce(MAX_DEBOUNCE_MS);
        let mut l = Limiter::new();
        let mut blocked_in_a_row = 0;
        for i in 0..100 {
            let t = f64::from(i) * 40.0;
            if l.on_press(L, t, &s).is_blocked() {
                blocked_in_a_row += 1;
            } else {
                blocked_in_a_row = 0;
            }
            assert!(blocked_in_a_row <= 1, "appui {i}");
            l.on_release(L, t + 25.0);
        }
    }

    #[test]
    fn debounce_does_not_cap_and_zero_passes_everything() {
        let d = hold_rate(&mut Limiter::new(), &debounce(20.0), 25.0, 2000.0);
        assert!(d.iter().all(|(_, r)| *r == Reason::Passed));
        let d = hold_rate(&mut Limiter::new(), &debounce(0.0), 1.0, 200.0);
        assert!(d.iter().all(|(_, r)| *r == Reason::Passed));
    }

    #[test]
    fn debounce_is_clamped_to_20_ms() {
        let mut l = Limiter::new();
        l.on_press(L, 0.0, &debounce(50.0));
        assert_eq!(l.on_press(L, 19.9, &debounce(50.0)), Reason::Bounce);
        assert_eq!(l.on_press(L, 20.0, &debounce(50.0)), Reason::Passed);
        assert_eq!(l.on_press(L, 20.1, &debounce(-3.0)), Reason::Passed);
    }

    /// Les modes sont exclusifs : le Smart CPS n'applique pas le debounce réglé.
    #[test]
    fn smart_ignores_the_debounce() {
        let s = Settings {
            debounce_ms: 20.0,
            ..smart(18)
        };
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &s), Reason::Passed);
        assert_eq!(l.on_press(L, 5.0, &s), Reason::Passed);
    }

    #[test]
    fn switching_to_smart_counts_the_last_second() {
        let mut l = Limiter::new();
        for i in 0..20 {
            l.on_press(L, f64::from(i) * 25.0, &debounce(0.0));
        }
        assert_eq!(l.transmitted(L, 500.0), 20);
        assert_eq!(l.on_press(L, 500.0, &smart(18)), Reason::Limit);
    }

    #[test]
    fn buttons_are_independent_and_reset_forgets() {
        let mut l = Limiter::new();
        for i in 0..10 {
            l.on_press(L, f64::from(i), &smart(10));
        }
        assert_eq!(l.on_press(L, 11.0, &smart(10)), Reason::Limit);
        assert_eq!(l.on_press(Button::Right, 11.0, &smart(10)), Reason::Passed);
        assert_eq!(l.on_release(L, 12.0), Reason::Released);
        l.reset();
        assert_eq!(l.on_press(L, 13.0, &smart(10)), Reason::Passed);
    }
}
