//! Hook `WH_MOUSE_LL` sur un thread dédié.
//!
//! Règles du callback : aucune allocation, aucun verrou, aucune E/S, aucun `panic` possible. Le
//! callback lit des atomiques, appelle le moteur (temps constant, mémoire fixe) et pousse un
//! enregistrement dans une file sans verrou. Le clavier n'est jamais hooké.

use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicPtr, AtomicU32, Ordering};
use std::thread::JoinHandle;

use cps_engine::{Button, Limiter, Reason};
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

use crate::clock;
use crate::latency::Latency;
use crate::ring::{Detail, Kind, Record, Ring};
use crate::settings;

const LLMHF_INJECTED: u32 = 0x1;
const LLMHF_LOWER_IL_INJECTED: u32 = 0x2;
const WM_APP_REINSTALL: u32 = WM_APP + 1;
const WM_APP_RESET: u32 = WM_APP + 2;

/// Au-delà, Windows a pu livrer l'événement sans attendre la décision (environ 310 ms mesurés).
const SLOW_CALLBACK_MS: f64 = 200.0;

/// Vrai si la fenêtre au premier plan est dans le périmètre (écrit par le thread du premier plan).
pub(crate) static IN_SCOPE: AtomicBool = AtomicBool::new(false);
/// Instant QPC du dernier appui vu par le hook, filtré ou non (lu par le chien de garde).
pub(crate) static LAST_PRESS: AtomicI64 = AtomicI64::new(0);
pub(crate) static RING: Ring = Ring::new();
pub(crate) static LATENCY: Latency = Latency::new();
/// Appels de plus de 200 ms : décision possiblement ignorée par Windows.
pub(crate) static SLOW_CALLBACKS: AtomicU32 = AtomicU32::new(0);
pub(crate) static REINSTALLS: AtomicU32 = AtomicU32::new(0);
/// Vrai si la dernière installation ou réinstallation a échoué : la souris n'est plus filtrée.
pub(crate) static FAILED: AtomicBool = AtomicBool::new(false);
pub(crate) static RESETS: AtomicU32 = AtomicU32::new(0);

static HOOK: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static THREAD_ID: AtomicU32 = AtomicU32::new(0);

/// Ce que le hook fait d'un événement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Verdict {
    /// Vrai : l'événement est supprimé. Jamais vrai pour un relâchement.
    pub block: bool,
    /// Enregistré pour les statistiques ; `None` hors périmètre ou bouton non limité.
    pub record: Option<Kind>,
    pub detail: Detail,
}

const PASS: Verdict = Verdict {
    block: false,
    record: None,
    detail: Detail {
        transmitted: 0,
        limit: 0,
        debounce_us: 0,
        cause_us: None,
    },
};

/// Écart en microsecondes, borné ; `None` si la référence n'existe pas encore.
fn micros(ms: f64) -> Option<u32> {
    if ms.is_finite() && ms >= 0.0 {
        // Borné à u32::MAX µs (71 min) : la conversion ne peut pas déborder.
        Some((ms * 1000.0).round().min(f64::from(u32::MAX)) as u32)
    } else {
        None
    }
}

/// Un événement de bouton, avec ce que le callback sait de lui.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Event {
    pub button: Button,
    pub press: bool,
    /// Marqué `LLMHF_INJECTED` ou `LLMHF_LOWER_IL_INJECTED` : simulé par un logiciel.
    pub injected: bool,
    pub t_ms: f64,
    /// Le bouton est limité dans les réglages.
    pub limited: bool,
    /// La fenêtre au premier plan est dans le périmètre.
    pub in_scope: bool,
}

/// Ce qui décide d'un événement de bouton : le moteur, par bouton.
#[derive(Debug)]
pub(crate) struct Core {
    limiter: Limiter,
}

impl Core {
    pub(crate) const fn new() -> Self {
        Self {
            limiter: Limiter::new(),
        }
    }

