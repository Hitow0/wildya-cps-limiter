//! Décision sur un appui ou un relâchement : port de `docs/architecture/CPS_ALGORITHM.md`.
//!
//! Aucun appel système, aucune allocation, aucun `unsafe` : l'instant est fourni par l'appelant,
//! en millisecondes. Ce code est celui du prototype ; il sera repris dans `crates/cps-engine`.

/// Largeur de la fenêtre glissante.
pub const WINDOW_MS: f64 = 1000.0;
/// Un appui à moins d'un demi-tick du dernier transmis tomberait sans doute dans le même tick.
pub const HALF_TICK_MS: f64 = 25.0;
/// Le lissage n'agit qu'à partir de `limite − NEAR_LIMIT` appuis transmis dans la fenêtre :
/// sous ce seuil, un joueur qui respecte la limite ne perd aucun clic (mesuré en jeu, WCL-021).
pub const NEAR_LIMIT: u32 = 3;
/// Limite maximale réglable.
pub const MAX_LIMIT: u32 = 20;
/// Taille de l'anneau des derniers appuis transmis : au moins `MAX_LIMIT`.
const RING: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Tout passe, rien n'est filtré : sert à mesurer.
    Observe,
    /// Tout appui est supprimé : sert à prouver que le blocage atteint le jeu (T1, T2).
    BlockAll,
    /// Aucun filtrage, la fenêtre continue d'enregistrer.
    NoDebounce,
    /// Smart CPS Limiter.
    Smart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Smooth {
    Off,
    Standard,
    Fort,
}

impl Smooth {
    /// Plafond du seau de jetons ; 0 quand le lissage est désactivé.
    pub fn bucket_cap(self) -> f64 {
        match self {
            Smooth::Off => 0.0,
            Smooth::Standard => 2.0,
            Smooth::Fort => 1.5,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub mode: Mode,
    pub limit: u32,
    pub smooth: Smooth,
    pub debounce_ms: f64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            mode: Mode::Smart,
            limit: 18,
            smooth: Smooth::Standard,
            debounce_ms: 0.0,
        }
    }
}

/// Résultat d'une décision sur un appui.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Reason {
    Pass = 0,
    Window = 1,
    SameTick = 2,
    Rate = 3,
    Bounce = 4,
    BlockAll = 5,
    /// Transmis sans filtrage (Observe, No Debounce).
    Passthrough = 6,
}

impl Reason {
    pub fn blocked(self) -> bool {
        matches!(
            self,
            Reason::Window | Reason::SameTick | Reason::Rate | Reason::Bounce | Reason::BlockAll
        )
    }

    pub fn from_u8(v: u8) -> Option<Reason> {
        Some(match v {
            0 => Reason::Pass,
            1 => Reason::Window,
            2 => Reason::SameTick,
            3 => Reason::Rate,
            4 => Reason::Bounce,
            5 => Reason::BlockAll,
            6 => Reason::Passthrough,
            _ => return None,
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            Reason::Pass => "transmis",
            Reason::Window => "limite atteinte",
            Reason::SameTick => "même tick",
            Reason::Rate => "rafale trop serrée",
            Reason::Bounce => "rebond",
            Reason::BlockAll => "tout bloquer",
            Reason::Passthrough => "transmis sans filtre",
        }
    }
}

/// État d'un bouton.
#[derive(Clone, Copy, Debug)]
pub struct Limiter {
    ring: [f64; RING],
    head: usize,
    len: usize,
    last_edge: f64,
    last_pass: f64,
    tokens: f64,
    tokens_at: Option<f64>,
}

impl Default for Limiter {
    fn default() -> Self {
        Self::new()
    }
}

impl Limiter {
    pub const fn new() -> Self {
        Limiter {
            ring: [0.0; RING],
            head: 0,
            len: 0,
            last_edge: f64::NEG_INFINITY,
            last_pass: f64::NEG_INFINITY,
            tokens: 0.0,
            tokens_at: None,
        }
    }

    fn push(&mut self, t: f64) {
        self.ring[self.head % RING] = t;
        self.head = (self.head + 1) % RING;
        if self.len < RING {
            self.len += 1;
        }
        self.last_pass = t;
    }

