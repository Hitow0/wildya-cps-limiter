//! Horloge QPC : monotone, résolution inférieure à la microseconde.

use std::sync::atomic::{AtomicI64, Ordering};
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

static FREQ: AtomicI64 = AtomicI64::new(1);
static BASE: AtomicI64 = AtomicI64::new(0);

/// À appeler une fois au démarrage, avant le hook.
pub fn init() {
    let mut f = 0i64;
    let mut b = 0i64;
    // SAFETY: pointeurs vers des variables locales valides.
    unsafe {
        QueryPerformanceFrequency(&mut f);
        QueryPerformanceCounter(&mut b);
    }
    FREQ.store(f.max(1), Ordering::Relaxed);
    BASE.store(b, Ordering::Relaxed);
}

#[inline]
pub fn now_ticks() -> i64 {
    let mut c = 0i64;
    // SAFETY: pointeur vers une variable locale valide ; QPC ne peut pas échouer depuis Windows XP.
    unsafe {
        QueryPerformanceCounter(&mut c);
    }
    c
}

#[inline]
pub fn freq() -> i64 {
    FREQ.load(Ordering::Relaxed)
}

/// Instant en millisecondes depuis `init`.
#[inline]
pub fn ticks_to_ms(t: i64) -> f64 {
    (t - BASE.load(Ordering::Relaxed)) as f64 * 1000.0 / freq() as f64
}

/// Durée en nanosecondes.
#[inline]
pub fn dur_ns(d: i64) -> u64 {
    if d <= 0 {
        return 0;
    }
    ((d as i128 * 1_000_000_000) / freq() as i128) as u64
}

pub fn ms_to_ticks(ms: f64) -> i64 {
    (ms * freq() as f64 / 1000.0) as i64
}

pub fn now_ms() -> f64 {
    ticks_to_ms(now_ticks())
}
