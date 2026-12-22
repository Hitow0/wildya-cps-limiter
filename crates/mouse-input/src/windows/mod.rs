//! Entrée Windows : hook `WH_MOUSE_LL` sur un thread dédié, suivi du premier plan, chien de garde
//! Raw Input qui réinstalle un hook retiré par Windows, remise à zéro à la sortie de veille.

use std::thread::JoinHandle;

pub mod clock;
mod hook;
mod power;
mod process;
mod scope;
mod watchdog;

pub use process::Process;
pub use scope::self_elevated;

use crate::filter::{self, RING};
use crate::foreground::{self, Foreground};
use crate::settings;
use crate::{Health, Record, Settings, StartError};

/// Windows ne demande aucune autorisation pour un hook souris.
pub fn request_permission() -> Result<(), String> {
    Ok(())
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
    pub fn start(settings: &Settings) -> Result<Self, StartError> {
        crate::acquire()?;
        let mut input = Self {
            hook: None,
            scope: None,
            watchdog: None,
            resume: None,
        };
        // SAFETY: aucun hook ne tourne (`acquire`).
        unsafe { filter::prepare() };
        input.set_settings(settings);
        input.scope = Some(scope::start().map_err(|e| StartError::System(e.to_string()))?);
        input.hook = Some(hook::start().map_err(|e| StartError::System(e.to_string()))?);
        input.watchdog = watchdog::start().ok();
        input.resume = power::Resume::subscribe();
        Ok(input)
    }

    /// Nouveaux réglages, appliqués dès l'événement suivant. L'état du moteur est gardé.
    pub fn set_settings(&self, settings: &Settings) {
        settings::publish(settings);
        foreground::refresh();
    }

    /// Remet le moteur à zéro.
    pub fn reset(&self) {
        hook::request_reset();
    }

    /// Ajoute à `out` les événements décidés depuis le dernier appel. `&mut self` garantit un seul
    /// lecteur, comme l'exige la file.
    pub fn drain(&mut self, out: &mut Vec<Record>) {
        RING.drain(out);
    }

    /// Dernière fenêtre vue au premier plan.
    pub fn foreground(&self) -> Foreground {
        foreground::current()
    }

    /// Nombre de changements de premier plan, pour savoir s'il faut relire.
    pub fn foreground_changes(&self) -> u32 {
        foreground::changes()
    }

    pub fn health(&self) -> Health {
        Health {
            watchdog: self.watchdog.is_some(),
            resume_reset: self.resume.is_some(),
            ..filter::health()
        }
    }

    /// Arrête tout, dans cet ordre : chien de garde, sortie de veille, hook
    /// (`UnhookWindowsHookEx` puis fin du thread), premier plan. Aucun relâchement n'ayant jamais
    /// été bloqué, aucun bouton ne reste enfoncé.
    pub fn stop(self) {
        drop(self);
    }
}

impl Drop for Input {
    fn drop(&mut self) {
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
        crate::release();
    }
}
