//! Prototype technique WCL-021 : moteur d'entrée Windows minimal et outils de mesure.
//!
//! Code jetable. Il répond aux questions T1 à T10 de l'ADR-001 avant que le vrai moteur
//! (`crates/cps-engine`, `crates/mouse-input`) soit écrit. Il ne fabrique jamais de clic :
//! seul le binaire de banc `wcl-bench` appelle `SendInput`, vers sa propre fenêtre de test.

pub mod limiter;

#[cfg(windows)]
pub mod win;