    /// Décision pour un événement d'un bouton gauche ou droit, dans cet ordre :
    /// bouton non limité ou hors périmètre, transmis tel quel ; injecté par un logiciel, transmis
    /// et signalé ; sinon décision du moteur. Un relâchement n'est jamais supprimé.
    pub(crate) fn on_event(&mut self, event: Event, engine: &cps_engine::Settings) -> Verdict {
        let Event {
            button,
            press,
            injected,
            t_ms,
            limited,
            in_scope,
        } = event;
        if !limited || !in_scope {
            return PASS;
        }
        if injected {
            return Verdict {
                record: Some(Kind::Injected),
                ..PASS
            };
        }
        let edge = self.limiter.last_edge(button);
        let pass = self.limiter.last_pass(button);
        let reason = if press {
            self.limiter.on_press(button, t_ms, engine)
        } else {
            self.limiter.on_release(button, t_ms, engine)
        };
        let cause_us = match reason {
            Reason::Bounce => micros(t_ms - edge),
            Reason::SameTick => micros(t_ms - pass),
            _ => None,
        };
        let limit = engine.limit.clamp(1, cps_engine::MAX_LIMIT);
        let debounce = engine.debounce_ms.clamp(0.0, cps_engine::MAX_DEBOUNCE_MS);
        Verdict {
            block: press && reason.is_blocked(),
            record: Some(Kind::Decided(reason)),
            detail: Detail {
                transmitted: u8::try_from(self.limiter.transmitted(button, t_ms))
                    .unwrap_or(u8::MAX),
                limit: u8::try_from(limit).unwrap_or(u8::MAX),
                // Au plus 10 000 µs : tient dans un u16.
                debounce_us: (debounce * 1000.0).round() as u16,
                cause_us,
            },
        }
    }

    pub(crate) fn reset(&mut self) {
        self.limiter.reset();
    }
}

struct CoreCell(UnsafeCell<Core>);

// SAFETY: le moteur n'est lu et écrit que par le thread du hook, dans le callback et dans les
// messages de ce thread (remise à zéro), jamais en même temps : Windows appelle le callback depuis
// la boucle de messages de ce thread. Les tests y accèdent sous `crate::test_lock`, sans hook installé.
unsafe impl Sync for CoreCell {}

static CORE: CoreCell = CoreCell(UnsafeCell::new(Core::new()));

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

/// Tout le travail du callback, sauf l'appel à `CallNextHookEx`. Vrai : supprimer l'événement.
///
/// # Safety
///
/// À appeler depuis le thread du hook uniquement, ou, en test, sans hook installé et sous
/// `crate::test_lock` : la fonction modifie l'état du moteur sans verrou.
#[inline]
pub(crate) unsafe fn handle(message: u32, flags: u32, entry: i64) -> bool {
    let Some((button, press)) = classify(message) else {
        return false;
    };
    if press {
        LAST_PRESS.store(entry, Ordering::Relaxed);
    }
    let (engine, left, right) = settings::load();
    let limited = match button {
        Button::Left => left,
        Button::Right => right,
    };
    let injected = flags & (LLMHF_INJECTED | LLMHF_LOWER_IL_INJECTED) != 0;
    // SAFETY: seul ce thread touche au moteur (contrat de la fonction).
    let core = unsafe { &mut *CORE.0.get() };
    let event = Event {
        button,
        press,
        injected,
        t_ms: clock::to_ms(entry),
        limited,
        in_scope: IN_SCOPE.load(Ordering::Relaxed),
    };
    let verdict = core.on_event(event, &engine);
    if let Some(kind) = verdict.record {
        let spent = clock::elapsed_ns(entry, clock::now_ticks());
        RING.push(Record {
            ticks: entry,
            callback_ns: u32::try_from(spent).unwrap_or(u32::MAX),
            button,
            press,
            kind,
            detail: verdict.detail,
        });
        LATENCY.add(spent);
        if spent as f64 >= SLOW_CALLBACK_MS * 1e6 {
            SLOW_CALLBACKS.fetch_add(1, Ordering::Relaxed);
        }
    }
    verdict.block
}

