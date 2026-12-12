//! Chien de garde Raw Input : si Raw Input voit des appuis et que le hook n'en voit plus
//! depuis 500 ms, le hook a sans doute été retiré par Windows. On le réinstalle.
//! Sert aussi de second compteur, indépendant du hook (écart hook / Raw Input).

use super::hook::{self, BENCH_TAG, LAST_HOOK_PRESS};
use super::{clock, log_event, wide};
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering};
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

const RI_MOUSE_LEFT_BUTTON_DOWN: u16 = 0x0001;
const RI_MOUSE_RIGHT_BUTTON_DOWN: u16 = 0x0004;

pub static ENABLED: AtomicBool = AtomicBool::new(true);
pub static RAW_LEFT_DOWNS: AtomicU64 = AtomicU64::new(0);
pub static RAW_RIGHT_DOWNS: AtomicU64 = AtomicU64::new(0);
/// Appuis sans périphérique source (injectés par un logiciel).
pub static RAW_NO_DEVICE_DOWNS: AtomicU64 = AtomicU64::new(0);
/// Appuis portant la marque du banc dans ulExtraInformation.
pub static RAW_BENCH_DOWNS: AtomicU64 = AtomicU64::new(0);
pub static LAST_RAW_PRESS: AtomicI64 = AtomicI64::new(0);
pub static DETECTIONS: AtomicU32 = AtomicU32::new(0);

static PENDING: AtomicI64 = AtomicI64::new(0);
static LAST_ACTION: AtomicI64 = AtomicI64::new(0);
static THREAD_ID: AtomicU32 = AtomicU32::new(0);

fn note_press(now: i64) {
    LAST_RAW_PRESS.store(now, Ordering::Relaxed);
    if PENDING.load(Ordering::Relaxed) == 0 {
        PENDING.store(now, Ordering::Relaxed);
    }
}

fn on_raw(h: HRAWINPUT) {
    let now = clock::now_ticks();
    let mut raw = MaybeUninit::<RAWINPUT>::zeroed();
    let mut size = std::mem::size_of::<RAWINPUT>() as u32;
    // SAFETY: tampon de la taille annoncée.
    let n = unsafe {
        GetRawInputData(
            h,
            RID_INPUT,
            raw.as_mut_ptr() as *mut c_void,
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if n == 0 || n == u32::MAX {
        return;
    }
    // SAFETY: GetRawInputData a rempli la structure.
    let raw = unsafe { raw.assume_init() };
    if raw.header.dwType != RIM_TYPEMOUSE {
        return;
    }
    // SAFETY: dwType vaut RIM_TYPEMOUSE, la variante souris de l'union est active.
    let (flags, extra) = unsafe {
        let m = raw.data.mouse;
        (
            m.Anonymous.Anonymous.usButtonFlags,
            m.ulExtraInformation as usize,
        )
    };
    let mut pressed = false;
    if flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0 {
        RAW_LEFT_DOWNS.fetch_add(1, Ordering::Relaxed);
        pressed = true;
    }
    if flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0 {
        RAW_RIGHT_DOWNS.fetch_add(1, Ordering::Relaxed);
        pressed = true;
    }
    if pressed {
        if raw.header.hDevice.is_null() {
            RAW_NO_DEVICE_DOWNS.fetch_add(1, Ordering::Relaxed);
        }
        if extra == BENCH_TAG {
            RAW_BENCH_DOWNS.fetch_add(1, Ordering::Relaxed);
        }
        note_press(now);
    }
}

fn check() {
    let pending = PENDING.load(Ordering::Relaxed);
    if pending == 0 {
        return;
    }
    let now = clock::now_ticks();
    if LAST_HOOK_PRESS.load(Ordering::Relaxed) >= pending - clock::ms_to_ticks(50.0) {
        PENDING.store(0, Ordering::Relaxed);
        return;
    }
    if now - pending < clock::ms_to_ticks(500.0) {
        return;
    }
    PENDING.store(0, Ordering::Relaxed);
    DETECTIONS.fetch_add(1, Ordering::Relaxed);
    let since = clock::ticks_to_ms(now) - clock::ticks_to_ms(pending);
    if !ENABLED.load(Ordering::Relaxed) {
        log_event(format!(
            "Chien de garde : hook muet depuis {since:.0} ms alors que Raw Input voit des appuis (réinstallation désactivée)"
        ));
        return;
    }
    if now - LAST_ACTION.load(Ordering::Relaxed) < clock::ms_to_ticks(2000.0) {
        return;
    }
    LAST_ACTION.store(now, Ordering::Relaxed);
    log_event(format!(
        "Chien de garde : hook muet depuis {since:.0} ms alors que Raw Input voit des appuis, réinstallation demandée"
    ));
    hook::request_reinstall();
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            on_raw(lparam as HRAWINPUT);
            // SAFETY: DefWindowProcW libère les données Raw Input.
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_TIMER => {
            check();
            0
        }
        // SAFETY: traitement par défaut.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

pub fn start() -> Result<JoinHandle<()>, String> {
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    let handle = std::thread::Builder::new()
        .name("wcl-watchdog".into())
        .spawn(move || {
            let class = wide("WclProbeRawInput");
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: appels Win32 sur ce thread avec des pointeurs valides pendant toute la durée du thread.
            unsafe {
                PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
                THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
                let hinst = GetModuleHandleW(std::ptr::null());
                let mut wc: WNDCLASSW = std::mem::zeroed();
                wc.lpfnWndProc = Some(wndproc);
                wc.hInstance = hinst;
                wc.lpszClassName = class.as_ptr();
                RegisterClassW(&wc);
                let hwnd = CreateWindowExW(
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
                    hinst,
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    let _ = tx.send(Err("fenêtre Raw Input impossible à créer".into()));
                    return;
                }
                let dev = RAWINPUTDEVICE {
                    usUsagePage: 0x01,
                    usUsage: 0x02,
                    dwFlags: RIDEV_INPUTSINK,
                    hwndTarget: hwnd,
                };
                if RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32)
                    == 0
                {
                    let _ = tx.send(Err("RegisterRawInputDevices a échoué".into()));
                    return;
                }
                SetTimer(hwnd, 1, 100, None);
                let _ = tx.send(Ok(()));
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&msg);
                }
                KillTimer(hwnd, 1);
                DestroyWindow(hwnd);
            }
        })
        .map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())??;
    Ok(handle)
}

pub fn stop(handle: JoinHandle<()>) {
    let tid = THREAD_ID.load(Ordering::SeqCst);
    if tid != 0 {
        // SAFETY: thread avec file de messages.
        unsafe { PostThreadMessageW(tid, WM_QUIT, 0, 0) };
    }
    let _ = handle.join();
}
