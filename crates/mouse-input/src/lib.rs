//! Entrée souris de Wildya CPS Limiter : voit chaque appui avant le jeu et le transmet ou le
//! supprime selon le moteur (`cps-engine`).
//!
//! | Système | Écoute | Premier plan |
//! | --- | --- | --- |
//! | Windows | hook `WH_MOUSE_LL` | classe de fenêtre |
//! | Linux | evdev, souris rejouée par uinput | X11 ou XWayland |
//! | macOS | event tap de session | `NSWorkspace` |
//!
//! Partagé : la décision (`filter`), les réglages (`settings`), la file vers l'hôte (`ring`) et le
//! périmètre (`foreground`). Le clavier n'est jamais écouté. Un appui est transmis ou supprimé,
//! jamais mis en file ni fabriqué ; un relâchement est toujours transmis. Voir
//! `docs/architecture/INPUT_ENGINE.md`.

use std::sync::atomic::{AtomicBool, Ordering};

pub use cps_engine;

mod filter;
mod foreground;
mod latency;
mod ring;
mod settings;
#[cfg(unix)]
mod unix;

#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod sys;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod sys;
#[cfg(windows)]
#[path = "windows/mod.rs"]
mod sys;

pub use foreground::{Foreground, Game};
pub use latency::LatencySummary;
pub use ring::{Kind, Record};
pub use settings::{Scope, Settings};
pub use sys::{Input, Process, clock, request_permission, self_elevated};

/// Une seule entrée à la fois : la décision vit dans des statiques.
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Prend l'entrée, ou échoue si elle tourne déjà.
fn acquire() -> Result<(), StartError> {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Err(StartError::AlreadyRunning);
    }
    Ok(())
}

fn release() {
    RUNNING.store(false, Ordering::SeqCst);
}

/// Erreur au démarrage de l'entrée.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StartError {
    #[error("l'entrée souris est déjà démarrée")]
    AlreadyRunning,
    /// Linux : pas d'accès à la souris ou à uinput. macOS : Accessibilité non accordée.
    #[error("le système n'a pas encore autorisé le limiteur à filtrer la souris")]
    Permission,
    #[error("{0}")]
    System(String),
}

/// Santé de l'entrée, pour l'état du moteur et le diagnostic.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Health {
    /// La souris n'est plus filtrée : écoute perdue et relance impossible.
    pub failed: bool,
    /// Écoutes de la souris rétablies depuis le démarrage.
    pub reinstalls: u32,
    /// Remises à zéro du moteur (sortie de veille ou demande de l'hôte).
    pub resets: u32,
    /// Enregistrements perdus, file pleine. La décision, elle, a été appliquée.
    pub dropped_records: u32,
    /// Décisions prises en plus de 200 ms : Windows a pu ne pas les attendre.
    pub slow_callbacks: u32,
    pub latency: LatencySummary,
    /// Windows : le chien de garde Raw Input tourne.
    pub watchdog: bool,
    /// Windows : la remise à zéro en sortie de veille est abonnée.
    pub resume_reset: bool,
}

/// Compte les allocations du thread courant, pour vérifier que le callback n'alloue jamais.
#[cfg(test)]
pub(crate) mod alloc_count {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    thread_local! {
        static COUNT: Cell<u64> = const { Cell::new(0) };
    }

    #[derive(Debug)]
    pub(crate) struct Counting;

    // SAFETY: délègue tout à l'allocateur système ; seul un compteur local au thread est ajouté.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let _ = COUNT.try_with(|c| c.set(c.get() + 1));
            // SAFETY: mêmes préconditions que l'appelant.
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: mêmes préconditions que l'appelant.
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    /// Allocations faites par le thread courant depuis son démarrage.
    pub(crate) fn count() -> u64 {
        COUNT.try_with(Cell::get).unwrap_or(0)
    }
}

#[cfg(test)]
#[global_allocator]
static ALLOCATOR: alloc_count::Counting = alloc_count::Counting;

/// Sérialise les tests qui touchent aux statiques du crate.
#[cfg(test)]
pub(crate) fn test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
