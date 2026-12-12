//! Décision sur chaque appui et chaque relâchement (WCL-017).
//!
//! Ordre de décision : `docs/architecture/CPS_ALGORITHM.md`. Aucune allocation, aucun appel
//! système, aucune lecture d'horloge : l'instant `t` (millisecondes, horloge monotone) et les
//! réglages sont fournis à chaque appel, pour que le hook les lise dans ses valeurs atomiques et
//! qu'un changement de réglage s'applique à l'appui suivant.

use crate::window::Window;
use crate::{Button, ByButton, MAX_LIMIT};

/// Écart minimal avec le dernier appui transmis quand le lissage agit : un demi-tick.
pub const HALF_TICK_MS: f64 = 25.0;

/// Le lissage n'agit qu'à partir de N − 3 appuis transmis dans la seconde (révision de D3).
pub const NEAR_LIMIT: u32 = 3;

/// Le seau de lissage se remplit à 95 % de la limite.
pub const REFILL_SHARE: f64 = 0.95;

/// Limite proposée par défaut.
pub const DEFAULT_LIMIT: u32 = 18;

/// Debounce le plus long réglable, en millisecondes (D11).
pub const MAX_DEBOUNCE_MS: f64 = 10.0;

/// Mode du limiteur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Smart CPS Limiter : debounce, fenêtre glissante et lissage.
    Smart,
    /// Aucun filtrage : tout passe, la fenêtre continue d'enregistrer les appuis.
    NoDebounce,
}

/// Niveau de lissage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Smoothing {
    /// Fenêtre seule.
    Off,
    /// Demi-tick et seau de 2 jetons.
    Standard,
    /// Demi-tick et seau de 1,5 jeton.
    Strong,
}

impl Smoothing {
    /// Plafond du seau de jetons ; 0 sans lissage.
    pub fn bucket_cap(self) -> f64 {
        match self {
            Smoothing::Off => 0.0,
            Smoothing::Standard => 2.0,
            Smoothing::Strong => 1.5,
        }
    }
}

/// Réglages lus à chaque décision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    /// Appuis transmis au plus par seconde glissante, de 1 à 20 (ramenée dans ces bornes).
    pub limit: u32,
    pub smoothing: Smoothing,
    /// Écart minimal entre deux fronts du même bouton, de 0 à 10 ms ; 0 désactive le debounce.
    pub debounce_ms: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Smart,
            limit: DEFAULT_LIMIT,
            smoothing: Smoothing::Standard,
            debounce_ms: 0.0,
        }
    }
}

/// Décision, avec sa raison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Appui transmis.
    Passed,
    /// Appui transmis sans filtre (No Debounce).
    Unfiltered,
    /// Relâchement : toujours transmis.
    Released,
    /// Bloqué : N appuis déjà transmis dans la seconde glissante.
    Limit,
    /// Bloqué par le lissage : moins d'un demi-tick depuis le dernier transmis.
    SameTick,
    /// Bloqué par le lissage : seau vide.
    Burst,
    /// Bloqué par le debounce : rebond probable.
    Bounce,
}

impl Reason {
    /// L'événement est-il supprimé ?
    pub fn is_blocked(self) -> bool {
        matches!(
            self,
            Reason::Limit | Reason::SameTick | Reason::Burst | Reason::Bounce
        )
    }
}

/// État d'un bouton.
#[derive(Debug, Clone)]
struct ButtonState {
    window: Window,
    /// Front : dernier appui non rejeté par le debounce, ou dernier relâchement.
    last_edge: f64,
    last_pass: f64,
    /// Jetons du seau. Infini au départ : le premier remplissage le ramène au plafond (plein).
    tokens: f64,
    tokens_at: f64,
}

impl ButtonState {
    const fn new() -> Self {
        Self {
            window: Window::new(),
            last_edge: f64::NEG_INFINITY,
            last_pass: f64::NEG_INFINITY,
            tokens: f64::INFINITY,
            tokens_at: f64::NEG_INFINITY,
        }
    }

