//! Fenêtre principale : recréée à la demande, détruite à la fermeture.

use tauri::{AppHandle, Manager, WebviewWindowBuilder};

/// Libellé de la fenêtre principale dans `tauri.conf.json`.
pub const MAIN: &str = "main";

/// Montre la fenêtre principale, en la recréant depuis la configuration si elle a été fermée.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    let Some(config) = app.config().app.windows.iter().find(|w| w.label == MAIN) else {
        eprintln!("fenêtre « {MAIN} » absente de tauri.conf.json");
        return;
    };
    match WebviewWindowBuilder::from_config(app, config).and_then(|b| b.build()) {
        Ok(window) => {
            // Créée cachée (tauri.conf.json) : montrée seulement quand on la demande.
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(err) => eprintln!("impossible de recréer la fenêtre : {err}"),
    }
}
