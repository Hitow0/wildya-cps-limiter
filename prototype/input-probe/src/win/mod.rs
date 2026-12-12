//! Partie Windows du prototype.

pub mod clock;
pub mod collector;
pub mod hook;
pub mod process;
pub mod record;
pub mod scope;
pub mod watchdog;

use std::sync::Mutex;

/// Journal des événements hors hook (premier plan, réinstallations, chien de garde).
/// Jamais utilisé dans le callback du hook.
static EVENTS: Mutex<Vec<(f64, String)>> = Mutex::new(Vec::new());

pub fn log_event(text: String) {
    let t = clock::now_ms();
    if let Ok(mut v) = EVENTS.lock() {
        v.push((t, text));
    }
}

pub fn take_events() -> Vec<(f64, String)> {
    match EVENTS.lock() {
        Ok(mut v) => std::mem::take(&mut *v),
        Err(_) => Vec::new(),
    }
}

/// Chaîne UTF-16 terminée par un zéro.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Formate un nombre à la française : virgule décimale.
pub fn fr(v: f64, decimals: usize) -> String {
    format!("{v:.decimals$}").replace('.', ",")
}
