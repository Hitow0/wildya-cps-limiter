//! Périmètre : quelle fenêtre est au premier plan, et est-ce Minecraft ?
//! Lecture du nom de processus et de la classe de fenêtre uniquement : aucune injection.

use super::hook::IN_SCOPE;
use super::log_event;
use std::collections::BTreeSet;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread::JoinHandle;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThreadId, OpenProcess, OpenProcessToken,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, GetClassNameW, GetForegroundWindow, GetMessageW,
    GetWindowThreadProcessId, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    WINEVENT_OUTOFCONTEXT, WM_QUIT, WM_USER,
};

static GLOBAL: AtomicBool = AtomicBool::new(false);
static THREAD_ID: AtomicU32 = AtomicU32::new(0);
/// Couples (processus, classe) vus au premier plan pendant la session.
pub static SEEN: Mutex<BTreeSet<(String, String, bool)>> = Mutex::new(BTreeSet::new());

pub struct WindowInfo {
    pub exe: String,
    pub class: String,
    pub pid: u32,
    /// None : jeton illisible (souvent : processus élevé vu d'un processus non élevé).
    pub elevated: Option<bool>,
}

pub fn is_minecraft(w: &WindowInfo) -> bool {
    let exe = w.exe.to_ascii_lowercase();
    exe == "javaw.exe" || exe == "java.exe" || w.class == "LWJGL" || w.class == "GLFW30"
}

fn token_elevated(process: HANDLE) -> Option<bool> {
    let mut token: HANDLE = null_mut();
    // SAFETY: process est un handle valide ; token est une variable locale.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut len = 0u32;
    // SAFETY: tampon de la taille de TOKEN_ELEVATION.
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            &mut elev as *mut TOKEN_ELEVATION as *mut c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
    } != 0;
    // SAFETY: token ouvert ci-dessus.
    unsafe { CloseHandle(token) };
    ok.then_some(elev.TokenIsElevated != 0)
}

/// Le processus courant est-il élevé ?
pub fn self_elevated() -> Option<bool> {
    // SAFETY: pseudo-handle du processus courant.
    token_elevated(unsafe { GetCurrentProcess() })
}

fn window_info(hwnd: HWND) -> WindowInfo {
    let mut pid = 0u32;
    let mut class_buf = [0u16; 256];
    // SAFETY: tampons locaux de taille annoncée.
    let class_len = unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32)
    };
    let class = String::from_utf16_lossy(&class_buf[..class_len.max(0) as usize]);
    let mut exe = String::from("?");
    let mut elevated = None;
    // SAFETY: OpenProcess renvoie null en cas d'échec.
    let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if !h.is_null() {
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        // SAFETY: tampon local de taille annoncée.
        if unsafe { QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) } != 0 {
            let full = String::from_utf16_lossy(&buf[..len as usize]);
            exe = full.rsplit('\\').next().unwrap_or(&full).to_string();
        }
        elevated = token_elevated(h);
        // SAFETY: h ouvert ci-dessus.
        unsafe { CloseHandle(h) };
    }
    WindowInfo {
        exe,
        class,
        pid,
        elevated,
    }
}

fn evaluate(hwnd: HWND) {
    if hwnd.is_null() {
        return;
    }
    let w = window_info(hwnd);
    let mc = is_minecraft(&w);
    let global = GLOBAL.load(Ordering::Relaxed);
    IN_SCOPE.store(global || mc, Ordering::Relaxed);
    let elev = match w.elevated {
        Some(true) => "oui",
        Some(false) => "non",
        None => "jeton illisible (probablement élevé)",
    };
    log_event(format!(
        "Premier plan : {} · classe {} · pid {} · élevé : {} · Minecraft : {} · filtré : {}",
        w.exe,
        w.class,
        w.pid,
        elev,
        if mc { "oui" } else { "non" },
        if global || mc { "oui" } else { "non" }
    ));
    if let Ok(mut s) = SEEN.lock() {
        s.insert((w.exe, w.class, mc));
    }
}

unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    evaluate(hwnd);
}

/// Démarre le suivi du premier plan. `global` : tout est filtré, le premier plan n'est que journalisé.
pub fn start(global: bool) -> Result<JoinHandle<()>, String> {
    GLOBAL.store(global, Ordering::Relaxed);
    IN_SCOPE.store(global, Ordering::Relaxed);
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let handle = std::thread::Builder::new()
        .name("wcl-scope".into())
        .spawn(move || {
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: appels Win32 sur le thread courant avec des pointeurs valides.
            unsafe {
                PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
                THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
            }
            let hook = unsafe {
                SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_FOREGROUND,
                    null_mut(),
                    Some(on_foreground),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                )
            };
            if hook.is_null() {
                log_event("SetWinEventHook a échoué : périmètre figé".into());
            }
            evaluate(unsafe { GetForegroundWindow() });
            let _ = tx.send(());
            while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {}
            if !hook.is_null() {
                unsafe { UnhookWinEvent(hook) };
            }
        })
        .map_err(|e| e.to_string())?;
    let _ = rx.recv();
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
