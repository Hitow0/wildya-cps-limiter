//! Horloge monotone haute résolution (`QueryPerformanceCounter`).
//!
//! Toutes les décisions utilisent cette horloge ; l'horodatage de `MSLLHOOKSTRUCT.time` (10 à
//! 16 ms de résolution) n'est pas utilisé.

use std::sync::atomic::{AtomicI64, Ordering};

use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

/// Fréquence mise en cache au démarrage de l'entrée ; constante depuis le démarrage de Windows.
static FREQUENCY: AtomicI64 = AtomicI64::new(0);

/// Fréquence du compteur, en ticks par seconde.
pub fn frequency() -> i64 {
    let cached = FREQUENCY.load(Ordering::Relaxed);
    if cached > 0 {
        return cached;
    }
    let mut f = 0i64;
    // SAFETY: `f` est une variable locale valide pour l'écriture ; l'appel ne peut pas échouer
    // depuis Windows XP.
    unsafe { QueryPerformanceFrequency(&mut f) };
    let f = f.max(1);
    FREQUENCY.store(f, Ordering::Relaxed);
    f
}

/// Valeur courante du compteur, en ticks.
pub fn now_ticks() -> i64 {
    let mut t = 0i64;
    // SAFETY: `t` est une variable locale valide pour l'écriture ; l'appel ne peut pas échouer
    // depuis Windows XP.
    unsafe { QueryPerformanceCounter(&mut t) };
    t
}

/// Instant en millisecondes, à partir d'une valeur du compteur.
pub fn to_ms(ticks: i64) -> f64 {
    ticks as f64 * 1000.0 / frequency() as f64
}

/// Durée en nanosecondes entre deux valeurs du compteur.
pub fn elapsed_ns(from: i64, to: i64) -> u64 {
    let ticks = u64::try_from(to.saturating_sub(from)).unwrap_or(0);
    let f = u64::try_from(frequency()).unwrap_or(1);
    u64::try_from(u128::from(ticks) * 1_000_000_000 / u128::from(f)).unwrap_or(u64::MAX)
}

/// Nombre de ticks pour une durée en millisecondes.
pub fn ms_to_ticks(ms: f64) -> i64 {
    (ms * frequency() as f64 / 1000.0) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_is_monotonic_and_fine() {
        let f = frequency();
        assert!(
            f >= 1_000_000,
            "résolution sous la microseconde attendue, fréquence {f}"
        );
        let a = now_ticks();
        let b = now_ticks();
        assert!(b >= a);
        assert!((to_ms(f) - to_ms(0) - 1000.0).abs() < 1e-6);
        assert_eq!(elapsed_ns(0, f), 1_000_000_000);
        assert_eq!(elapsed_ns(10, 5), 0);
        assert_eq!(ms_to_ticks(1000.0), f);
    }
}
