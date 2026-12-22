//! Application au premier plan, relue toutes les 100 ms. Le titre des fenêtres n'est pas lu : macOS
//! demanderait l'enregistrement de l'écran.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use objc2::rc::autoreleasepool;
use objc2_app_kit::NSWorkspace;

use crate::foreground;
use crate::unix::{Window, recognise};

const POLL: Duration = Duration::from_millis(100);

/// Suit le premier plan jusqu'à l'arrêt.
pub(crate) fn follow(stop: &AtomicBool) {
    let mut last = None;
    while !stop.load(Ordering::Relaxed) {
        let pid = autoreleasepool(|_| {
            NSWorkspace::sharedWorkspace()
                .frontmostApplication()
                .map(|app| app.processIdentifier())
        });
        if last != Some(pid) {
            last = Some(pid);
            let pid = pid.unwrap_or(0);
            let (process, command) = arguments(pid).unwrap_or_default();
            foreground::publish(recognise(Window {
                pid: u32::try_from(pid).unwrap_or(0),
                process,
                command,
                ..Window::default()
            }));
        }
        std::thread::sleep(POLL);
    }
}

/// Nom de l'exécutable et ligne de commande d'un processus.
fn arguments(pid: i32) -> Option<(String, String)> {
    let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut raw = vec![0u8; 1 << 20];
    let mut len = raw.len();
    // SAFETY: tampon et longueur locaux et cohérents ; rien n'est écrit dans le noyau.
    let status = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            raw.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return None;
    }
    raw.truncate(len);
    parse(&raw)
}

/// `argc`, chemin de l'exécutable, zéros, puis `argc` arguments. L'environnement, qui suit, est
/// laissé de côté.
fn parse(raw: &[u8]) -> Option<(String, String)> {
    let (count, rest) = raw.split_first_chunk::<4>()?;
    let count = usize::try_from(i32::from_ne_bytes(*count)).ok()?;
    let mut parts = rest.split(|b| *b == 0).filter(|part| !part.is_empty());
    let text = |part: &[u8]| String::from_utf8_lossy(part).into_owned();
    let path = text(parts.next()?);
    let command: Vec<String> = parts.take(count).map(text).collect();
    let process = path.rsplit('/').next().unwrap_or_default().to_owned();
    Some((process, command.join(" ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_are_read_without_the_environment() {
        let mut raw = 2i32.to_ne_bytes().to_vec();
        raw.extend(b"/usr/bin/java\0\0\0java\0--version\0HOME=/x\0");
        assert_eq!(
            parse(&raw),
            Some(("java".to_owned(), "java --version".to_owned()))
        );
        let own = i32::try_from(std::process::id()).expect("pid");
        assert!(arguments(own).is_some_and(|(process, _)| !process.is_empty()));
    }
}
