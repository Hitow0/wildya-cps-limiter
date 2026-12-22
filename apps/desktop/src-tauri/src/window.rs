//! Fenêtre principale : créée à l'ouverture, détruite à la fermeture.
//!
//! Sous Windows, jamais `set_focus` (interdit par `clippy.toml`) : quand Windows refuse le premier
//! plan, tao, la couche fenêtres de Tauri, simule un appui sur Alt avec `SendInput` pour lui forcer
//! la main. L'application ne fabrique aucun événement d'entrée (SECURITY.md) : elle demande le
//! premier plan à Windows, qui peut refuser ; la fenêtre est alors montrée sans le prendre.

use tauri::{AppHandle, Manager, Url, WebviewWindow, WebviewWindowBuilder};

/// Libellé de la fenêtre principale dans `tauri.conf.json`.
pub const MAIN: &str = "main";

/// Montre la fenêtre principale, en la créant depuis la configuration si elle n'existe pas.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        bring_to_front(&window);
        return;
    }

    let Some(config) = app.config().app.windows.iter().find(|w| w.label == MAIN) else {
        eprintln!("fenêtre « {MAIN} » absente de tauri.conf.json");
        return;
    };
    let dev = tauri::is_dev()
        .then(|| app.config().build.dev_url.clone())
        .flatten();
    let built = WebviewWindowBuilder::from_config(app, config)
        .map(|builder| builder.on_navigation(move |url| own_page(url, dev.as_ref())))
        .and_then(|builder| builder.build());
    match built {
        Ok(window) => {
            // Créée cachée (tauri.conf.json) : montrée seulement quand on la demande.
            let _ = window.show();
            bring_to_front(&window);
        }
        Err(err) => eprintln!("impossible de créer la fenêtre : {err}"),
    }
}

/// Demande le premier plan à Windows, sans contournement : un refus est accepté.
#[cfg(windows)]
fn bring_to_front(window: &WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        // SAFETY: handle d'une fenêtre de ce processus, vivante pendant l'appel.
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(hwnd.0) };
    }
}

/// Demande le premier plan. Sous Linux et macOS, tao n'y simule aucune entrée.
#[cfg(not(windows))]
#[allow(clippy::disallowed_methods)]
fn bring_to_front(window: &WebviewWindow) {
    let _ = window.set_focus();
}

/// La fenêtre ne quitte jamais l'interface embarquée : une navigation vers une autre page (lien,
/// script injecté) est refusée. En développement, le serveur Vite est la page de l'application.
fn own_page(url: &Url, dev: Option<&Url>) -> bool {
    let embedded = url.scheme() == "tauri"
        || (url.scheme() == "http" && url.host_str() == Some("tauri.localhost"));
    let dev_server = dev.is_some_and(|dev| {
        url.scheme() == dev.scheme()
            && url.host_str() == dev.host_str()
            && url.port_or_known_default() == dev.port_or_known_default()
    });
    embedded || dev_server
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Url {
        s.parse().unwrap()
    }

    #[test]
    fn navigation_stays_on_the_embedded_interface() {
        assert!(own_page(&url("http://tauri.localhost/"), None));
        assert!(own_page(
            &url("http://tauri.localhost/index.html#clics"),
            None
        ));
        assert!(own_page(&url("tauri://localhost/"), None));
        assert!(!own_page(&url("https://www.wildya.fr/"), None));
        assert!(!own_page(
            &url("http://tauri.localhost.evil.example/"),
            None
        ));
        assert!(!own_page(&url("https://tauri.localhost/"), None));
        assert!(!own_page(&url("http://127.0.0.1:1420/"), None));
        assert!(!own_page(&url("file:///C:/Windows/win.ini"), None));
        let dev = url("http://127.0.0.1:1420");
        assert!(own_page(&url("http://127.0.0.1:1420/"), Some(&dev)));
        assert!(!own_page(&url("http://127.0.0.1:4173/"), Some(&dev)));
        assert!(!own_page(&url("http://localhost:1420/"), Some(&dev)));
    }
}
