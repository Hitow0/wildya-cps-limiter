//! Entrée Windows de Wildya CPS Limiter.
//!
//! Installe le hook `WH_MOUSE_LL` sur son propre thread, horodate chaque événement (QPC), lit le
//! périmètre (fenêtre au premier plan), appelle `cps-engine` et publie les décisions. Ne touche
//! jamais au clavier, n'injecte aucun événement, ne bloque jamais un relâchement.
//!
//! Hors Windows, la crate est vide : l'espace de travail se compile partout, seul `cps-engine`
//! porte la logique testable sous Linux.
//!
//! Conception : `docs/architecture/INPUT_ENGINE.md`.

#![cfg(windows)]

pub use cps_engine;

pub mod clock;
