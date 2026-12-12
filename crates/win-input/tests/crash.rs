//! Plantage simulé (WCL-032) : un processus qui tient le hook meurt d'un `abort`, comme un
//! `panic` en release (`panic = "abort"`). Windows doit alors rendre la souris : plus aucun
//! événement n'attend le hook du processus mort.
//!
//! Mesure : un second hook, installé ici avant celui du processus enfant, guette un déplacement
//! injecté vers la position actuelle du curseur (un déplacement relatif nul n'atteint pas les
//! hooks). Windows appelle les hooks du plus récent au plus ancien : tant que le hook de l'enfant
//! répond, le déplacement arrive aussitôt. Enfant suspendu, le déplacement n'arrive plus au témoin,
//! ce qui prouve que le hook de l'enfant est bien sur le chemin de la souris. Après le plantage,
//! plus d'attente : le hook a disparu.
//!
//! Ignoré par défaut, parce qu'il gèle la souris une seconde (enfant suspendu) :
//! `cargo test -p win-input --test crash -- --ignored`. La CI le lance avec
//! `WCL_REQUIRE_INPUT=1`, qui change un passage sans entrée souris en échec.
#![cfg(windows)]
#![allow(clippy::expect_used)]

use std::ffi::c_void;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::AsRawHandle;
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use win_input::{Input, ScopeRules, Settings};
use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, INVALID_HANDLE_VALUE, LPARAM, LRESULT, WPARAM,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    GetCurrentThreadId, OpenThread, ResumeThread, SuspendThread, THREAD_SUSPEND_RESUME,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK,
    MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetCursorPos, GetMessageW, GetSystemMetrics, MSG, MSLLHOOKSTRUCT,
    PostThreadMessageW, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SetCursorPos, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL,
    WM_MOUSEMOVE, WM_QUIT,
};

const TEST: &str = "crashed_process_gives_the_mouse_back";
const CHILD: &str = "WCL_CRASH_CHILD";
const READY: &str = "WCL-CHILD-READY";
/// Marque des déplacements injectés par ce test (`dwExtraInfo`), pour ignorer la vraie souris.
const TAG: usize = 0x5743_4C21;
const PROMPT: Duration = Duration::from_millis(100);

static SEEN: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn observe(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 && wparam == WM_MOUSEMOVE as WPARAM {
        // SAFETY: pour WH_MOUSE_LL avec code >= 0, lParam pointe vers un MSLLHOOKSTRUCT valide.
        let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
        if info.dwExtraInfo == TAG {
            SEEN.store(true, Ordering::SeqCst);
        }
    }
    // SAFETY: arguments reçus de Windows, transmis tels quels.
    unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
}

/// Hook témoin sur son propre thread, retiré à la destruction.
struct Observer {
    thread: u32,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Observer {
    fn start() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(move || {
            // SAFETY: callback 'static ; module de l'exécutable courant.
            let hook = unsafe {
                SetWindowsHookExW(WH_MOUSE_LL, Some(observe), GetModuleHandleW(null()), 0)
            };
            // SAFETY: identifiant du thread courant.
            let _ = tx.send((!hook.is_null(), unsafe { GetCurrentThreadId() }));
            if hook.is_null() {
                return;
            }
            // SAFETY: MSG est une structure C sans invariant ; zéro est une valeur valide.
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: `msg` est une variable locale valide.
            while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {}
            // SAFETY: hook installé par ce thread, retiré une seule fois.
            unsafe { UnhookWindowsHookEx(hook) };
        });
        let (installed, thread) = rx.recv().expect("thread du hook témoin");
        assert!(installed, "hook témoin refusé");
        Self {
            thread,
            handle: Some(handle),
        }
    }

