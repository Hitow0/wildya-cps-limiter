//! Périmètre : quelle fenêtre est au premier plan, et est-ce un Minecraft pris en charge ?
//!
//! `SetWinEventHook(EVENT_SYSTEM_FOREGROUND, …, WINEVENT_OUTOFCONTEXT)` prévient de chaque
//! changement ; on relit alors la fenêtre au premier plan, sa classe, le nom de son processus et son
//! élévation.
//!
//! L'événement ne suffit pas : au lancement de Lunar 1.8.9, Windows annonce la fenêtre du jeu alors
//! qu'elle n'est pas encore au premier plan, puis la passe au premier plan deux secondes plus tard
//! sans nouvel événement. Le jeu restait non détecté, donc non filtré, jusqu'au premier Alt+Tab.
//! Le thread relit donc aussi le premier plan toutes les [`POLL_MS`] millisecondes et réévalue
//! quand la fenêtre a changé.
//! Lecture seule : aucune injection, aucune lecture de la mémoire ou des fichiers du jeu.

use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};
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
    EVENT_SYSTEM_FOREGROUND, GetClassNameW, GetForegroundWindow, GetMessageW, GetWindowTextW,
    GetWindowThreadProcessId, KillTimer, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    SetTimer, WINEVENT_OUTOFCONTEXT, WM_QUIT, WM_TIMER, WM_USER,
};

use crate::hook::IN_SCOPE;
use crate::settings::GLOBAL;

/// Classes de fenêtre reconnues. Le jeu est reconnu par sa classe ; le nom du processus n'est
/// qu'affiché (un client peut renommer son `javaw.exe`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeRules {
    /// Filtrées : LWJGL 2 (1.7.10, 1.8.9), dont le blocage est vérifié en jeu.
    pub supported_classes: Vec<String>,
    /// Reconnues comme Minecraft mais jamais filtrées : GLFW (1.13 et plus), où le blocage
    /// échoue en jeu (risque R2).
    pub unsupported_classes: Vec<String>,
}

impl Default for ScopeRules {
    fn default() -> Self {
        Self {
            supported_classes: vec!["LWJGL".to_owned()],
            unsupported_classes: vec!["GLFW30".to_owned()],
        }
    }
}

/// Ce qu'est la fenêtre au premier plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    /// Pas de Minecraft au premier plan.
    None,
    /// Minecraft pris en charge : filtré en périmètre « Minecraft uniquement ».
    Supported,
    /// Minecraft d'une version non prise en charge : signalé, jamais filtré.
    Unsupported,
}

/// La fenêtre au premier plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreground {
    /// Nom de l'exécutable, sans chemin ; vide s'il est illisible.
    pub process: String,
    pub class: String,
    pub game: Game,
    /// Version de Minecraft lue dans le titre de la fenêtre (« 1.8.9 »), si le titre en montre une.
    pub version: Option<String>,
    /// `None` : jeton illisible, le plus souvent un processus élevé vu d'un processus non élevé.
    pub elevated: Option<bool>,
    /// Vrai si c'est une fenêtre du limiteur lui-même.
    pub own: bool,
    /// Processus de la fenêtre (0 : aucune).
    pub pid: u32,
}

impl Foreground {
    const NONE: Foreground = Foreground {
        process: String::new(),
        class: String::new(),
        game: Game::None,
        version: None,
        elevated: Some(false),
        own: false,
        pid: 0,
    };

    /// Vrai si Windows empêche le hook de voir les clics de cette fenêtre (UIPI) : fenêtre élevée,
    /// ou jeton illisible, alors que le limiteur ne l'est pas.
    pub fn out_of_reach(&self, self_elevated: bool) -> bool {
        !self_elevated && self.elevated != Some(false)
    }
}

/// Première version de Minecraft Java (« 1.x » ou « 1.x.y ») d'un titre de fenêtre. Les numéros
/// qui ne commencent pas par 1 (version d'un launcher, « v2.15.1 ») sont ignorés, comme ceux
/// collés à un autre chiffre ou à un point.
pub fn version_in(title: &str) -> Option<String> {
    let bytes = title.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let starts = bytes.get(i) == Some(&b'1')
            && bytes.get(i + 1) == Some(&b'.')
            && bytes.get(i + 2).is_some_and(u8::is_ascii_digit)
            && (i == 0
                || bytes
                    .get(i - 1)
                    .is_some_and(|b| !b.is_ascii_digit() && *b != b'.'));
        if starts {
            let mut end = i + 2;
            let mut dots = 1;
            while let Some(b) = bytes.get(end) {
                if b.is_ascii_digit() {
                    end += 1;
                } else if *b == b'.'
                    && dots < 2
                    && bytes.get(end + 1).is_some_and(u8::is_ascii_digit)
                {
                    dots += 1;
                    end += 1;
                } else {
                    break;
                }
            }
            return title.get(i..end).map(str::to_owned);
        }
        i += 1;
    }
    None
}

