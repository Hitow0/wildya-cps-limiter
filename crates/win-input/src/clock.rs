//! Horloge monotone haute résolution (`QueryPerformanceCounter`).
//!
//! Toutes les décisions utilisent cette horloge ; l'horodatage de `MSLLHOOKSTRUCT.time` (10 à
//! 16 ms de résolution) ne sert qu'aux journaux.

use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

/// Fréquence du compteur, en ticks par seconde. Constante depuis le démarrage de Windows.
pub fn frequency() -> i64 {
    let mut f = 0i64;
    // SAFETY: `f` est une variable locale valide pour l'écriture ; l'appel ne peut pas échouer
    // depuis Windows XP.
    unsafe { QueryPerformanceFrequency(&mut f) };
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

/// Convertit un écart de ticks en millisecondes.
pub fn ticks_to_ms(ticks: i64, frequency: i64) -> f64 {
    ticks as f64 * 1000.0 / frequency as f64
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
        assert!(ticks_to_ms(f, f) - 1000.0 < 1e-9);
    }
}
