//! Hook `WH_MOUSE_LL` sur un thread dédié.
//!
//! Règles du callback : aucune allocation, aucun verrou, aucune E/S, aucun `panic` possible.
//! Seule exception volontaire : `CFG_SLOW_MS`, qui endort le callback pour le test T4.

use super::clock;
use super::record::{self, Record, Ring};
use crate::limiter::{Config, Limiter, Mode, Reason, Smooth};
use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{
    AtomicBool, AtomicI64, AtomicPtr, AtomicU8, AtomicU32, AtomicU64, Ordering,
};
use std::thread::JoinHandle;
use windows_sys::Win32::Foundation::{GetLastError, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{GetCurrentThreadId, Sleep};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_APP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_USER,
};

/// Marque posée par le banc sur ses clics simulés (`dwExtraInfo`) : « WCLB ».
pub const BENCH_TAG: usize = 0x5743_4C42;

const LLMHF_INJECTED: u32 = 0x1;
const LLMHF_LOWER_IL_INJECTED: u32 = 0x2;
const WM_APP_REINSTALL: u32 = WM_APP + 1;
const WM_APP_RESET: u32 = WM_APP + 2;
const WM_APP_DROP: u32 = WM_APP + 3;

// ---- Réglages lus par le callback (écrits par les autres threads) ----
pub static CFG_MODE: AtomicU8 = AtomicU8::new(3);
pub static CFG_LIMIT: AtomicU32 = AtomicU32::new(18);
pub static CFG_SMOOTH: AtomicU8 = AtomicU8::new(1);
pub static CFG_DEBOUNCE_US: AtomicU32 = AtomicU32::new(0);
pub static CFG_RIGHT: AtomicBool = AtomicBool::new(false);
/// Banc : seuls les clics marqués `BENCH_TAG` passent par la décision ; les vrais clics passent intacts.
pub static CFG_BENCH_ONLY: AtomicBool = AtomicBool::new(false);
/// T4 : durée de sommeil du callback sur un appui marqué. 0 = désactivé.
pub static CFG_SLOW_MS: AtomicU32 = AtomicU32::new(0);
/// Périmètre : vrai si la fenêtre au premier plan est filtrée.
pub static IN_SCOPE: AtomicBool = AtomicBool::new(true);

// ---- Mesures ----
pub static HOOK_CALLS: AtomicU64 = AtomicU64::new(0);
/// Instant QPC du dernier appui vu par le hook (lu par le chien de garde).
pub static LAST_HOOK_PRESS: AtomicI64 = AtomicI64::new(0);
pub static REINSTALLS: AtomicU32 = AtomicU32::new(0);
pub static UNHOOK_FAILED: AtomicU32 = AtomicU32::new(0);
pub static RING: Ring = Ring::new();
pub static LATENCY: Latency = Latency::new();

static HOOK: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static THREAD_ID: AtomicU32 = AtomicU32::new(0);

struct HookCell(UnsafeCell<[Limiter; 2]>);
// SAFETY: l'état des boutons n'est lu et écrit que par le thread du hook (callback et messages de ce thread).
unsafe impl Sync for HookCell {}
static LIMITERS: HookCell = HookCell(UnsafeCell::new([Limiter::new(), Limiter::new()]));

pub fn mode_code(m: Mode) -> u8 {
    match m {
        Mode::Observe => 0,
        Mode::BlockAll => 1,
        Mode::NoDebounce => 2,
        Mode::Smart => 3,
    }
}

pub fn smooth_code(s: Smooth) -> u8 {
    match s {
        Smooth::Off => 0,
        Smooth::Standard => 1,
        Smooth::Fort => 2,
    }
}

/// Publie une configuration : effet sur l'événement suivant.
pub fn set_config(c: &Config) {
    CFG_MODE.store(mode_code(c.mode), Ordering::Relaxed);
    CFG_LIMIT.store(c.limit, Ordering::Relaxed);
    CFG_SMOOTH.store(smooth_code(c.smooth), Ordering::Relaxed);
    CFG_DEBOUNCE_US.store((c.debounce_ms * 1000.0) as u32, Ordering::Relaxed);
}

#[inline]
fn load_config() -> Config {
    Config {
        mode: match CFG_MODE.load(Ordering::Relaxed) {
            0 => Mode::Observe,
            1 => Mode::BlockAll,
            2 => Mode::NoDebounce,
            _ => Mode::Smart,
        },
        limit: CFG_LIMIT.load(Ordering::Relaxed),
        smooth: match CFG_SMOOTH.load(Ordering::Relaxed) {
            0 => Smooth::Off,
            2 => Smooth::Fort,
            _ => Smooth::Standard,
        },
        debounce_ms: f64::from(CFG_DEBOUNCE_US.load(Ordering::Relaxed)) / 1000.0,
    }
}

