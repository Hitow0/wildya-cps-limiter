//! Chien de garde Raw Input.
//!
//! Une fenêtre message-only reçoit les appuis en Raw Input (`RIDEV_INPUTSINK`), en lecture seule.
//! Si Raw Input voit des appuis et que le hook n'en voit plus depuis 500 ms, Windows a sans doute
//! retiré le hook : il est réinstallé. Raw Input sert aussi de second compteur, indépendant du hook.
//! Rien n'est fait quand Windows cache au hook les clics d'une fenêtre élevée (UIPI) : réinstaller
//! n'y changerait rien.

use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::thread::JoinHandle;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT,
    RIDEV_INPUTSINK, RIM_TYPEMOUSE, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE,
    KillTimer, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, RegisterClassW, SetTimer,
    WM_INPUT, WM_QUIT, WM_TIMER, WM_USER, WNDCLASSW,
};

use super::{clock, hook, scope};

const RI_MOUSE_LEFT_BUTTON_DOWN: u16 = 0x0001;
const RI_MOUSE_RIGHT_BUTTON_DOWN: u16 = 0x0004;
/// Silence du hook au-delà duquel il est réinstallé.
const SILENCE_MS: f64 = 500.0;
/// Tolérance : un appui vu par le hook un peu avant l'appui Raw Input correspondant.
const MATCH_MS: f64 = 50.0;
/// Délai minimal entre deux réinstallations.
const COOLDOWN_MS: f64 = 2000.0;
const TIMER_MS: u32 = 100;

/// Appuis gauche et droit vus par Raw Input.
pub(crate) static RAW_PRESSES: AtomicU64 = AtomicU64::new(0);
/// Silences du hook constatés.
pub(crate) static DETECTIONS: AtomicU32 = AtomicU32::new(0);
/// Premier appui Raw Input pas encore vu par le hook (instant QPC), 0 si aucun.
static PENDING: AtomicI64 = AtomicI64::new(0);
static LAST_ACTION: AtomicI64 = AtomicI64::new(i64::MIN / 2);
static THREAD_ID: AtomicU32 = AtomicU32::new(0);

/// Décision du chien de garde à un instant donné, tous instants en ticks QPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Check {
    /// Rien en attente, ou le hook a vu l'appui.
    Fine,
    /// Appui en attente depuis moins de 500 ms.
    Waiting,
    /// Hook muet : réinstaller.
    Reinstall,
    /// Hook muet, mais réinstallation récente ou fenêtre hors d'atteinte : ne rien faire.
    Hold,
}

/// Règle du chien de garde, sans effet de bord.
pub(crate) fn judge(
    now: i64,
    pending: i64,
    last_hook_press: i64,
    last_action: i64,
    out_of_reach: bool,
) -> Check {
    if pending == 0 || last_hook_press >= pending - clock::ms_to_ticks(MATCH_MS) {
        return Check::Fine;
    }
    if now - pending < clock::ms_to_ticks(SILENCE_MS) {
        return Check::Waiting;
    }
    if out_of_reach || now - last_action < clock::ms_to_ticks(COOLDOWN_MS) {
        Check::Hold
    } else {
        Check::Reinstall
    }
}