/// Classe une fenêtre d'après sa classe.
pub fn game_of(class: &str, rules: &ScopeRules) -> Game {
    if rules.supported_classes.iter().any(|c| c == class) {
        Game::Supported
    } else if rules.unsupported_classes.iter().any(|c| c == class) {
        Game::Unsupported
    } else {
        Game::None
    }
}

static RULES: Mutex<Option<ScopeRules>> = Mutex::new(None);
static FOREGROUND: Mutex<Foreground> = Mutex::new(Foreground::NONE);
/// Vrai si le premier plan est un Minecraft pris en charge.
static SUPPORTED: AtomicBool = AtomicBool::new(false);
/// Vrai si le premier plan est une fenêtre du limiteur.
static OWN: AtomicBool = AtomicBool::new(false);
/// Vrai si Windows cache au hook les clics du premier plan (lu par le chien de garde).
pub(crate) static OUT_OF_REACH: AtomicBool = AtomicBool::new(false);
/// Incrémenté à chaque changement de premier plan.
pub(crate) static CHANGES: AtomicU32 = AtomicU32::new(0);
static SELF_ELEVATED: AtomicBool = AtomicBool::new(false);
static THREAD_ID: AtomicU32 = AtomicU32::new(0);
/// Dernière fenêtre évaluée, comparée au premier plan à chaque relecture.
static EVALUATED: AtomicIsize = AtomicIsize::new(0);

/// Intervalle de relecture du premier plan, en millisecondes : un changement manqué par
/// l'événement est rattrapé en 100 ms au plus.
pub const POLL_MS: u32 = 100;

/// Dernière fenêtre vue au premier plan.
pub(crate) fn foreground() -> Foreground {
    FOREGROUND
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Recalcule le booléen lu par le hook après un changement de périmètre ou de premier plan.
///
/// En périmètre global, la fenêtre du limiteur reste hors périmètre : ses boutons répondent
/// toujours, et sa zone d'essai voit chaque appui, puisqu'elle a son propre moteur et ne doit
/// pas compter dans la session.
pub(crate) fn refresh_in_scope() {
    let global = GLOBAL.load(Ordering::Relaxed) && !OWN.load(Ordering::Relaxed);
    IN_SCOPE.store(
        global || SUPPORTED.load(Ordering::Relaxed),
        Ordering::Relaxed,
    );
}

fn token_elevated(process: HANDLE) -> Option<bool> {
    let mut token: HANDLE = null_mut();
    // SAFETY: `process` est un handle de processus valide ; `token` est une variable locale.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut len = 0u32;
    // SAFETY: tampon de la taille de TOKEN_ELEVATION, annoncée à l'appel.
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            (&raw mut elevation).cast::<c_void>(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
    } != 0;
    // SAFETY: `token` a été ouvert ci-dessus.
    unsafe { CloseHandle(token) };
    ok.then_some(elevation.TokenIsElevated != 0)
}

/// Le processus courant est-il élevé ?
pub fn self_elevated() -> bool {
    // SAFETY: pseudo-handle du processus courant, toujours valide, à ne pas fermer.
    token_elevated(unsafe { GetCurrentProcess() }).unwrap_or(false)
}

/// Titre d'une fenêtre. À n'appeler que pour la fenêtre d'un autre processus (voir `read_window`).
fn window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    // SAFETY: tampon local dont la taille est annoncée ; un hwnd invalide donne 0.
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    let len = usize::try_from(len).unwrap_or(0);
    String::from_utf16_lossy(buf.get(..len).unwrap_or_default())
}

fn read_window(hwnd: HWND, rules: &ScopeRules) -> Foreground {
    let mut pid = 0u32;
    let mut class_buf = [0u16; 256];
    // SAFETY: tampons locaux dont la taille est annoncée ; un hwnd invalide donne 0.
    let class_len = unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32)
    };
    let class_len = usize::try_from(class_len).unwrap_or(0);
    let class = String::from_utf16_lossy(class_buf.get(..class_len).unwrap_or_default());
    let mut process = String::new();
    let mut elevated = None;
    // SAFETY: OpenProcess renvoie null en cas d'échec.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if !handle.is_null() {
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        // SAFETY: tampon local dont la taille est annoncée ; `len` reçoit la longueur écrite.
        if unsafe { QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len) } != 0 {
            let path = String::from_utf16_lossy(buf.get(..len as usize).unwrap_or_default());
            process = path.rsplit('\\').next().unwrap_or_default().to_owned();
        }
        elevated = token_elevated(handle);
        // SAFETY: `handle` a été ouvert ci-dessus.
        unsafe { CloseHandle(handle) };
    }
    let own = pid == std::process::id();
    let game = game_of(&class, rules);
    // Titre lu seulement pour une fenêtre de jeu d'un autre processus : Windows le lit alors sans
    // envoyer de message, un jeu figé ne bloque pas ce thread. Sur une fenêtre de ce processus
    // (celle du limiteur, au premier plan au lancement), il enverrait WM_GETTEXT au thread
    // principal, qui peut attendre ce thread : interblocage.
    let version = if game != Game::None && !own {
        version_in(&window_title(hwnd))
    } else {
        None
    };
    Foreground {
        version,
        game,
        process,
        class,
        elevated,
        own,
        pid,
    }
}