    /// Au moins `n` appuis transmis dans ]t − 1000, t] ? Lit une seule case : le n-ième plus récent.
    fn window_has(&self, t: f64, n: usize) -> bool {
        if n == 0 {
            return true;
        }
        if n > self.len {
            return false;
        }
        self.ring[(self.head + RING - n) % RING] > t - WINDOW_MS
    }

    /// Nombre d'appuis transmis dans ]t − 1000, t] (statistiques et tests, pas le hook).
    pub fn transmitted_in_window(&self, t: f64) -> u32 {
        let mut n = 0;
        for i in 1..=self.len {
            if self.ring[(self.head + RING - i) % RING] > t - WINDOW_MS {
                n += 1;
            }
        }
        n
    }

    pub fn on_press(&mut self, cfg: &Config, t: f64) -> Reason {
        match cfg.mode {
            Mode::BlockAll => return Reason::BlockAll,
            Mode::Observe | Mode::NoDebounce => {
                self.push(t);
                return Reason::Passthrough;
            }
            Mode::Smart => {}
        }
        if cfg.debounce_ms > 0.0 && t - self.last_edge < cfg.debounce_ms {
            return Reason::Bounce;
        }
        self.last_edge = t;
        let limit = cfg.limit.clamp(1, MAX_LIMIT);
        let cap = cfg.smooth.bucket_cap();
        if cap > 0.0 {
            let rate = 0.95 * f64::from(limit) / 1000.0;
            self.tokens = match self.tokens_at {
                None => cap,
                Some(at) => (self.tokens + (t - at).max(0.0) * rate).min(cap),
            };
        }
        self.tokens_at = Some(t);
        if self.window_has(t, limit as usize) {
            return Reason::Window;
        }
        let smoothing = cap > 0.0 && self.window_has(t, limit.saturating_sub(NEAR_LIMIT) as usize);
        if smoothing && t - self.last_pass < HALF_TICK_MS {
            return Reason::SameTick;
        }
        if smoothing && self.tokens < 1.0 {
            return Reason::Rate;
        }
        if cap > 0.0 {
            // Le seau suit le rythme même sous le seuil, sans dette : plancher à 0.
            self.tokens = (self.tokens - 1.0).max(0.0);
        }
        self.push(t);
        Reason::Pass
    }

    /// Un relâchement passe toujours ; il devient le front du debounce.
    pub fn on_release(&mut self, t: f64) {
        self.last_edge = t;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn smart(limit: u32, smooth: Smooth, debounce_ms: f64) -> Config {
        Config {
            mode: Mode::Smart,
            limit,
            smooth,
            debounce_ms,
        }
    }

    #[test]
    fn window_only_limit_5() {
        let cfg = smart(5, Smooth::Off, 0.0);
        let mut l = Limiter::new();
        let got: Vec<bool> = (0..12)
            .map(|i| l.on_press(&cfg, f64::from(i) * 100.0) == Reason::Pass)
            .collect();
        let want = [
            true, true, true, true, true, false, false, false, false, false, true, true,
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn token_bucket_limit_18() {
        // Exemple de CPS_ALGORITHM.md : appuis toutes les 30 ms, lissage Standard.
        // Les 15 premiers passent (lissage inactif), puis le seau espace les suivants.
        let cfg = smart(18, Smooth::Standard, 0.0);
        let mut l = Limiter::new();
        let got: Vec<Reason> = (0..22)
            .map(|i| l.on_press(&cfg, f64::from(i) * 30.0))
            .collect();
        use Reason::*;
        let mut want = vec![Pass; 15];
        want.extend([Rate, Pass, Rate, Pass, Rate, Pass, Window]);
        assert_eq!(got, want);
    }

    #[test]
    fn half_tick() {
        // Limite 3 : seuil à 0, le lissage agit dès le premier appui.
        let cfg = smart(3, Smooth::Standard, 0.0);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(&cfg, 0.0), Reason::Pass);
        assert_eq!(l.on_press(&cfg, 18.0), Reason::SameTick);
        assert_eq!(l.on_press(&cfg, 51.0), Reason::Pass);
    }

    #[test]
    fn smoothing_only_near_limit() {
        // Appuis toutes les 10 ms, limite 18 : rien n'est lissé avant 15 appuis transmis.
        let cfg = smart(18, Smooth::Standard, 0.0);
        let mut l = Limiter::new();
        for i in 0..15 {
            assert_eq!(
                l.on_press(&cfg, f64::from(i) * 10.0),
                Reason::Pass,
                "appui {i}"
            );
        }
        assert_eq!(l.on_press(&cfg, 150.0), Reason::SameTick);
    }

    #[test]
    fn debounce_press_and_release() {
        let cfg = smart(18, Smooth::Off, 4.0);
        let mut l = Limiter::new();
        assert_eq!(l.on_press(&cfg, 0.0), Reason::Pass);
        assert_eq!(l.on_press(&cfg, 2.0), Reason::Bounce);
        l.on_release(30.0);
        assert_eq!(l.on_press(&cfg, 32.0), Reason::Bounce);
        assert_eq!(l.on_press(&cfg, 80.0), Reason::Pass);
    }

    #[test]
    fn block_all_and_no_debounce() {
        let mut l = Limiter::new();
        let block = Config {
            mode: Mode::BlockAll,
            ..Config::default()
        };
        assert!((0..50).all(|i| l.on_press(&block, f64::from(i)).blocked()));
        let nd = Config {
            mode: Mode::NoDebounce,
            ..Config::default()
        };
        assert!((0..50).all(|i| l.on_press(&nd, 1000.0 + f64::from(i)) == Reason::Passthrough));
        // Retour en Smart : la dernière seconde compte déjà 50 appuis transmis.
        assert_eq!(
            l.on_press(&smart(18, Smooth::Off, 0.0), 1060.0),
            Reason::Window
        );
    }

    /// Générateur pseudo-aléatoire déterministe (pas de dépendance).
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }
        fn range(&mut self, lo: u64, hi: u64) -> u64 {
            lo + self.next() % (hi - lo + 1)
        }
    }

