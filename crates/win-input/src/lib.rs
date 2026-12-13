//! Entrée Windows de Wildya CPS Limiter.
//!
//! - hook `WH_MOUSE_LL` sur un thread dédié, décision du moteur dans le callback ;
//! - horloge QPC ;
//! - périmètre : fenêtre au premier plan (`EVENT_SYSTEM_FOREGROUND`) ;
//! - chien de garde Raw Input, qui réinstalle un hook retiré par Windows ;
//! - remise à zéro à la sortie de veille.
//!
//! Le clavier n'est jamais hooké. Aucun clic n'est mis en file, rejoué ou synthétisé : un appui est
//! transmis ou supprimé, un relâchement toujours transmis. Voir `docs/architecture/INPUT_ENGINE.md`.
#![cfg(windows)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

pub use cps_engine;

pub mod clock;
mod hook;
mod latency;
mod power;
mod process;
mod ring;
mod scope;
mod settings;
mod watchdog;

pub use hook::HookError;
pub use latency::LatencySummary;
pub use process::Process;
pub use ring::{Detail, Kind, Record};
pub use scope::{Foreground, Game, ScopeError, ScopeRules, self_elevated};
pub use settings::{Scope, Settings};
pub use watchdog::WatchdogError;

/// Une seule entrée à la fois : le callback du hook est une fonction sans contexte.
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Erreur au démarrage de l'entrée.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("l'entrée souris est déjà démarrée")]
    AlreadyRunning,
    #[error(transparent)]
    Hook(#[from] HookError),
    #[error(transparent)]
    Scope(#[from] ScopeError),
    #[error(transparent)]
    Watchdog(#[from] WatchdogError),
}

/// Santé de l'entrée, pour l'état du moteur et le diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    /// La dernière installation du hook a échoué : la souris n'est plus filtrée.
    pub hook_failed: bool,
    /// Réinstallations du hook depuis le démarrage.
    pub reinstalls: u32,
    /// Silences du hook constatés par le chien de garde.
    pub watchdog_detections: u32,
    /// Appuis vus par Raw Input (second compteur, indépendant du hook).
    pub raw_presses: u64,
    /// Appels du callback de plus de 200 ms : décision possiblement ignorée par Windows.
    pub slow_callbacks: u32,
    /// Enregistrements perdus, file pleine. La décision, elle, a été appliquée.
    pub dropped_records: u32,
    /// Remises à zéro du moteur (sortie de veille ou demande de l'hôte).
    pub resets: u32,
    /// Le chien de garde Raw Input tourne.
    pub watchdog: bool,
    /// La remise à zéro en sortie de veille est abonnée.
    pub resume_reset: bool,
    pub latency: LatencySummary,
}

/// L'entrée souris démarrée. `stop` (ou la destruction) retire le hook et arrête les threads.
#[derive(Debug)]
pub struct Input {
    hook: Option<JoinHandle<()>>,
    scope: Option<JoinHandle<()>>,
    watchdog: Option<JoinHandle<()>>,
    resume: Option<power::Resume>,
}

impl Input {
    /// Publie les réglages, démarre le suivi du premier plan, installe le hook, puis le chien de
    /// garde et l'abonnement à la sortie de veille. Le moteur part de zéro.
    ///
    /// Le chien de garde et la sortie de veille sont facultatifs : s'ils échouent, le limiteur
    /// filtre quand même, et `health` le dit.
    pub fn start(settings: &Settings, rules: ScopeRules) -> Result<Self, StartError> {
        if RUNNING
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(StartError::AlreadyRunning);
        }
        let mut input = Self {
            hook: None,
            scope: None,
            watchdog: None,
            resume: None,
        };
        // SAFETY: aucun hook ne tourne (RUNNING vient d'être pris).
        unsafe { hook::reset_idle() };
        reset_counters();
        settings::publish(settings);
        scope::refresh_in_scope();
        input.scope = Some(scope::start(rules)?);
        input.hook = Some(hook::start()?);
        input.watchdog = watchdog::start().ok();
        input.resume = power::Resume::subscribe();
        Ok(input)
    }

    /// Nouveaux réglages, appliqués dès l'événement suivant. L'état du moteur est gardé.
    pub fn set_settings(&self, settings: &Settings) {
        settings::publish(settings);
        scope::refresh_in_scope();
    }

    /// Remet le moteur à zéro : fenêtres vides, seaux pleins.
    pub fn reset(&self) {
        hook::request_reset();
    }

    /// Ajoute à `out` les événements décidés depuis le dernier appel. `&mut self` garantit un seul
    /// lecteur, comme l'exige la file.
    pub fn drain(&mut self, out: &mut Vec<Record>) {
        hook::RING.drain(out);
    }

    /// Dernière fenêtre vue au premier plan.
    pub fn foreground(&self) -> Foreground {
        scope::foreground()
    }

    /// Nombre de changements de premier plan depuis le démarrage, pour savoir s'il faut relire.
    pub fn foreground_changes(&self) -> u32 {
        scope::CHANGES.load(Ordering::Relaxed)
    }

    pub fn health(&self) -> Health {
        Health {
            hook_failed: hook::FAILED.load(Ordering::Relaxed),
            reinstalls: hook::REINSTALLS.load(Ordering::Relaxed),
            watchdog_detections: watchdog::DETECTIONS.load(Ordering::Relaxed),
            raw_presses: watchdog::RAW_PRESSES.load(Ordering::Relaxed),
            slow_callbacks: hook::SLOW_CALLBACKS.load(Ordering::Relaxed),
            dropped_records: hook::RING.dropped(),
            resets: hook::RESETS.load(Ordering::Relaxed),
            watchdog: self.watchdog.is_some(),
            resume_reset: self.resume.is_some(),
            latency: hook::LATENCY.summary(),
        }
    }

    /// Arrête tout, dans cet ordre : chien de garde, sortie de veille, hook
    /// (`UnhookWindowsHookEx` puis fin du thread), premier plan. Aucun relâchement n'ayant jamais
    /// été bloqué, aucun bouton ne reste enfoncé.
    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        if let Some(handle) = self.watchdog.take() {
            watchdog::stop(handle);
        }
        self.resume = None;
        if let Some(handle) = self.hook.take() {
            hook::stop(handle);
        }
        if let Some(handle) = self.scope.take() {
            scope::stop(handle);
        }
        RUNNING.store(false, Ordering::SeqCst);
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn reset_counters() {
    let mut discard = Vec::new();
    hook::RING.drain(&mut discard);
    hook::LATENCY.reset();
    for counter in [
        &hook::SLOW_CALLBACKS,
        &hook::REINSTALLS,
        &hook::RESETS,
        &watchdog::DETECTIONS,
    ] {
        counter.store(0, Ordering::Relaxed);
    }
    watchdog::RAW_PRESSES.store(0, Ordering::Relaxed);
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
