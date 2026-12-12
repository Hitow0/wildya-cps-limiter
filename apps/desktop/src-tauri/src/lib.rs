//! Hôte Tauri 2 de Wildya CPS Limiter.
//!
//! - Une seule instance : une deuxième ouverture remet la fenêtre existante au premier plan
//!   (deux hooks se feraient concurrence).
//! - Fermer la fenêtre la détruit (WebView libérée) ; l'application reste dans la zone de
//!   notification. « Quitter » dans le menu de l'icône arrête tout.
//!
//! Le menu complet de la zone de notification (CPS, mode, activation) arrive avec WCL-029.

mod tray;
mod window;

use tauri::{Manager, RunEvent};

/// Démarre l'application. Ne rend la main qu'à la sortie.
pub fn run() {
    let app = tauri::Builder::default()
        // Le plugin single-instance doit être enregistré en premier.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        .setup(|app| {
            tray::create(app.handle())?;
            Ok(())
        })
        .build(tauri::generate_context!());

    let app = match app {
        Ok(app) => app,
        Err(err) => {
            eprintln!("Wildya CPS Limiter n'a pas pu démarrer : {err}");
            std::process::exit(1);
        }
    };

    app.run(|handle, event| {
        if let RunEvent::ExitRequested { code, api, .. } = event {
            // `code` est vide quand la dernière fenêtre se ferme : on reste dans la zone de
            // notification. Un `exit(…)` explicite (menu « Quitter ») porte un code.
            if code.is_none() && handle.webview_windows().is_empty() {
                api.prevent_exit();
            }
        }
    });
}
