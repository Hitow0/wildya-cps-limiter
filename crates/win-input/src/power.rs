//! Sortie de veille : le moteur est remis à zéro, pour qu'aucune fenêtre ni aucun front d'avant la
//! veille ne pèse sur les premiers clics.

use std::ffi::c_void;
use std::ptr::null_mut;

use windows_sys::Win32::System::Power::{
    DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, HPOWERNOTIFY, PowerRegisterSuspendResumeNotification,
    PowerUnregisterSuspendResumeNotification,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND,
};

use crate::hook;

unsafe extern "system" fn on_power(
    _context: *const c_void,
    kind: u32,
    _setting: *const c_void,
) -> u32 {
    if kind == PBT_APMRESUMEAUTOMATIC || kind == PBT_APMRESUMESUSPEND {
        hook::request_reset();
    }
    0
}

struct Params(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS);

// SAFETY: jamais modifié ; un pointeur de fonction et un contexte nul, lisibles de tout thread.
unsafe impl Sync for Params {}

/// Statique : Windows garde peut-être l'adresse après l'abonnement.
static PARAMS: Params = Params(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
    Callback: Some(on_power),
    Context: null_mut(),
});

/// Abonnement aux notifications de veille ; désabonné à la destruction.
#[derive(Debug)]
pub(crate) struct Resume(HPOWERNOTIFY);

impl Resume {
    /// Abonne la remise à zéro à la sortie de veille. `None` si Windows refuse : le limiteur
    /// marche quand même, sans cette remise à zéro.
    pub(crate) fn subscribe() -> Option<Self> {
        let mut handle: *mut c_void = null_mut();
        // SAFETY: avec DEVICE_NOTIFY_CALLBACK, le destinataire pointe vers une structure
        // DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS statique, que Windows ne fait que lire ; le callback
        // est 'static.
        let status = unsafe {
            PowerRegisterSuspendResumeNotification(
                DEVICE_NOTIFY_CALLBACK,
                (&raw const PARAMS.0).cast_mut().cast::<c_void>(),
                &mut handle,
            )
        };
        (status == 0 && !handle.is_null()).then_some(Self(handle as HPOWERNOTIFY))
    }
}

impl Drop for Resume {
    fn drop(&mut self) {
        // SAFETY: handle reçu de PowerRegisterSuspendResumeNotification, désabonné une seule fois.
        unsafe { PowerUnregisterSuspendResumeNotification(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::UI::WindowsAndMessaging::PBT_APMSUSPEND;

    use super::*;

    /// Remises à zéro faites par le thread du hook après une notification de veille.
    fn resets_after(kind: u32) -> u32 {
        let before = hook::RESETS.load(Ordering::Relaxed);
        // SAFETY: appelé comme Windows le fait ; le contexte et le réglage sont ignorés.
        unsafe { on_power(std::ptr::null(), kind, std::ptr::null()) };
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline && hook::RESETS.load(Ordering::Relaxed) == before {
            std::thread::sleep(Duration::from_millis(5));
        }
        hook::RESETS.load(Ordering::Relaxed) - before
    }

    /// WCL-032 : la sortie de veille remet le moteur à zéro, l'entrée en veille ne touche à rien.
    #[test]
    fn resume_resets_the_engine_and_suspend_does_not() {
        let _guard = crate::test_lock();
        let thread = hook::start().expect("hook");
        assert_eq!(resets_after(PBT_APMRESUMESUSPEND), 1);
        assert_eq!(resets_after(PBT_APMRESUMEAUTOMATIC), 1);
        assert_eq!(resets_after(PBT_APMSUSPEND), 0);
        hook::stop(thread);
    }
}
