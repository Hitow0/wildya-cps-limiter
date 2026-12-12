//! Clics injectés de bout en bout (WCL-033) : `SendInput` → vrai hook → fenêtre. Un clic injecté
//! par un logiciel est transmis, jamais compté par le moteur, et signalé (D4).
//!
//! Le test crée sa propre fenêtre, toujours au-dessus et sans activation, et ne clique que si elle
//! est bien sous le curseur. Limite 1 en périmètre global : si les clics injectés étaient comptés,
//! le deuxième serait supprimé. Le curseur est remis à sa place.
//!
//! Il garde aussi le périmètre : un clic sur une fenêtre sans activation ne doit pas la faire
//! passer pour le premier plan.
//!
//! Ignoré par défaut, parce qu'il déplace le curseur :
//! `cargo test -p win-input --test injected -- --ignored`. La CI le lance avec
//! `WCL_REQUIRE_INPUT=1`, qui change un passage sans entrée souris en échec.
#![cfg(windows)]
#![allow(clippy::expect_used)]

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use win_input::cps_engine::{Mode, Settings as Engine, Smoothing};
use win_input::{Input, Kind, Record, Scope, ScopeRules, Settings};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos,
    GetMessageExtraInfo, HWND_TOPMOST, MSG, PM_REMOVE, PeekMessageW, RegisterClassW,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetCursorPos, SetWindowPos,
    TranslateMessage, WM_LBUTTONDOWN, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP, WindowFromPoint,
};

/// Marque des clics injectés par ce test (`dwExtraInfo`), pour ignorer la vraie souris.
const TAG: usize = 0x5743_4C49;
const CLICKS: u32 = 3;
const LEFT: i32 = 40;
const TOP: i32 = 40;
const SIZE: i32 = 160;

/// Appuis du test reçus par la fenêtre.
static RECEIVED: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: lit l'information du dernier message de ce thread, celui qu'on traite.
    if message == WM_LBUTTONDOWN && unsafe { GetMessageExtraInfo() } as usize == TAG {
        RECEIVED.fetch_add(1, Ordering::SeqCst);
    }
    // SAFETY: arguments reçus de Windows, transmis tels quels.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

/// Fenêtre cible, détruite à la fin du test.
struct Target(HWND);

impl Target {
    fn show() -> Self {
        let class: Vec<u16> = "WclInjectedTarget\0".encode_utf16().collect();
        // SAFETY: module de l'exécutable courant ; la classe et son nom vivent pendant l'appel.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(window_proc);
            wc.hInstance = instance;
            wc.lpszClassName = class.as_ptr();
            RegisterClassW(&wc);
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                LEFT,
                TOP,
                SIZE,
                SIZE,
                null_mut(),
                null_mut(),
                instance,
                null(),
            )
        };
        assert!(!hwnd.is_null(), "fenêtre de test refusée");
        // Pas de ShowWindow : son premier appel dans un processus suit STARTUPINFO et peut activer
        // la fenêtre, qui volerait le premier plan (et le clavier) à l'utilisateur.
        // SAFETY: fenêtre créée ci-dessus par ce thread.
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        };
        pump(Duration::from_millis(100));
        Self(hwnd)
    }

    fn center() -> POINT {
        POINT {
            x: LEFT + SIZE / 2,
            y: TOP + SIZE / 2,
        }
    }

    /// La fenêtre est-elle sous ce point ? Sinon un clic tomberait ailleurs.
    fn under(&self, point: POINT) -> bool {
        // SAFETY: simple lecture.
        unsafe { WindowFromPoint(point) == self.0 }
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        // SAFETY: fenêtre créée par ce thread, détruite une seule fois.
        unsafe { DestroyWindow(self.0) };
    }
}

/// Traite les messages de ce thread pendant `time`.
fn pump(time: Duration) {
    let start = Instant::now();
    // SAFETY: MSG est une structure C sans invariant ; zéro est une valeur valide.
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while start.elapsed() < time {
        // SAFETY: `msg` est une variable locale valide.
        while unsafe { PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) } != 0 {
            // SAFETY: message reçu de PeekMessageW.
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn button(flags: u32) -> bool {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: TAG,
            },
        },
    };
    // Test seulement : un clic marqué, sur la fenêtre du test, pour suivre le chemin injecté.
    #[allow(clippy::disallowed_methods)]
    // SAFETY: un INPUT valide, taille exacte de la structure.
    let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    sent == 1
}

fn no_input(why: &str) {
    assert!(std::env::var_os("WCL_REQUIRE_INPUT").is_none(), "{why}");
    eprintln!("ignoré : {why}");
}

#[test]
#[ignore = "déplace le curseur : lancé par la CI avec --ignored"]
fn injected_clicks_pass_uncounted_and_flagged() {
    let target = Target::show();
    let center = Target::center();
    if !target.under(center) {
        no_input("fenêtre de test couverte, aucun clic envoyé");
        return;
    }
    let settings = Settings {
        engine: Engine {
            mode: Mode::Smart,
            limit: 1,
            smoothing: Smoothing::Off,
            debounce_ms: 0.0,
        },
        left: true,
        right: true,
        scope: Scope::Global,
    };
    let mut input = Input::start(&settings, ScopeRules::default()).expect("hook");
    let mut saved = POINT { x: 0, y: 0 };
    // SAFETY: `saved` est une variable locale valide ; le curseur est remis en place plus bas.
    unsafe {
        GetCursorPos(&mut saved);
        SetCursorPos(center.x, center.y);
    }
    RECEIVED.store(0, Ordering::SeqCst);
    let mut sent = 0;
    for _ in 0..CLICKS {
        // Rien n'est cliqué si la fenêtre n'est plus sous le curseur.
        if !target.under(center) {
            break;
        }
        if button(MOUSEEVENTF_LEFTDOWN) {
            sent += 1;
        }
        pump(Duration::from_millis(20));
        button(MOUSEEVENTF_LEFTUP);
        pump(Duration::from_millis(60));
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    while RECEIVED.load(Ordering::SeqCst) < sent && Instant::now() < deadline {
        pump(Duration::from_millis(10));
    }
    // SAFETY: position lue plus haut.
    unsafe { SetCursorPos(saved.x, saved.y) };
    let mut records: Vec<Record> = Vec::new();
    input.drain(&mut records);
    let foreground_is_ours = input.foreground().own;
    input.stop();

    if sent == 0 {
        no_input("SendInput sans effet dans cette session");
        return;
    }
    assert_eq!(sent, CLICKS, "clics envoyés");
    // Transmis : la limite 1 n'a rien supprimé.
    assert_eq!(
        RECEIVED.load(Ordering::SeqCst),
        CLICKS,
        "appuis reçus par la fenêtre"
    );
    // Un clic sur une fenêtre sans activation ne change pas le premier plan : le périmètre ne doit
    // pas croire que la fenêtre du test (de ce processus, donc exclue) y est passée.
    assert!(
        !foreground_is_ours,
        "le périmètre a pris la fenêtre sans activation pour le premier plan"
    );
    // Signalés, jamais décidés : le moteur ne les a pas comptés.
    let injected = records
        .iter()
        .filter(|r| r.press && matches!(r.kind, Kind::Injected))
        .count();
    assert_eq!(
        injected, CLICKS as usize,
        "appuis signalés injectés : {records:?}"
    );
    let releases = records
        .iter()
        .filter(|r| !r.press && matches!(r.kind, Kind::Injected))
        .count();
    assert_eq!(releases, CLICKS as usize, "relâchements signalés injectés");
}