unsafe extern "system" fn ll_mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let entry = clock::now_ticks();
    HOOK_CALLS.fetch_add(1, Ordering::Relaxed);
    let pass = || unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) };
    if code < 0 || lparam == 0 {
        return pass();
    }
    let (button, press): (usize, bool) = match wparam as u32 {
        WM_LBUTTONDOWN => (0, true),
        WM_LBUTTONUP => (0, false),
        WM_RBUTTONDOWN => (1, true),
        WM_RBUTTONUP => (1, false),
        _ => return pass(),
    };
    // SAFETY: pour WH_MOUSE_LL, lParam pointe vers un MSLLHOOKSTRUCT valide pendant l'appel.
    let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
    let tagged = info.dwExtraInfo == BENCH_TAG;
    let injected = info.flags & (LLMHF_INJECTED | LLMHF_LOWER_IL_INJECTED) != 0;
    if press {
        LAST_HOOK_PRESS.store(entry, Ordering::Relaxed);
        let slow = CFG_SLOW_MS.load(Ordering::Relaxed);
        if slow > 0 && tagged {
            // SAFETY: Sleep n'a pas de précondition. Test T4 uniquement.
            unsafe { Sleep(slow) };
        }
    }
    let source = if tagged {
        record::SRC_BENCH
    } else if injected {
        record::SRC_INJECTED
    } else {
        record::SRC_PHYSICAL
    };
    let limited = button == 0 || CFG_RIGHT.load(Ordering::Relaxed);
    let filtered = if CFG_BENCH_ONLY.load(Ordering::Relaxed) {
        tagged
    } else {
        !injected && limited && IN_SCOPE.load(Ordering::Relaxed)
    };
    let outcome: u8 = if !filtered {
        if injected && !tagged {
            record::OUT_INJECTED
        } else if !limited {
            record::OUT_NOT_LIMITED
        } else {
            record::OUT_SCOPE
        }
    } else {
        let t = clock::ticks_to_ms(entry);
        // SAFETY: LIMITERS n'est touché que par ce thread ; button vaut 0 ou 1.
        let lim = unsafe { &mut (*LIMITERS.0.get())[button & 1] };
        if press {
            lim.on_press(&load_config(), t) as u8
        } else {
            lim.on_release(t);
            record::OUT_RELEASE
        }
    };
    let blocked = filtered && press && Reason::from_u8(outcome).is_some_and(Reason::blocked);
    let decided = clock::now_ticks();
    RING.push(Record {
        ticks: entry,
        cb_ns: clock::dur_ns(decided - entry).min(u64::from(u32::MAX)) as u32,
        press: u8::from(press),
        button: button as u8,
        source,
        outcome,
        blocked: u8::from(blocked),
    });
    if filtered {
        LATENCY.add(clock::dur_ns(clock::now_ticks() - entry));
    }
    if blocked { 1 } else { pass() }
}

fn install() -> bool {
    // SAFETY: le callback est une fonction 'static ; GetModuleHandleW(null) renvoie le module courant.
    let h = unsafe {
        SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(ll_mouse),
            GetModuleHandleW(std::ptr::null()),
            0,
        )
    };
    if h.is_null() {
        return false;
    }
    HOOK.store(h, Ordering::SeqCst);
    true
}

fn reinstall() {
    let old = HOOK.swap(null_mut(), Ordering::SeqCst);
    // SAFETY: old provient de SetWindowsHookExW ; UnhookWindowsHookEx échoue proprement si Windows l'a déjà retiré.
    let ok = !old.is_null() && unsafe { UnhookWindowsHookEx(old) } != 0;
    let err = if ok { 0 } else { unsafe { GetLastError() } };
    if !ok {
        UNHOOK_FAILED.fetch_add(1, Ordering::Relaxed);
    }
    let ok2 = install();
    REINSTALLS.fetch_add(1, Ordering::Relaxed);
    super::log_event(format!(
        "Réinstallation du hook : ancien hook {} ; nouveau hook {}",
        if ok {
            "retiré normalement".to_string()
        } else {
            format!("déjà invalide (erreur {err}, le hook n'existait plus)")
        },
        if ok2 { "installé" } else { "ÉCHEC" }
    ));
}