unsafe extern "system" fn ll_mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let entry = clock::now_ticks();
    if code >= 0 && lparam != 0 {
        // SAFETY: pour WH_MOUSE_LL avec code >= 0, lParam pointe vers un MSLLHOOKSTRUCT valide
        // pendant l'appel.
        let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
        // Les messages souris tiennent sur 32 bits ; un message plus grand n'est pas un clic.
        let message = u32::try_from(wparam).unwrap_or(0);
        // SAFETY: Windows appelle ce callback sur le thread du hook.
        if unsafe { handle(message, info.flags, entry) } {
            return 1;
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
                        unsafe { (*CORE.0.get()).reset() };
                        RESETS.fetch_add(1, Ordering::Relaxed);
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

/// Remet le moteur à zéro sans hook installé (avant un démarrage, ou en test).
///
/// # Safety
///
/// Aucun thread de hook ne doit tourner.
pub(crate) unsafe fn reset_idle() {
    // SAFETY: aucun autre thread ne touche au moteur (contrat de la fonction).
    unsafe { (*CORE.0.get()).reset() };
}

#[cfg(test)]
mod tests {
    use super::*;
    use cps_engine::{Mode, Smoothing};

    fn ev(
        button: Button,
        press: bool,
        injected: bool,
        t_ms: f64,
        limited: bool,
        in_scope: bool,
    ) -> Event {
        Event {
            button,
            press,
            injected,
            t_ms,
            limited,
            in_scope,
        }
    }

    fn smart(limit: u32) -> cps_engine::Settings {
        cps_engine::Settings {
            mode: Mode::Smart,
            limit,
            smoothing: Smoothing::Off,
            debounce_ms: 0.0,
        }
    }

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

    #[test]
    fn out_of_scope_or_not_limited_passes_untouched() {
        let mut core = Core::new();
        let s = smart(1);
        for t in 0..10 {
            let t = f64::from(t);
            assert_eq!(
                core.on_event(ev(Button::Left, true, false, t, true, false), &s),
                PASS
            );
            assert_eq!(
                core.on_event(ev(Button::Right, true, false, t, false, true), &s),
                PASS
            );
        }
        // Rien n'a été compté : le premier appui dans le périmètre passe.
        let v = core.on_event(ev(Button::Left, true, false, 20.0, true, true), &s);
        assert_eq!(v.record, Some(Kind::Decided(Reason::Passed)));
    }

    #[test]
    fn injected_clicks_pass_without_counting() {
        let mut core = Core::new();
        let s = smart(1);
        for t in 0..50 {
            let v = core.on_event(ev(Button::Left, true, true, f64::from(t), true, true), &s);
            assert_eq!(
                v,
                Verdict {
                    record: Some(Kind::Injected),
                    ..PASS
                }
            );
        }
        let v = core.on_event(ev(Button::Left, true, false, 60.0, true, true), &s);
        assert_eq!(v.record, Some(Kind::Decided(Reason::Passed)));
    }

    #[test]
    fn releases_are_never_blocked_and_presses_are_decided() {
        let mut core = Core::new();
        let s = smart(1);
        let first = core.on_event(ev(Button::Left, true, false, 0.0, true, true), &s);
        assert!(!first.block);
        let second = core.on_event(ev(Button::Left, true, false, 100.0, true, true), &s);
        assert!(second.block);
        assert_eq!(second.record, Some(Kind::Decided(Reason::Limit)));
        assert_eq!(
            second.detail,
            Detail {
                transmitted: 1,
                limit: 1,
                debounce_us: 0,
                cause_us: None
            }
        );
        let release = core.on_event(ev(Button::Left, false, false, 110.0, true, true), &s);
        assert!(!release.block);
        assert_eq!(release.record, Some(Kind::Decided(Reason::Released)));
        core.reset();
        let after_reset = core.on_event(ev(Button::Left, true, false, 120.0, true, true), &s);
        assert!(!after_reset.block);
    }

    #[test]
    fn detail_explains_bounces_and_same_ticks() {
        let mut core = Core::new();
        let mut s = smart(18);
        s.debounce_ms = 4.0;
        // 15 appuis espacés de 60 ms, chacun relâché 30 ms plus tard.
        for i in 0..15 {
            let t = f64::from(i) * 60.0;
            let v = core.on_event(ev(Button::Left, true, false, t, true, true), &s);
            assert_eq!(v.record, Some(Kind::Decided(Reason::Passed)), "appui {i}");
            core.on_event(ev(Button::Left, false, false, t + 30.0, true, true), &s);
        }
        // Relâchement à 870 ms : un appui 2,5 ms plus tard est un rebond, mesuré depuis ce front.
        let bounce = core.on_event(ev(Button::Left, true, false, 872.5, true, true), &s);
        assert_eq!(bounce.record, Some(Kind::Decided(Reason::Bounce)));
        assert_eq!(bounce.detail.cause_us, Some(2500));
        assert_eq!(bounce.detail.debounce_us, 4000);
        assert_eq!(bounce.detail.limit, 18);
        // Lissage standard, 15 transmis (seuil N − 3 atteint), dernier à 840 ms : un appui à
        // 850 ms tombe 10 ms après lui, donc dans le même tick.
        let mut core = Core::new();
        let mut s = smart(18);
        s.smoothing = Smoothing::Standard;
        for i in 0..15 {
            let t = f64::from(i) * 60.0;
            core.on_event(ev(Button::Left, true, false, t, true, true), &s);
        }
        let tick = core.on_event(ev(Button::Left, true, false, 850.0, true, true), &s);
        assert_eq!(tick.record, Some(Kind::Decided(Reason::SameTick)));
        assert_eq!(tick.detail.cause_us, Some(10_000));
        assert_eq!(tick.detail.transmitted, 15);
    }

    #[test]
    fn handle_reads_published_settings_and_records() {
        let _guard = crate::test_lock();
        // SAFETY: aucun hook installé pendant les tests unitaires, accès sous test_lock.
        unsafe { reset_idle() };
        settings::publish(&crate::Settings {
            engine: smart(1),
            ..crate::Settings::default()
        });
        IN_SCOPE.store(true, Ordering::Relaxed);
        let mut out = Vec::new();
        RING.drain(&mut out);
        out.clear();
        let f = clock::frequency();
        // SAFETY: idem.
        let (a, b, c, d) = unsafe {
            (
                handle(WM_LBUTTONDOWN, 0, 0),
                handle(WM_LBUTTONDOWN, 0, f / 10),
                handle(WM_LBUTTONUP, 0, f / 5),
                handle(WM_RBUTTONDOWN, 0, f / 4),
            )
        };
        assert_eq!((a, b, c, d), (false, true, false, false));
        RING.drain(&mut out);
        let kinds: Vec<Kind> = out.iter().map(|r| r.kind).collect();
        assert_eq!(
            kinds,
            [
                Kind::Decided(Reason::Passed),
                Kind::Decided(Reason::Limit),
                Kind::Decided(Reason::Released)
            ]
        );
        assert_eq!(LAST_PRESS.load(Ordering::Relaxed), f / 4);
        IN_SCOPE.store(false, Ordering::Relaxed);
        settings::publish(&crate::Settings::default());
        // SAFETY: idem.
        unsafe { reset_idle() };
    }

    /// WCL-031 : un réglage publié vaut dès l'appui suivant, sans remise à zéro du moteur.
    #[test]
    fn a_new_setting_applies_to_the_very_next_press() {
        let _guard = crate::test_lock();
        // SAFETY: aucun hook installé pendant les tests unitaires, accès sous test_lock.
        unsafe { reset_idle() };
        IN_SCOPE.store(true, Ordering::Relaxed);
        let f = clock::frequency();
        let press = |t: i64| {
            // SAFETY: idem.
            let blocked = unsafe { handle(WM_LBUTTONDOWN, 0, t) };
            // SAFETY: idem.
            unsafe { handle(WM_LBUTTONUP, 0, t + f / 100) };
            blocked
        };
        settings::publish(&crate::Settings {
            engine: smart(1),
            ..crate::Settings::default()
        });
        assert!(!press(0), "premier appui transmis");
        assert!(
            press(f / 10),
            "limite 1 : le deuxième appui de la seconde est bloqué"
        );
        settings::publish(&crate::Settings {
            engine: smart(20),
            ..crate::Settings::default()
        });
        assert!(!press(f / 5), "limite 20 : l'appui suivant passe");
        settings::publish(&crate::Settings {
            engine: cps_engine::Settings {
                mode: Mode::NoDebounce,
                ..smart(1)
            },
            ..crate::Settings::default()
        });
        assert!(!press(f * 3 / 10), "No Debounce : rien n'est bloqué");
        settings::publish(&crate::Settings {
            left: false,
            engine: smart(1),
            ..crate::Settings::default()
        });
        assert!(!press(f * 2 / 5), "clic gauche non limité : transmis");
        let mut out = Vec::new();
        RING.drain(&mut out);
        IN_SCOPE.store(false, Ordering::Relaxed);
        settings::publish(&crate::Settings::default());
        // SAFETY: idem.
        unsafe { reset_idle() };
    }

    /// WCL-034 (T3) : coût de la décision sur 100 000 appuis et 100 000 relâchements d'un
    /// butterfly autour de 25 CPS, limite 18, lissage Standard. Mesuré autour de `handle`, la
    /// fonction que le callback appelle, avec l'horloge QPC.
    /// `cargo test --release -p win-input --lib decision_cost -- --ignored --nocapture`
    #[test]
    #[ignore = "mesure de performance, à lancer en release avec --ignored"]
    fn decision_cost() {
        let _guard = crate::test_lock();
        // SAFETY: aucun hook installé pendant les tests unitaires, accès sous test_lock.
        unsafe { reset_idle() };
        settings::publish(&crate::Settings {
            engine: cps_engine::Settings {
                mode: Mode::Smart,
                limit: 18,
                smoothing: Smoothing::Standard,
                debounce_ms: 0.0,
            },
            ..crate::Settings::default()
        });
        IN_SCOPE.store(true, Ordering::Relaxed);
        let mut out = Vec::with_capacity(crate::ring::CAPACITY);
        let mut costs: Vec<u64> = Vec::with_capacity(200_000);
        let (mut t_ms, mut seed, mut blocked) = (0.0_f64, 12_345_u32, 0_u32);
        for i in 0..100_000 {
            // Écarts pseudo-aléatoires de 25 à 55 ms : 25 CPS en moyenne, rafales comprises.
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            t_ms += 25.0 + f64::from(seed >> 24) / 255.0 * 30.0;
            for (message, at) in [(WM_LBUTTONDOWN, t_ms), (WM_LBUTTONUP, t_ms + 8.0)] {
                let entry = clock::ms_to_ticks(at);
                let start = clock::now_ticks();
                // SAFETY: idem.
                let block = unsafe { handle(message, 0, entry) };
                costs.push(clock::elapsed_ns(start, clock::now_ticks()));
                blocked += u32::from(std::hint::black_box(block));
            }
            if i % 4096 == 0 {
                RING.drain(&mut out);
                out.clear();
            }
        }
        RING.drain(&mut out);
        IN_SCOPE.store(false, Ordering::Relaxed);
        settings::publish(&crate::Settings::default());
        // SAFETY: idem.
        unsafe { reset_idle() };

        costs.sort_unstable();
        let at = |q: f64| costs[((costs.len() - 1) as f64 * q) as usize];
        let over = costs.iter().filter(|&&ns| ns > 1_000_000).count();
        let resolution = 1e9 / clock::frequency() as f64;
        eprintln!(
            "{} appels, {blocked} appuis bloqués ; p50 {} ns, p90 {} ns, p99 {} ns, p99,9 {} ns, max {} ns, \
             au-delà de 1 ms : {over} (résolution QPC {resolution:.0} ns)",
            costs.len(),
            at(0.5),
            at(0.9),
            at(0.99),
            at(0.999),
            at(1.0),
        );
        assert!(blocked > 0, "le butterfly doit dépasser la limite");
        assert!(at(0.99) < 1_000_000, "p99 au-delà de 1 ms");
    }

    #[test]
    fn callback_never_allocates() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{WM_MOUSEMOVE, WM_MOUSEWHEEL};
        let _guard = crate::test_lock();
        // SAFETY: aucun hook installé pendant les tests unitaires, accès sous test_lock.
        unsafe { reset_idle() };
        settings::publish(&crate::Settings {
            engine: cps_engine::Settings {
                mode: Mode::Smart,
                limit: 12,
                smoothing: Smoothing::Strong,
                debounce_ms: 4.0,
            },
            left: true,
            right: true,
            scope: crate::Scope::Global,
        });
        IN_SCOPE.store(true, Ordering::Relaxed);
        let f = clock::frequency();
        let messages = [
            WM_LBUTTONDOWN,
            WM_MOUSEMOVE,
            WM_LBUTTONUP,
            WM_RBUTTONDOWN,
            WM_MOUSEWHEEL,
            WM_RBUTTONUP,
        ];
        // Premier passage hors mesure : rien n'est paresseux dans le callback, mais l'horloge met
        // sa fréquence en cache au premier appel.
        // SAFETY: idem.
        unsafe { handle(WM_LBUTTONDOWN, 0, 0) };
        let mut out = Vec::with_capacity(crate::ring::CAPACITY);
        RING.drain(&mut out);
        let before = crate::alloc_count::count();
        let mut t = f;
        for i in 0..6000i64 {
            let message = messages[(i % 6) as usize];
            let flags = if i % 97 == 0 { LLMHF_INJECTED } else { 0 };
            // Un événement toutes les 1 à 19 ms : rebonds, limite, lissage, injectés.
            t += f / 1000 * (1 + i % 19);
            // SAFETY: idem.
            unsafe { handle(message, flags, t) };
        }
        let after = crate::alloc_count::count();
        assert_eq!(after - before, 0, "le callback a alloué");
        RING.drain(&mut out);
        assert!(out.len() > 3000);
        assert!(
            out.iter()
                .any(|r| matches!(r.kind, Kind::Decided(reason) if reason.is_blocked()))
        );
        assert!(out.iter().any(|r| r.kind == Kind::Injected));
        IN_SCOPE.store(false, Ordering::Relaxed);
        settings::publish(&crate::Settings::default());
        // SAFETY: idem.
        unsafe { reset_idle() };
    }
}