    fn on_press(&mut self, t: f64, settings: &Settings) -> Reason {
        if settings.mode == Mode::NoDebounce {
            // Tout passe, mais la fenêtre et le dernier transmis suivent : un retour en Smart
            // tient compte de la dernière seconde.
            self.last_edge = t;
            self.window.push(t);
            self.last_pass = t;
            return Reason::Unfiltered;
        }
        let debounce = settings.debounce_ms.clamp(0.0, MAX_DEBOUNCE_MS);
        if debounce > 0.0 && t - self.last_edge < debounce {
            // Rebond : le front ne bouge pas.
            return Reason::Bounce;
        }
        self.last_edge = t;

        let limit = settings.limit.clamp(1, MAX_LIMIT);
        let cap = settings.smoothing.bucket_cap();
        if cap > 0.0 {
            let rate = REFILL_SHARE * f64::from(limit) / 1000.0;
            let elapsed = (t - self.tokens_at).max(0.0);
            // Plafond appliqué à chaque appui : un lissage plus fort prend effet tout de suite.
            self.tokens = (self.tokens + elapsed * rate).min(cap);
        }
        self.tokens_at = t;

        if self.window.has_at_least(limit as usize, t) {
            return Reason::Limit;
        }
        let near = (limit.saturating_sub(NEAR_LIMIT)) as usize;
        let smoothing = cap > 0.0 && self.window.has_at_least(near, t);
        if smoothing && t - self.last_pass < HALF_TICK_MS {
            return Reason::SameTick;
        }
        if smoothing && self.tokens < 1.0 {
            return Reason::Burst;
        }
        if cap > 0.0 {
            // Le seau suit le rythme même sous le seuil, sans dette : plancher à 0.
            self.tokens = (self.tokens - 1.0).max(0.0);
        }
        self.window.push(t);
        self.last_pass = t;
        Reason::Passed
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

    /// Un relâchement est toujours transmis ; il devient le front du bouton, pour qu'un appui qui
    /// le suit de trop près soit reconnu comme un rebond de relâchement.
    pub fn on_release(&mut self, button: Button, t: f64, _settings: &Settings) -> Reason {
        self.buttons.get_mut(button).last_edge = t;
        Reason::Released
    }

    /// Appuis transmis dans ]t − 1000, t] pour un bouton.
    pub fn transmitted(&self, button: Button, t: f64) -> usize {
        self.buttons.get(button).window.count(t)
    }

    /// Dernier front du bouton (appui non rebondi ou relâchement) : la référence du debounce.
    /// `-inf` s'il n'y en a pas encore.
    pub fn last_edge(&self, button: Button) -> f64 {
        self.buttons.get(button).last_edge
    }

    /// Dernier appui transmis du bouton : la référence du demi-tick. `-inf` s'il n'y en a pas.
    pub fn last_pass(&self, button: Button) -> f64 {
        self.buttons.get(button).last_pass
    }

    /// Remet tout à zéro : fenêtres vides, seaux pleins (sortie de veille de Windows).
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    #[cfg(test)]
    fn tokens(&self, button: Button) -> f64 {
        self.buttons.get(button).tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: Button = Button::Left;

    fn settings(limit: u32, smoothing: Smoothing) -> Settings {
        Settings {
            mode: Mode::Smart,
            limit,
            smoothing,
            debounce_ms: 0.0,
        }
    }

    fn debounce(ms: f64) -> Settings {
        Settings {
            mode: Mode::Smart,
            limit: 20,
            smoothing: Smoothing::Off,
            debounce_ms: ms,
        }
    }

    /// Exemple « Debounce 4 ms » de CPS_ALGORITHM.md : rebond d'appui et rebond de relâchement.
    #[test]
    fn debounce_4_ms_example() {
        let s = debounce(4.0);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &s), Reason::Passed);
        assert_eq!(l.on_press(L, 2.0, &s), Reason::Bounce);
        assert_eq!(l.on_release(L, 30.0, &s), Reason::Released);
        assert_eq!(l.on_press(L, 32.0, &s), Reason::Bounce);
        assert_eq!(l.on_press(L, 80.0, &s), Reason::Passed);
    }