/// Démarre le thread du hook et attend que le hook soit installé.
pub fn start() -> Result<JoinHandle<()>, String> {
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    let handle = std::thread::Builder::new()
        .name("wcl-hook".into())
        .spawn(move || {
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: crée la file de messages du thread avant de publier son identifiant.
            unsafe {
                PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
                THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
            }
            if !install() {
                let _ = tx.send(Err(format!(
                    "SetWindowsHookExW a échoué (erreur {})",
                    unsafe { GetLastError() }
                )));
                return;
            }
            let _ = tx.send(Ok(()));
            loop {
                // SAFETY: msg est une variable locale valide.
                let r = unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) };
                if r <= 0 {
                    break;
                }
                match msg.message {
                    WM_APP_REINSTALL => reinstall(),
                    // SAFETY: exécuté sur le thread du hook, hors callback.
                    WM_APP_RESET => unsafe { *LIMITERS.0.get() = [Limiter::new(), Limiter::new()] },
                    // Test T4b : retire le hook comme le ferait Windows, sans effacer HOOK.
                    WM_APP_DROP => {
                        let h = HOOK.load(Ordering::SeqCst);
                        if !h.is_null() {
                            // SAFETY: h provient de SetWindowsHookExW.
                            unsafe { UnhookWindowsHookEx(h) };
                        }
                    }
                    _ => {}
                }
            }
            let h = HOOK.swap(null_mut(), Ordering::SeqCst);
            if !h.is_null() {
                // SAFETY: h provient de SetWindowsHookExW.
                unsafe { UnhookWindowsHookEx(h) };
            }
        })
        .map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())??;
    Ok(handle)
}

fn post(msg: u32) -> bool {
    let tid = THREAD_ID.load(Ordering::SeqCst);
    // SAFETY: tid est le thread du hook, qui possède une file de messages.
    tid != 0 && unsafe { PostThreadMessageW(tid, msg, 0, 0) } != 0
}

pub fn request_reinstall() -> bool {
    post(WM_APP_REINSTALL)
}

/// Remet l'état des boutons à zéro (fenêtre vide, seau plein).
pub fn request_reset() -> bool {
    post(WM_APP_RESET)
}

/// Test T4b : simule un retrait silencieux du hook par Windows.
pub fn request_simulated_removal() -> bool {
    post(WM_APP_DROP)
}

/// Retire le hook et termine le thread.
pub fn stop(handle: JoinHandle<()>) {
    CFG_SLOW_MS.store(0, Ordering::SeqCst);
    post(WM_QUIT);
    let _ = handle.join();
}

/// Histogramme du temps passé dans le callback : cases de 100 ns jusqu'à 1 ms.
pub struct Latency {
    buckets: [AtomicU32; 10_000],
    over: AtomicU32,
    max_ns: AtomicU64,
    count: AtomicU64,
}

impl Latency {
    pub const fn new() -> Self {
        Latency {
            buckets: [const { AtomicU32::new(0) }; 10_000],
            over: AtomicU32::new(0),
            max_ns: AtomicU64::new(0),
            count: AtomicU64::new(0),
        }
    }

    #[inline]
    pub fn add(&self, ns: u64) {
        let i = (ns / 100) as usize;
        match self.buckets.get(i) {
            Some(b) => {
                b.fetch_add(1, Ordering::Relaxed);
            }
            None => {
                self.over.fetch_add(1, Ordering::Relaxed);
            }
        }
        self.max_ns.fetch_max(ns, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
    }

    pub fn reset(&self) {
        for b in &self.buckets {
            b.store(0, Ordering::Relaxed);
        }
        self.over.store(0, Ordering::Relaxed);
        self.max_ns.store(0, Ordering::Relaxed);
        self.count.store(0, Ordering::Relaxed);
    }

    pub fn count(&self) -> u64 {
        self.count.load(Ordering::Relaxed)
    }

    pub fn max_ns(&self) -> u64 {
        self.max_ns.load(Ordering::Relaxed)
    }

    pub fn over_1ms(&self) -> u32 {
        self.over.load(Ordering::Relaxed)
    }

    /// Percentile en nanosecondes (borne haute de la case). None si aucune mesure.
    pub fn percentile(&self, p: f64) -> Option<u64> {
        let n = self.count();
        if n == 0 {
            return None;
        }
        let target = ((p / 100.0) * n as f64).ceil().max(1.0) as u64;
        let mut acc = 0u64;
        for (i, b) in self.buckets.iter().enumerate() {
            acc += u64::from(b.load(Ordering::Relaxed));
            if acc >= target {
                return Some((i as u64 + 1) * 100);
            }
        }
        Some(self.max_ns())
    }
}

impl Default for Latency {
    fn default() -> Self {
        Self::new()
    }
}