fn on_raw(input: HRAWINPUT) {
    let now = clock::now_ticks();
    let mut raw = MaybeUninit::<RAWINPUT>::zeroed();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: tampon de la taille annoncée ; `input` vient du WM_INPUT en cours.
    let n = unsafe {
        GetRawInputData(
            input,
            RID_INPUT,
            raw.as_mut_ptr().cast::<c_void>(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if n == 0 || n == u32::MAX {
        return;
    }
    // SAFETY: la structure a été remplie (ou laissée à zéro, valeur valide pour ce type C).
    let raw = unsafe { raw.assume_init() };
    if raw.header.dwType != RIM_TYPEMOUSE {
        return;
    }
    // SAFETY: dwType vaut RIM_TYPEMOUSE : la variante souris de l'union est active.
    let flags = unsafe { raw.data.mouse.Anonymous.Anonymous.usButtonFlags };
    if flags & (RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN) != 0 {
        RAW_PRESSES.fetch_add(1, Ordering::Relaxed);
        if PENDING.load(Ordering::Relaxed) == 0 {
            PENDING.store(now, Ordering::Relaxed);
        }
    }
}

fn check() {
    let now = clock::now_ticks();
    let verdict = judge(
        now,
        PENDING.load(Ordering::Relaxed),
        hook::LAST_PRESS.load(Ordering::Relaxed),
        LAST_ACTION.load(Ordering::Relaxed),
        scope::OUT_OF_REACH.load(Ordering::Relaxed),
    );
    match verdict {
        Check::Fine => PENDING.store(0, Ordering::Relaxed),
        Check::Waiting => {}
        Check::Hold => {
            PENDING.store(0, Ordering::Relaxed);
        }
        Check::Reinstall => {
            PENDING.store(0, Ordering::Relaxed);
            DETECTIONS.fetch_add(1, Ordering::Relaxed);
            LAST_ACTION.store(now, Ordering::Relaxed);
            hook::request_reinstall();
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            on_raw(lparam as HRAWINPUT);
            // SAFETY: traitement par défaut, qui libère les données Raw Input.
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_TIMER => {
            check();
            0
        }
        // SAFETY: traitement par défaut des autres messages.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Erreur au démarrage du chien de garde.
#[derive(Debug, thiserror::Error)]
pub enum WatchdogError {
    #[error("fenêtre Raw Input impossible à créer")]
    Window,
    #[error("RegisterRawInputDevices a échoué")]
    Register,
    #[error("thread du chien de garde impossible à démarrer : {0}")]
    Thread(#[from] std::io::Error),
    #[error("le thread du chien de garde s'est arrêté avant de démarrer")]
    Lost,
}

/// Démarre le chien de garde : fenêtre message-only, Raw Input, minuterie de 100 ms.
pub(crate) fn start() -> Result<JoinHandle<()>, WatchdogError> {
    PENDING.store(0, Ordering::Relaxed);
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), WatchdogError>>();
    let handle = std::thread::Builder::new()
        .name("wcl-watchdog".into())
        .spawn(move || {
            let class: Vec<u16> = "WildyaCpsLimiterRawInput\0".encode_utf16().collect();
            // SAFETY: MSG est une structure C sans invariant ; zéro est une valeur valide.
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: crée la file de messages de ce thread avant de publier son identifiant.
            unsafe {
                PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
                THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
            }
            // SAFETY: `class` vit jusqu'à la fin du thread, après la destruction de la fenêtre ;
            // la classe peut déjà exister après un redémarrage, CreateWindowExW la retrouve.
            let hwnd = unsafe {
                let instance = GetModuleHandleW(std::ptr::null());
                let mut wc: WNDCLASSW = std::mem::zeroed();
                wc.lpfnWndProc = Some(wndproc);
                wc.hInstance = instance;
                wc.lpszClassName = class.as_ptr();
                RegisterClassW(&wc);
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    class.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    null_mut(),
                    instance,
                    std::ptr::null(),
                )
            };
            let fail = |e: WatchdogError| {
                THREAD_ID.store(0, Ordering::SeqCst);
                let _ = tx.send(Err(e));
            };
            if hwnd.is_null() {
                fail(WatchdogError::Window);
                return;
            }
            let device = RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x02,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            };
            // SAFETY: une structure valide, taille annoncée.
            let registered =
                unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) };
            if registered == 0 {
                // SAFETY: fenêtre créée ci-dessus par ce thread.
                unsafe { DestroyWindow(hwnd) };
                fail(WatchdogError::Register);
                return;
            }
            // SAFETY: fenêtre de ce thread ; WM_TIMER arrive dans wndproc.
            unsafe { SetTimer(hwnd, 1, TIMER_MS, None) };
            let _ = tx.send(Ok(()));
            // SAFETY: `msg` est une variable locale valide ; la fenêtre appartient à ce thread.
            unsafe {
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&msg);
                }
                KillTimer(hwnd, 1);
                DestroyWindow(hwnd);
            }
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
            Err(WatchdogError::Lost)
        }
    }
}

/// Arrête le chien de garde : la fenêtre détruite, son enregistrement Raw Input disparaît avec.
pub(crate) fn stop(handle: JoinHandle<()>) {
    let thread = THREAD_ID.load(Ordering::SeqCst);
    if thread != 0 {
        // SAFETY: thread avec file de messages ; échoue proprement s'il est terminé.
        unsafe { PostThreadMessageW(thread, WM_QUIT, 0, 0) };
    }
    let _ = handle.join();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reinstalls_after_500_ms_of_silence_only() {
        let ms = clock::ms_to_ticks;
        let never = i64::MIN / 2;
        let t0 = ms(10_000.0);
        // Rien en attente.
        assert_eq!(judge(t0, 0, 0, never, false), Check::Fine);
        // Le hook a vu l'appui, même un peu avant Raw Input.
        assert_eq!(
            judge(t0 + ms(600.0), t0, t0 - ms(20.0), never, false),
            Check::Fine
        );
        // Hook muet depuis 400 ms : on attend.
        assert_eq!(judge(t0 + ms(400.0), t0, 0, never, false), Check::Waiting);
        // Hook muet depuis 500 ms : réinstallation.
        assert_eq!(judge(t0 + ms(500.0), t0, 0, never, false), Check::Reinstall);
        // Réinstallation il y a une seconde : on patiente.
        assert_eq!(
            judge(t0 + ms(500.0), t0, 0, t0 - ms(500.0), false),
            Check::Hold
        );
        // Fenêtre élevée hors d'atteinte : réinstaller ne servirait à rien.
        assert_eq!(judge(t0 + ms(900.0), t0, 0, never, true), Check::Hold);
    }
}