    #[test]
    fn properties_on_random_streams() {
        for seed in 1..=300u64 {
            let mut rng = Lcg(seed);
            let mut cfg = smart(18, Smooth::Standard, 0.0);
            let mut l = Limiter::new();
            let mut t = 0.0f64;
            let mut passes: Vec<f64> = Vec::new();
            let mut last_release = f64::NEG_INFINITY;
            let mut decisions = 0usize;
            let mut events = 0usize;
            for _ in 0..3000 {
                if rng.range(0, 400) == 0 {
                    cfg.limit = rng.range(1, 20) as u32;
                    cfg.smooth =
                        [Smooth::Off, Smooth::Standard, Smooth::Fort][rng.range(0, 2) as usize];
                    cfg.debounce_ms = rng.range(0, 10) as f64;
                }
                t += match rng.range(0, 9) {
                    0 => rng.range(1, 4) as f64,
                    1..=5 => rng.range(15, 60) as f64,
                    6..=8 => rng.range(60, 200) as f64,
                    _ => rng.range(500, 3000) as f64,
                } + rng.range(0, 999) as f64 / 1000.0;
                events += 1;
                if rng.range(0, 1) == 0 {
                    let r = l.on_press(&cfg, t);
                    decisions += 1;
                    if r == Reason::Pass {
                        // Propriété 1 : jamais plus de N transmis sur ]t − 1000, t].
                        let before = passes.iter().filter(|&&p| p > t - WINDOW_MS).count();
                        assert!(before < cfg.limit as usize, "seed {seed} t {t}");
                        // Propriété 6 : demi-tick respecté quand le lissage agit (près de la limite).
                        let near = before >= cfg.limit.saturating_sub(NEAR_LIMIT) as usize;
                        if cfg.smooth != Smooth::Off
                            && near
                            && let Some(&p) = passes.last()
                        {
                            assert!(t - p >= HALF_TICK_MS, "seed {seed} t {t}");
                        }
                        // Propriété 7 : debounce respecté face au dernier relâchement et au dernier transmis.
                        if cfg.debounce_ms > 0.0 {
                            assert!(t - last_release >= cfg.debounce_ms);
                            if let Some(&p) = passes.last() {
                                assert!(t - p >= cfg.debounce_ms);
                            }
                        }
                        passes.push(t);
                    }
                } else {
                    l.on_release(t);
                    last_release = t;
                }
            }
            // Propriété 3 : une décision par appui reçu, aucun appui ajouté.
            assert!(decisions <= events);
            assert!(passes.len() <= decisions);
            // La fenêtre interne et le décompte externe s'accordent.
            let ext = passes.iter().filter(|&&p| p > t - WINDOW_MS).count() as u32;
            assert_eq!(l.transmitted_in_window(t), ext.min(32));
        }
    }
}
