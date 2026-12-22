//! Event tap : macOS attend la réponse du callback avant de livrer le clic.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use core_foundation::runloop::{CFRunLoop, kCFRunLoopCommonModes, kCFRunLoopDefaultMode};
use core_graphics::event::{
    CGEvent, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType,
    CallbackResult, EventField,
};
use cps_engine::Button;

use super::{clock, permission};
use crate::filter::{self, FAILED, REINSTALLS};
use crate::unix::Control;

/// Borne le délai d'un arrêt et la relecture de l'autorisation.
const TURN: Duration = Duration::from_millis(100);

/// macOS a désactivé le tap (callback jugé trop lent).
static DISABLED: AtomicBool = AtomicBool::new(false);

fn on_event(kind: CGEventType, event: &CGEvent) -> CallbackResult {
    let entry = clock::now_ticks();
    let (button, press) = match kind {
        CGEventType::LeftMouseDown => (Button::Left, true),
        CGEventType::LeftMouseUp => (Button::Left, false),
        CGEventType::RightMouseDown => (Button::Right, true),
        CGEventType::RightMouseUp => (Button::Right, false),
        CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
            DISABLED.store(true, Ordering::Relaxed);
            CFRunLoop::get_current().stop();
            return CallbackResult::Keep;
        }
        _ => return CallbackResult::Keep,
    };
    // Un clic matériel ne vient d'aucun processus.
    let injected = event.get_integer_value_field(EventField::EVENT_SOURCE_UNIX_PROCESS_ID) != 0;
    // SAFETY: le callback est appelé par la boucle du seul thread qui écoute la souris.
    if unsafe { filter::decide(button, press, injected, entry) } {
        CallbackResult::Drop
    } else {
        CallbackResult::Keep
    }
}

/// Boucle du thread, jusqu'à l'arrêt. Autorisation retirée : le tap est rendu aussitôt, car macOS
/// bloquerait la souris, puis repris quand elle revient.
pub(super) fn run(control: &Control) {
    while !control.stop.load(Ordering::Relaxed) {
        let listened = permission::granted() && listen(control);
        FAILED.store(!listened, Ordering::Relaxed);
        std::thread::sleep(TURN);
    }
    FAILED.store(false, Ordering::Relaxed);
}

/// Écoute jusqu'à l'arrêt ou au retrait de l'autorisation. Faux si le tap n'a pas pu être créé.
fn listen(control: &Control) -> bool {
    let Ok(tap) = CGEventTap::new(
        CGEventTapLocation::Session,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        vec![
            CGEventType::LeftMouseDown,
            CGEventType::LeftMouseUp,
            CGEventType::RightMouseDown,
            CGEventType::RightMouseUp,
        ],
        |_, kind, event| on_event(kind, event),
    ) else {
        return false;
    };
    let Ok(source) = tap.mach_port().create_runloop_source(0) else {
        return false;
    };
    // SAFETY: constantes de CoreFoundation, valides pendant toute la vie du processus.
    let (common, default) = unsafe { (kCFRunLoopCommonModes, kCFRunLoopDefaultMode) };
    let run_loop = CFRunLoop::get_current();
    run_loop.add_source(&source, common);
    tap.enable();
    FAILED.store(false, Ordering::Relaxed);
    while !control.stop.load(Ordering::Relaxed) && permission::granted() {
        if control.reset.swap(false, Ordering::Relaxed) {
            // SAFETY: ce thread est celui qui écoute la souris, hors callback.
            unsafe { filter::reset() };
        }
        CFRunLoop::run_in_mode(default, TURN, false);
        if DISABLED.swap(false, Ordering::Relaxed) {
            tap.enable();
            REINSTALLS.fetch_add(1, Ordering::Relaxed);
        }
    }
    run_loop.remove_source(&source, common);
    true
}
