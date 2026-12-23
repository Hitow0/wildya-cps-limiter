//! Hook `WH_MOUSE_LL` sur un thread dédié.
//!
//! Le callback ne fait que classer le message et appeler `filter::decide` : aucune allocation, aucun
//! verrou, aucune E/S. Le clavier n'est jamais hooké.

use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicI64, AtomicPtr, AtomicU32, Ordering};
use std::thread::JoinHandle;

use cps_engine::Button;
use windows_sys::Win32::Foundation::{GetLastError, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_APP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_USER,
};

use super::clock;
use crate::filter::{self, FAILED, REINSTALLS};

const LLMHF_INJECTED: u32 = 0x1;
const LLMHF_LOWER_IL_INJECTED: u32 = 0x2;
const WM_APP_REINSTALL: u32 = WM_APP + 1;
const WM_APP_RESET: u32 = WM_APP + 2;

/// Instant QPC du dernier appui vu par le hook, filtré ou non (lu par le chien de garde).
pub(crate) static LAST_PRESS: AtomicI64 = AtomicI64::new(0);

static HOOK: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static THREAD_ID: AtomicU32 = AtomicU32::new(0);

/// Bouton et sens d'un message souris ; `None` pour les mouvements, la molette et les boutons
/// latéraux, transmis sans traitement.
#[inline]
pub(crate) fn classify(message: u32) -> Option<(Button, bool)> {
    match message {
        WM_LBUTTONDOWN => Some((Button::Left, true)),
        WM_LBUTTONUP => Some((Button::Left, false)),
        WM_RBUTTONDOWN => Some((Button::Right, true)),
        WM_RBUTTONUP => Some((Button::Right, false)),
        _ => None,
    }
}

unsafe extern "system" fn ll_mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let entry = clock::now_ticks();
    if code >= 0 && lparam != 0 {
        // SAFETY: pour WH_MOUSE_LL avec code >= 0, lParam pointe vers un MSLLHOOKSTRUCT valide
        // pendant l'appel.
        let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
        // Les messages souris tiennent sur 32 bits ; un message plus grand n'est pas un clic.
        let message = u32::try_from(wparam).unwrap_or(0);
        if let Some((button, press)) = classify(message) {
            if press {
                LAST_PRESS.store(entry, Ordering::Relaxed);
            }
            let injected = info.flags & (LLMHF_INJECTED | LLMHF_LOWER_IL_INJECTED) != 0;
            // SAFETY: Windows appelle ce callback sur le thread du hook.
            if unsafe { filter::decide(button, press, injected, entry) } {
                return 1;
            }
        }
    }
    // SAFETY: arguments reçus de Windows, transmis tels quels ; le premier paramètre est ignoré.
    unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
}

fn install() -> bool {
    // SAFETY: le callback est une fonction 'static ; GetModuleHandleW(null) renvoie le module
    // courant, valide pendant toute la vie du processus.
    let hook = unsafe {
        SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(ll_mouse),
            GetModuleHandleW(std::ptr::null()),
            0,
        )
    };
    if hook.is_null() {
        return false;
    }
    HOOK.store(hook, Ordering::SeqCst);
    true
}

fn uninstall() {
    let hook = HOOK.swap(null_mut(), Ordering::SeqCst);
    if !hook.is_null() {
        // SAFETY: `hook` vient de SetWindowsHookExW ; l'appel échoue proprement si Windows l'a
        // déjà retiré.
        unsafe { UnhookWindowsHookEx(hook) };
    }
}

fn reinstall() {
    uninstall();
    let ok = install();
    FAILED.store(!ok, Ordering::SeqCst);
    REINSTALLS.fetch_add(1, Ordering::Relaxed);
}

/// Erreur au démarrage du hook.
#[derive(Debug, thiserror::Error)]
pub enum HookError {
    #[error("SetWindowsHookExW a échoué (erreur Windows {0})")]
    Install(u32),
    #[error("thread du hook impossible à démarrer : {0}")]
    Thread(#[from] std::io::Error),
    #[error("le thread du hook s'est arrêté avant d'installer le hook")]
    Lost,
}

/// Démarre le thread du hook et attend que le hook soit installé.
pub(crate) fn start() -> Result<JoinHandle<()>, HookError> {
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), HookError>>();
    let handle = std::thread::Builder::new()
        .name("wcl-hook".into())
        .spawn(move || {
            // SAFETY: MSG est une structure C sans invariant ; zéro est une valeur valide.
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: crée la file de messages de ce thread avant de publier son identifiant, pour
            // que PostThreadMessageW ne se perde pas ; priorité haute pour tenir le budget.
            unsafe {
                PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
                THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
                SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            }
            if !install() {
                // SAFETY: lit l'erreur du dernier appel de ce thread.
                let code = unsafe { GetLastError() };
                FAILED.store(true, Ordering::SeqCst);
                THREAD_ID.store(0, Ordering::SeqCst);
                let _ = tx.send(Err(HookError::Install(code)));
                return;
            }
            FAILED.store(false, Ordering::SeqCst);
            let _ = tx.send(Ok(()));
            // SAFETY: `msg` est une variable locale valide ; 0 = WM_QUIT, -1 = erreur.
            while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
                match msg.message {
                    WM_APP_REINSTALL => reinstall(),
                    WM_APP_RESET => {
                        // SAFETY: exécuté sur le thread du hook, hors callback.
                        unsafe { filter::reset() };
                    }
                    _ => {}
                }
            }
            uninstall();
            THREAD_ID.store(0, Ordering::SeqCst);
        })?;
    match rx.recv() {
        Ok(Ok(())) => Ok(handle),
        Ok(Err(e)) => {
            let _ = handle.join();
            Err(e)
        }
        Err(_) => {
            let _ = handle.join();
            Err(HookError::Lost)
        }
    }
}

fn post(message: u32) -> bool {
    let thread = THREAD_ID.load(Ordering::SeqCst);
    // SAFETY: `thread` est le thread du hook, qui a créé sa file de messages avant de publier son
    // identifiant ; l'appel échoue proprement si le thread est terminé.
    thread != 0 && unsafe { PostThreadMessageW(thread, message, 0, 0) } != 0
}

/// Demande la réinstallation du hook (chien de garde).
pub(crate) fn request_reinstall() -> bool {
    post(WM_APP_REINSTALL)
}

/// Remet le moteur à zéro sur le thread du hook : fenêtres vides, seaux pleins.
pub(crate) fn request_reset() -> bool {
    post(WM_APP_RESET)
}

/// Retire le hook (`UnhookWindowsHookEx`) puis termine le thread.
pub(crate) fn stop(handle: JoinHandle<()>) {
    post(WM_QUIT);
    let _ = handle.join();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_wheel_and_side_buttons_are_not_examined() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            WM_MBUTTONDOWN, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_XBUTTONDOWN,
            WM_XBUTTONUP,
        };
        for message in [
            WM_MOUSEMOVE,
            WM_MOUSEWHEEL,
            WM_MOUSEHWHEEL,
            WM_MBUTTONDOWN,
            WM_XBUTTONDOWN,
            WM_XBUTTONUP,
        ] {
            assert_eq!(classify(message), None);
        }
        assert_eq!(classify(WM_LBUTTONDOWN), Some((Button::Left, true)));
        assert_eq!(classify(WM_RBUTTONUP), Some((Button::Right, false)));
    }
}