fn evaluate(hwnd: HWND) {
    if hwnd.is_null() {
        return;
    }
    let rules = RULES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .unwrap_or_default();
    let window = read_window(hwnd, &rules);
    SUPPORTED.store(window.game == Game::Supported, Ordering::Relaxed);
    OWN.store(window.own, Ordering::Relaxed);
    OUT_OF_REACH.store(
        window.out_of_reach(SELF_ELEVATED.load(Ordering::Relaxed)),
        Ordering::Relaxed,
    );
    refresh_in_scope();
    *FOREGROUND.lock().unwrap_or_else(PoisonError::into_inner) = window;
    EVALUATED.store(hwnd as isize, Ordering::Relaxed);
    CHANGES.fetch_add(1, Ordering::Relaxed);
}

/// Relecture périodique : réévalue si le premier plan n'est plus la fenêtre évaluée. Relit aussi
/// la version tant qu'elle manque : Lunar recrée sa fenêtre au lancement, d'abord sans titre.
fn poll() {
    // SAFETY: simple lecture.
    let current = unsafe { GetForegroundWindow() };
    if current.is_null() {
        return;
    }
    if current as isize != EVALUATED.load(Ordering::Relaxed) {
        evaluate(current);
        return;
    }
    let missing = {
        let fg = FOREGROUND.lock().unwrap_or_else(PoisonError::into_inner);
        fg.game != Game::None && !fg.own && fg.version.is_none()
    };
    if missing && let Some(version) = version_in(&window_title(current)) {
        FOREGROUND
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .version = Some(version);
        CHANGES.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    // La fenêtre de l'événement n'est pas toujours le premier plan : un clic sur une fenêtre sans
    // activation (WS_EX_NOACTIVATE, comme un overlay) l'annonce sans que le premier plan change.
    // Croire l'événement mettrait le limiteur en veille par-dessus Minecraft, jusqu'au prochain
    // changement de fenêtre. Le premier plan réel fait foi ; l'événement sert seulement s'il n'y
    // en a pas (pendant une bascule).
    // SAFETY: simple lecture.
    let current = unsafe { GetForegroundWindow() };
    evaluate(if current.is_null() { hwnd } else { current });
}

/// Erreur au démarrage du suivi du premier plan.
#[derive(Debug, thiserror::Error)]
pub enum ScopeError {
    #[error("SetWinEventHook a échoué")]
    Install,
    #[error("thread du premier plan impossible à démarrer : {0}")]
    Thread(#[from] std::io::Error),
    #[error("le thread du premier plan s'est arrêté avant de démarrer")]
    Lost,
}

/// Démarre le suivi du premier plan et lit la fenêtre courante.
pub(crate) fn start(rules: ScopeRules) -> Result<JoinHandle<()>, ScopeError> {
    *RULES.lock().unwrap_or_else(PoisonError::into_inner) = Some(rules);
    SELF_ELEVATED.store(self_elevated(), Ordering::Relaxed);
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), ScopeError>>();
    let handle = std::thread::Builder::new()
        .name("wcl-foreground".into())
        .spawn(move || {
            // SAFETY: MSG est une structure C sans invariant ; zéro est une valeur valide.
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: crée la file de messages de ce thread avant de publier son identifiant.
            unsafe {
                PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
                THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
            }
            // SAFETY: callback 'static ; hors contexte, il est appelé dans la boucle de messages
            // de ce thread.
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
                THREAD_ID.store(0, Ordering::SeqCst);
                let _ = tx.send(Err(ScopeError::Install));
                return;
            }
            // SAFETY: sans précondition.
            evaluate(unsafe { GetForegroundWindow() });
            // SAFETY: minuterie de thread (sans fenêtre) : WM_TIMER arrive dans cette file.
            let timer = unsafe { SetTimer(null_mut(), 0, POLL_MS, None) };
            let _ = tx.send(Ok(()));
            // SAFETY: `msg` est une variable locale valide.
            while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
                if msg.message == WM_TIMER {
                    poll();
                }
            }
            // SAFETY: `timer` vient de SetTimer ; 0 (échec) est ignoré par Windows.
            unsafe { KillTimer(null_mut(), timer) };
            // SAFETY: `hook` vient de SetWinEventHook.
            unsafe { UnhookWinEvent(hook) };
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
            Err(ScopeError::Lost)
        }
    }
}