    #[test]
    fn bounce_keeps_the_edge() {
        // Rebonds en chaîne à 3 ms : le front reste sur l'appui transmis, chacun est rejeté
        // tant qu'il est à moins de 10 ms de lui.
        let s = debounce(10.0);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &s), Reason::Passed);
        assert_eq!(l.on_press(L, 3.0, &s), Reason::Bounce);
        assert_eq!(l.on_press(L, 6.0, &s), Reason::Bounce);
        assert_eq!(l.on_press(L, 9.0, &s), Reason::Bounce);
        assert_eq!(l.on_press(L, 10.0, &s), Reason::Passed);
    }

    #[test]
    fn debounce_zero_is_off_and_bounds_are_clamped() {
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &debounce(0.0)), Reason::Passed);
        assert_eq!(l.on_press(L, 0.5, &debounce(0.0)), Reason::Passed);
        // 50 ms ramenés à 10 ms ; une valeur négative vaut 0.
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &debounce(50.0)), Reason::Passed);
        assert_eq!(l.on_press(L, 10.0, &debounce(50.0)), Reason::Passed);
        assert_eq!(l.on_press(L, 10.5, &debounce(-3.0)), Reason::Passed);
    }

    /// Cas limite : rebond à l'appui pendant un maintien (risque R10). Le relâchement
    /// intermédiaire passe, le second appui est rejeté : le jeu voit le bouton relâché.
    #[test]
    fn bounce_during_a_hold_cuts_the_hold() {
        let s = debounce(5.0);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &s), Reason::Passed);
        assert_eq!(l.on_release(L, 200.0, &s), Reason::Released);
        assert_eq!(l.on_press(L, 202.0, &s), Reason::Bounce);
    }

    #[test]
    fn debounce_comes_before_the_window() {
        // Limite atteinte et rebond en même temps : la raison affichée est le rebond.
        let s = Settings {
            mode: Mode::Smart,
            limit: 1,
            smoothing: Smoothing::Off,
            debounce_ms: 5.0,
        };
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &s), Reason::Passed);
        assert_eq!(l.on_press(L, 2.0, &s), Reason::Bounce);
        assert_eq!(l.on_press(L, 50.0, &s), Reason::Limit);
    }

    /// Exemple « Fenêtre seule, limite 5 » de CPS_ALGORITHM.md.
    #[test]
    fn window_only_limit_5() {
        let s = settings(5, Smoothing::Off);
        let mut l = Limiter::new();
        for i in 0..=11 {
            let t = f64::from(i) * 100.0;
            let expected = match i {
                0..=4 | 10 | 11 => Reason::Passed,
                _ => Reason::Limit,
            };
            assert_eq!(l.on_press(L, t, &s), expected, "t = {t}");
        }
    }

    /// Exemple « Lissage Standard, limite 18 » : décisions et état du seau.
    #[test]
    fn standard_limit_18_example() {
        let s = settings(18, Smoothing::Standard);
        let mut l = Limiter::new();
        for i in 0..15 {
            assert_eq!(
                l.on_press(L, f64::from(i) * 30.0, &s),
                Reason::Passed,
                "appui {i}"
            );
        }
        let rows = [
            (450.0, 15, 0.513, Reason::Burst),
            (480.0, 15, 1.026, Reason::Passed),
            (510.0, 16, 0.539, Reason::Burst),
            (540.0, 16, 1.052, Reason::Passed),
            (570.0, 17, 0.565, Reason::Burst),
            (600.0, 17, 1.078, Reason::Passed),
            (630.0, 18, 0.591, Reason::Limit),
        ];
        for (t, transmitted, bucket, reason) in rows {
            assert_eq!(l.transmitted(L, t), transmitted, "t = {t}");
            let decision = l.on_press(L, t, &s);
            // Le seau du tableau est celui d'avant décision : rajouter le jeton consommé.
            let before = l.tokens(L) + if decision == Reason::Passed { 1.0 } else { 0.0 };
            assert!(
                (before - bucket).abs() < 0.001,
                "t = {t} : seau {before:.3}"
            );
            assert_eq!(decision, reason, "t = {t}");
        }
    }

    /// Exemple « Demi-tick » : près de la limite seulement.
    #[test]
    fn half_tick_near_the_limit_only() {
        // Limite 3 : N − 3 = 0, le lissage agit dès le premier appui.
        let near = settings(3, Smoothing::Standard);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &near), Reason::Passed);
        assert_eq!(l.on_press(L, 18.0, &near), Reason::SameTick);
        assert_eq!(l.on_press(L, 51.0, &near), Reason::Passed);
        // Limite 18, loin de la limite : l'appui de 18 passe.
        let far = settings(18, Smoothing::Standard);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &far), Reason::Passed);
        assert_eq!(l.on_press(L, 18.0, &far), Reason::Passed);
    }

    #[test]
    fn smoothing_waits_for_n_minus_3() {
        // Limite 18, appuis toutes les 20 ms : les 15 premiers passent, le lissage prend le
        // relais au 16e.
        let s = settings(18, Smoothing::Standard);
        let mut l = Limiter::new();
        for i in 0..15 {
            assert_eq!(l.on_press(L, f64::from(i) * 20.0, &s), Reason::Passed);
        }
        assert_eq!(l.on_press(L, 300.0, &s), Reason::SameTick);
    }

    #[test]
    fn bucket_never_goes_below_zero() {
        let s = settings(18, Smoothing::Standard);
        let mut l = Limiter::new();
        for i in 0..10 {
            l.on_press(L, f64::from(i) * 5.0, &s);
            assert!(l.tokens(L) >= 0.0);
        }
    }

    #[test]
    fn strong_smoothing_has_a_smaller_bucket() {
        let mut l = Limiter::new();
        l.on_press(L, 0.0, &settings(18, Smoothing::Strong));
        assert!((l.tokens(L) - 0.5).abs() < 1e-9);
        // Passage de Fort à Standard : le seau remonte avec le temps, pas d'un coup.
        l.on_press(L, 1.0, &settings(18, Smoothing::Standard));
        assert!(l.tokens(L) < 1.0);
    }

    #[test]
    fn stronger_smoothing_caps_the_bucket_at_once() {
        let mut l = Limiter::new();
        l.on_press(L, 0.0, &settings(18, Smoothing::Standard));
        // Seau plein (2) moins un jeton, puis une longue pause : il remonte à 2.
        // En Fort, le plafond 1,5 s'applique dès l'appui suivant.
        l.on_press(L, 5000.0, &settings(18, Smoothing::Strong));
        assert!((l.tokens(L) - 0.5).abs() < 1e-9);
    }

    /// Cas limite : limite abaissée en pleine rafale.
    #[test]
    fn lowered_limit_blocks_until_the_window_drains() {
        let high = settings(18, Smoothing::Off);
        let low = settings(10, Smoothing::Off);
        let mut l = Limiter::new();
        for i in 0..15 {
            assert_eq!(l.on_press(L, f64::from(i) * 40.0, &high), Reason::Passed);
        }
        // 15 transmis entre 0 et 560 ; à la limite 10, rien ne passe tant qu'il en reste 10.
        assert_eq!(l.on_press(L, 600.0, &low), Reason::Limit);
        assert_eq!(l.on_press(L, 1199.0, &low), Reason::Limit);
        // À 1210, les appuis de 0 à 200 sont sortis : il en reste 9.
        assert_eq!(l.on_press(L, 1210.0, &low), Reason::Passed);
    }

    /// Cas limite : limite relevée, effet sur l'appui suivant.
    #[test]
    fn raised_limit_applies_to_the_next_press() {
        let mut l = Limiter::new();
        for i in 0..5 {
            l.on_press(L, f64::from(i) * 10.0, &settings(5, Smoothing::Off));
        }
        assert_eq!(
            l.on_press(L, 60.0, &settings(5, Smoothing::Off)),
            Reason::Limit
        );
        assert_eq!(
            l.on_press(L, 70.0, &settings(6, Smoothing::Off)),
            Reason::Passed
        );
    }

    #[test]
    fn limit_is_clamped() {
        let mut l = Limiter::new();
        // Limite 0 ramenée à 1, limite 99 ramenée à 20.
        assert_eq!(
            l.on_press(L, 0.0, &settings(0, Smoothing::Off)),
            Reason::Passed
        );
        assert_eq!(
            l.on_press(L, 10.0, &settings(0, Smoothing::Off)),
            Reason::Limit
        );
        let mut l = Limiter::new();
        let passed = (0..40)
            .filter(|&i| {
                l.on_press(L, f64::from(i), &settings(99, Smoothing::Off)) == Reason::Passed
            })
            .count();
        assert_eq!(passed, 20);
    }

    #[test]
    fn buttons_do_not_share_their_limit() {
        let s = settings(2, Smoothing::Off);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &s), Reason::Passed);
        assert_eq!(l.on_press(L, 100.0, &s), Reason::Passed);
        assert_eq!(l.on_press(L, 200.0, &s), Reason::Limit);
        assert_eq!(l.on_press(Button::Right, 200.0, &s), Reason::Passed);
    }

    #[test]
    fn releases_always_pass() {
        let s = settings(1, Smoothing::Standard);
        let mut l = Limiter::new();
        l.on_press(L, 0.0, &s);
        assert_eq!(l.on_press(L, 10.0, &s), Reason::Limit);
        assert_eq!(l.on_release(L, 12.0, &s), Reason::Released);
        assert!(!Reason::Released.is_blocked());
    }

    fn no_debounce() -> Settings {
        Settings {
            mode: Mode::NoDebounce,
            ..settings(5, Smoothing::Standard)
        }
    }

    #[test]
    fn no_debounce_passes_everything() {
        let s = Settings {
            debounce_ms: 10.0,
            ..no_debounce()
        };
        let mut l = Limiter::new();
        for i in 0..100 {
            let t = f64::from(i) * 2.0;
            assert_eq!(l.on_press(L, t, &s), Reason::Unfiltered);
            assert_eq!(l.on_release(L, t + 1.0, &s), Reason::Released);
        }
        assert!(!Reason::Unfiltered.is_blocked());
    }

    /// Cas limite : Smart → No Debounce → Smart en pleine rafale. La fenêtre a continué
    /// d'enregistrer : pas de rafale au-dessus de la limite au retour.
    #[test]
    fn back_to_smart_respects_the_last_second() {
        let smart = settings(5, Smoothing::Off);
        let mut l = Limiter::new();
        let mut t = 0.0;
        for _ in 0..3 {
            assert_eq!(l.on_press(L, t, &smart), Reason::Passed);
            t += 50.0;
        }
        for _ in 0..6 {
            assert_eq!(l.on_press(L, t, &no_debounce()), Reason::Unfiltered);
            t += 50.0;
        }
        // 9 appuis transmis entre 0 et 400 : au retour à 450, la limite 5 bloque.
        assert_eq!(l.transmitted(L, t), 9);
        assert_eq!(l.on_press(L, t, &smart), Reason::Limit);
        // Il faut attendre que la fenêtre redescende sous 5 : l'appui de 200 sort à 1200.
        assert_eq!(l.on_press(L, 1150.0, &smart), Reason::Limit);
        assert_eq!(l.on_press(L, 1250.0, &smart), Reason::Passed);
    }

    #[test]
    fn back_to_smart_keeps_the_half_tick() {
        // Limite 3 : le lissage agit dès le premier appui ; le dernier appui No Debounce compte
        // comme dernier transmis.
        let smart = settings(3, Smoothing::Standard);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(L, 0.0, &no_debounce()), Reason::Unfiltered);
        assert_eq!(l.on_press(L, 10.0, &smart), Reason::SameTick);
    }

    /// Cas limite : sortie de veille, fenêtre vide et seau plein.
    #[test]
    fn reset_empties_windows_and_fills_buckets() {
        let s = settings(1, Smoothing::Standard);
        let mut l = Limiter::new();
        l.on_press(L, 0.0, &s);
        assert_eq!(l.on_press(L, 100.0, &s), Reason::Limit);
        l.reset();
        assert_eq!(l.on_press(L, 101.0, &s), Reason::Passed);
        assert!((l.tokens(L) - 1.0).abs() < 1e-9);
    }
}
