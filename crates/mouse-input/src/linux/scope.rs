//! Fenêtre au premier plan, lue sur le serveur X11 toutes les 100 ms. Sous Wayland, Minecraft passe
//! par XWayland, qui la donne aussi ; une fenêtre purement Wayland y apparaît comme « aucune ».

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, Window as Xid};
use x11rb::rust_connection::RustConnection;

use crate::foreground::{self, Foreground};
use crate::unix::{Window, recognise};

const POLL: Duration = Duration::from_millis(100);
/// Attente avant de se reconnecter au serveur X11.
const RETRY: Duration = Duration::from_secs(2);

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        _NET_ACTIVE_WINDOW,
        _NET_WM_NAME,
        _NET_WM_PID,
        UTF8_STRING,
    }
}

/// Suit le premier plan jusqu'à l'arrêt.
pub(crate) fn follow(stop: &AtomicBool) {
    while !stop.load(Ordering::Relaxed) {
        // Une erreur de connexion n'empêche rien : hors périmètre, la souris n'est pas filtrée.
        let _ = track(stop);
        foreground::publish(Foreground::NONE);
        wait(stop, RETRY);
    }
}

fn wait(stop: &AtomicBool, duration: Duration) {
    let mut left = duration;
    while !left.is_zero() && !stop.load(Ordering::Relaxed) {
        std::thread::sleep(POLL.min(left));
        left = left.saturating_sub(POLL);
    }
}

fn track(stop: &AtomicBool) -> Result<(), Box<dyn std::error::Error>> {
    let (x, screen) = x11rb::connect(None)?;
    let root = x.setup().roots.get(screen).ok_or("aucun écran")?.root;
    let atoms = Atoms::new(&x)?.reply()?;
    let mut last = None;
    while !stop.load(Ordering::Relaxed) {
        let active =
            number(&x, root, atoms._NET_ACTIVE_WINDOW, AtomEnum::WINDOW.into())?.unwrap_or(0);
        // Le titre change en jeu (version, serveur) : relu avec l'identifiant.
        let title = if active == 0 {
            String::new()
        } else {
            gone_is_none(text(&x, active, atoms._NET_WM_NAME, atoms.UTF8_STRING))?
                .unwrap_or_default()
        };
        let seen = (active, title);
        if last.as_ref() != Some(&seen) {
            foreground::publish(if active == 0 {
                Foreground::NONE
            } else {
                describe(&x, &atoms, active, seen.1.clone())?
            });
            last = Some(seen);
        }
        wait(stop, POLL);
    }
    Ok(())
}

fn describe(
    x: &RustConnection,
    atoms: &Atoms,
    window: Xid,
    title: String,
) -> Result<Foreground, ReplyError> {
    let pid = gone_is_none(number(
        x,
        window,
        atoms._NET_WM_PID,
        AtomEnum::CARDINAL.into(),
    ))?
    .unwrap_or(0);
    // Deux chaînes terminées par un zéro : instance puis classe.
    let class = gone_is_none(text(
        x,
        window,
        AtomEnum::WM_CLASS.into(),
        AtomEnum::STRING.into(),
    ))?
    .unwrap_or_default();
    let class = class.split('\0').nth(1).unwrap_or_default().to_owned();
    let title = if title.is_empty() {
        gone_is_none(text(
            x,
            window,
            AtomEnum::WM_NAME.into(),
            AtomEnum::STRING.into(),
        ))?
        .unwrap_or_default()
    } else {
        title
    };
    Ok(recognise(Window {
        pid,
        process: fs::read_link(format!("/proc/{pid}/exe"))
            .ok()
            .and_then(|path| Some(path.file_name()?.to_string_lossy().into_owned()))
            .unwrap_or_default(),
        command: fs::read(format!("/proc/{pid}/cmdline"))
            .map(|raw| String::from_utf8_lossy(&raw).replace('\0', " "))
            .unwrap_or_default(),
        class,
        title,
    }))
}