/// Retire le hook d'événements et termine le thread.
pub(crate) fn stop(handle: JoinHandle<()>) {
    let thread = THREAD_ID.load(Ordering::SeqCst);
    if thread != 0 {
        // SAFETY: thread avec file de messages ; échoue proprement s'il est terminé.
        unsafe { PostThreadMessageW(thread, WM_QUIT, 0, 0) };
    }
    let _ = handle.join();
    EVALUATED.store(0, Ordering::Relaxed);
    SUPPORTED.store(false, Ordering::Relaxed);
    OUT_OF_REACH.store(false, Ordering::Relaxed);
    *FOREGROUND.lock().unwrap_or_else(PoisonError::into_inner) = Foreground::NONE;
    refresh_in_scope();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_are_recognised_by_window_class() {
        let rules = ScopeRules::default();
        assert_eq!(game_of("LWJGL", &rules), Game::Supported);
        assert_eq!(game_of("GLFW30", &rules), Game::Unsupported);
        assert_eq!(game_of("SunAwtFrame", &rules), Game::None);
        assert_eq!(game_of("lwjgl", &rules), Game::None);
        assert_eq!(game_of("", &rules), Game::None);
    }

    #[test]
    fn minecraft_version_is_read_from_the_title() {
        assert_eq!(version_in("Minecraft 1.8.9").as_deref(), Some("1.8.9"));
        assert_eq!(version_in("Minecraft 1.7.10").as_deref(), Some("1.7.10"));
        assert_eq!(
            version_in("Lunar Client 1.8.9 (v2.16.0-2412)").as_deref(),
            Some("1.8.9")
        );
        assert_eq!(
            version_in("Badlion Client v3.18.2 (1.8.9)").as_deref(),
            Some("1.8.9")
        );
        assert_eq!(
            version_in("Minecraft* 1.21.4 - Multijoueur").as_deref(),
            Some("1.21.4")
        );
        assert_eq!(version_in("Minecraft 1.8").as_deref(), Some("1.8"));
        assert_eq!(version_in("Minecraft 1.8.9.").as_deref(), Some("1.8.9"));
        assert_eq!(version_in("Lunar Client v2.15.1"), None);
        assert_eq!(version_in("Build 11.8.2"), None);
        assert_eq!(version_in("Minecraft"), None);
        assert_eq!(version_in("1."), None);
        assert_eq!(version_in(""), None);
    }

    #[test]
    fn elevated_window_is_out_of_reach_only_when_not_elevated() {
        let mut w = Foreground::NONE;
        assert!(!w.out_of_reach(false));
        w.elevated = Some(true);
        assert!(w.out_of_reach(false));
        assert!(!w.out_of_reach(true));
        w.elevated = None;
        assert!(w.out_of_reach(false));
    }

    #[test]
    fn current_foreground_is_read() {
        let _guard = crate::test_lock();
        let handle = start(ScopeRules::default()).expect("suivi du premier plan");
        assert!(CHANGES.load(Ordering::Relaxed) >= 1 || foreground() == Foreground::NONE);
        stop(handle);
        assert_eq!(foreground(), Foreground::NONE);
    }

    /// Un changement de premier plan sans événement (lancement de Lunar 1.8.9) est rattrapé par la
    /// relecture : on fait croire au thread qu'il a évalué une autre fenêtre.
    #[test]
    fn a_missed_foreground_change_is_caught_by_the_poll() {
        let _guard = crate::test_lock();
        // SAFETY: simple lecture.
        if unsafe { GetForegroundWindow() }.is_null() {
            eprintln!("aucune fenêtre au premier plan (session sans bureau) : test sans objet");
            return;
        }
        let handle = start(ScopeRules::default()).expect("suivi du premier plan");
        let stale = Foreground {
            class: "fenêtre disparue".to_owned(),
            ..Foreground::NONE
        };
        *FOREGROUND.lock().unwrap_or_else(PoisonError::into_inner) = stale.clone();
        EVALUATED.store(1, Ordering::Relaxed);
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(1000);
        while foreground() == stale && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let caught = foreground();
        let evaluated = EVALUATED.load(Ordering::Relaxed);
        stop(handle);
        assert_ne!(
            caught, stale,
            "la relecture n'a pas réévalué le premier plan"
        );
        assert_ne!(evaluated, 1);
    }
}