    /// Temps entre l'injection d'un déplacement sur place et son arrivée au hook témoin ; `None`
    /// s'il n'arrive pas avant `limit`. Le curseur est remis à sa position ensuite.
    fn delay(&self, limit: Duration) -> Option<Duration> {
        SEEN.store(false, Ordering::SeqCst);
        let mut cursor = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        // SAFETY: `cursor` est une variable locale valide.
        if unsafe { GetCursorPos(&mut cursor) } == 0 {
            return None;
        }
        // Coordonnées normalisées 0..65 535 du bureau virtuel, arrondies vers le haut pour que
        // Windows retombe sur le même pixel en tronquant.
        // SAFETY: lectures de métriques système.
        let (left, top, width, height) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
                GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
            )
        };
        let normal = |pos: i32, origin: i32, size: i32| {
            let pos = i64::from(pos - origin) * 65_536;
            i32::try_from((pos + i64::from(size) - 1) / i64::from(size)).unwrap_or(0)
        };
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: normal(cursor.x, left, width),
                    dy: normal(cursor.y, top, height),
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        };
        let start = Instant::now();
        // Test seulement : un déplacement sur place, marqué, pour chronométrer les hooks.
        #[allow(clippy::disallowed_methods)]
        // SAFETY: un INPUT valide, taille exacte de la structure.
        let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
        let mut seen = None;
        while sent == 1 && start.elapsed() < limit {
            if SEEN.load(Ordering::SeqCst) {
                seen = Some(start.elapsed());
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        // SAFETY: position lue plus haut, dans le même système de coordonnées.
        unsafe { SetCursorPos(cursor.x, cursor.y) };
        seen
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        // SAFETY: thread vivant jusqu'à ce WM_QUIT ; l'appel échoue proprement sinon.
        unsafe { PostThreadMessageW(self.thread, WM_QUIT, 0, 0) };
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Objet de travail qui tue l'enfant si ce test s'arrête avant lui, même brutalement : un enfant
/// suspendu qui garderait son hook ralentirait la souris.
struct Job(HANDLE);

impl Job {
    fn holding(child: &std::process::Child) -> Self {
        // SAFETY: objet anonyme, attributs par défaut.
        let job = unsafe { CreateJobObjectW(null(), null()) };
        assert!(!job.is_null(), "objet de travail refusé");
        // SAFETY: structure C sans invariant ; zéro est une valeur valide.
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `job` est valide ; `info` est la structure attendue, de la taille donnée.
        let limited = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast::<c_void>(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        // SAFETY: `job` et le handle du processus enfant sont valides.
        let assigned = unsafe { AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) };
        assert!(
            limited != 0 && assigned != 0,
            "enfant hors de l'objet de travail"
        );
        Self(job)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: handle reçu de CreateJobObjectW, fermé une seule fois.
        unsafe { CloseHandle(self.0) };
    }
}

/// Suspend (`true`) ou reprend tous les threads du processus `pid`. Renvoie le nombre de threads.
fn set_suspended(pid: u32, suspended: bool) -> usize {
    // SAFETY: instantané des threads du système, fermé plus bas.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    assert!(
        snapshot != INVALID_HANDLE_VALUE,
        "instantané des threads refusé"
    );
    // SAFETY: structure C sans invariant ; zéro est une valeur valide.
    let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<THREADENTRY32>() as u32;
    let mut count = 0;
    // SAFETY: `snapshot` est valide, `entry` est initialisée avec sa taille.
    let mut more = unsafe { Thread32First(snapshot, &mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == pid {
            // SAFETY: identifiant lu dans l'instantané ; handle fermé aussitôt.
            unsafe {
                let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                if !thread.is_null() {
                    if suspended {
                        SuspendThread(thread);
                    } else {
                        ResumeThread(thread);
                    }
                    CloseHandle(thread);
                    count += 1;
                }
            }
        }
        // SAFETY: idem.
        more = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
    }
    // SAFETY: handle reçu de CreateToolhelp32Snapshot, fermé une seule fois.
    unsafe { CloseHandle(snapshot) };
    count
}

/// Côté enfant : installe le vrai hook, le signale, puis meurt sans rien retirer.
fn child() {
    let input =
        Input::start(&Settings::default(), ScopeRules::default()).expect("hook de l'enfant");
    assert!(!input.health().hook_failed);
    println!("{READY}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    // Ni `stop` ni destructeur : le processus meurt hook installé, comme sur un `panic` en release.
    std::process::abort();
}

#[test]
#[ignore = "gèle la souris une seconde : lancé par la CI avec --ignored"]
fn crashed_process_gives_the_mouse_back() {
    if std::env::var_os(CHILD).is_some() {
        child();
        return;
    }
    let observer = Observer::start();
    let wait = Duration::from_secs(1);
    let Some(alone) = observer.delay(wait) else {
        assert!(
            std::env::var_os("WCL_REQUIRE_INPUT").is_none(),
            "pas d'entrée souris dans cette session (SendInput sans effet)"
        );
        eprintln!("ignoré : pas d'entrée souris dans cette session (SendInput sans effet)");
        return;
    };
    assert!(alone < PROMPT, "hook témoin lent sans enfant : {alone:?}");

    let exe = std::env::current_exe().expect("exécutable du test");
    let mut child = Command::new(exe)
        .args([
            "--exact",
            TEST,
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("processus enfant");
    let _job = Job::holding(&child);
    let stdout = child.stdout.take().expect("sortie de l'enfant");
    let ready = BufReader::new(stdout)
        .lines()
        .map_while(Result::ok)
        .any(|line| line.contains(READY));
    assert!(ready, "l'enfant n'a pas installé son hook");

    // Enfant vivant : son hook répond, la souris ne l'attend pas.
    let served = observer
        .delay(wait)
        .expect("déplacement perdu, enfant vivant");
    assert!(
        served < PROMPT,
        "enfant vivant, déplacement retardé : {served:?}"
    );

    // Enfant suspendu : Windows attend son hook avant de passer au témoin. Le hook de l'enfant est
    // donc bien sur le chemin de la souris.
    let pid = child.id();
    assert!(set_suspended(pid, true) > 0, "aucun thread suspendu");
    let stalled = observer.delay(wait);
    set_suspended(pid, false);
    assert!(
        stalled.is_none_or(|d| d > Duration::from_millis(150)),
        "enfant suspendu, et pourtant aucun retard : {stalled:?}"
    );

    // Plantage : l'enfant meurt d'un abort, hook installé.
    let mut stdin = child.stdin.take().expect("entrée de l'enfant");
    let _ = writeln!(stdin, "plante");
    drop(stdin);
    let status = child.wait().expect("fin de l'enfant");
    assert!(!status.success(), "l'enfant devait planter : {status:?}");

    // Hook libéré : plus aucune attente, comme sans enfant.
    let after = observer
        .delay(wait)
        .expect("déplacement perdu après le plantage");
    assert!(
        after < PROMPT,
        "souris encore retardée après le plantage : {after:?}"
    );
    eprintln!(
        "sans enfant {alone:?}, enfant vivant {served:?}, suspendu {stalled:?}, après plantage {after:?}"
    );
}