/// Une fenêtre fermée entre deux lectures n'est pas une panne.
fn gone_is_none<T>(result: Result<Option<T>, ReplyError>) -> Result<Option<T>, ReplyError> {
    match result {
        Err(ReplyError::X11Error(_)) => Ok(None),
        other => other,
    }
}

fn number(
    x: &RustConnection,
    window: Xid,
    property: u32,
    kind: u32,
) -> Result<Option<u32>, ReplyError> {
    let reply = x
        .get_property(false, window, property, kind, 0, 1)?
        .reply()?;
    Ok(reply.value32().and_then(|mut values| values.next()))
}

fn text(
    x: &RustConnection,
    window: Xid,
    property: u32,
    kind: u32,
) -> Result<Option<String>, ReplyError> {
    let reply = x
        .get_property(false, window, property, kind, 0, 256)?
        .reply()?;
    Ok((!reply.value.is_empty()).then(|| String::from_utf8_lossy(&reply.value).into_owned()))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Instant;

    use x11rb::COPY_DEPTH_FROM_PARENT;
    use x11rb::protocol::xproto::{CreateWindowAux, PropMode, WindowClass};
    use x11rb::wrapper::ConnectionExt as _;

    use super::*;
    use crate::foreground::Game;

    /// Une fenêtre nommée comme le jeu devient active, puis se ferme. Demande un serveur X11 sans
    /// gestionnaire de fenêtres (`xvfb-run`, variable `WCL_REQUIRE_X11` en CI) : le test y joue ce
    /// rôle. Ailleurs, il ne vérifie rien.
    #[test]
    fn the_active_window_is_followed() {
        if std::env::var_os("WCL_REQUIRE_X11").is_none() {
            eprintln!("WCL_REQUIRE_X11 absent : rien n'est vérifié");
            return;
        }
        let _guard = crate::test_lock();
        let (x, screen) = x11rb::connect(None).expect("serveur X11");
        let root = x.setup().roots[screen].root;
        let atoms = Atoms::new(&x).expect("atomes").reply().expect("atomes");
        let window = x.generate_id().expect("identifiant");
        x.create_window(
            COPY_DEPTH_FROM_PARENT,
            window,
            root,
            0,
            0,
            10,
            10,
            0,
            WindowClass::INPUT_OUTPUT,
            0,
            &CreateWindowAux::new(),
        )
        .expect("fenêtre");
        let (string, class) = (AtomEnum::STRING, AtomEnum::WM_CLASS);
        x.change_property8(
            PropMode::REPLACE,
            window,
            class,
            string,
            b"jeu\0Minecraft 1.8.9\0",
        )
        .expect("classe");
        let title = |text: &str| {
            x.change_property8(
                PropMode::REPLACE,
                window,
                atoms._NET_WM_NAME,
                atoms.UTF8_STRING,
                text.as_bytes(),
            )
            .expect("titre");
            x.flush().expect("envoi");
        };
        let activate = |id: Xid| {
            x.change_property32(
                PropMode::REPLACE,
                root,
                atoms._NET_ACTIVE_WINDOW,
                AtomEnum::WINDOW,
                &[id],
            )
            .expect("fenêtre active");
            x.flush().expect("envoi");
        };
        let seen = |game: Game, version: Option<&str>| {
            let deadline = Instant::now() + Duration::from_secs(3);
            while Instant::now() < deadline {
                let fg = foreground::current();
                if fg.game == game && fg.version.as_deref() == version {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            false
        };

        let stop = Arc::new(AtomicBool::new(false));
        let thread = std::thread::spawn({
            let stop = stop.clone();
            move || follow(&stop)
        });
        title("Minecraft");
        activate(window);
        assert!(seen(Game::Supported, None), "jeu reconnu");
        title("Minecraft 1.8.9");
        assert!(seen(Game::Supported, Some("1.8.9")), "version relue");
        x.destroy_window(window).expect("fermeture");
        activate(0);
        assert!(seen(Game::None, None), "jeu fermé");
        stop.store(true, Ordering::Relaxed);
        thread.join().expect("fin du suivi");
    }
}
