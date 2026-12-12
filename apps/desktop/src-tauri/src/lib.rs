//! Hôte Tauri 2 de Wildya CPS Limiter.
//!
//! - Une seule instance : une deuxième ouverture remet la fenêtre existante au premier plan
//!   (deux hooks se feraient concurrence).
//! - Fermer la fenêtre la détruit (WebView libérée) ; l'application reste dans la zone de
//!   notification. « Quitter » dans le menu de l'icône arrête tout.
//!
//! Le menu complet de la zone de notification (CPS, mode, activation) arrive avec WCL-029.

mod commands;
pub mod contract;
mod elevation;
mod host;
mod tray;
mod window;

use std::time::Duration;

use tauri::{Manager, RunEvent};

/// Démarre l'application. Ne rend la main qu'à la sortie.
pub fn run() {
    // Relance en administrateur : l'ancienne instance doit être partie avant que le plugin
    // single-instance ne regarde.
    if let Some(pid) = elevation::relaunched_from(std::env::args()) {
        elevation::wait_for_exit(pid, Duration::from_secs(10));
    }

    let app = tauri::Builder::default()
        // Le plugin single-instance doit être enregistré en premier.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        .manage(host::Host::new(elevation::is_elevated()))
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::set_config,
            commands::set_enabled,
            commands::reset_stats,
            commands::subscribe_snapshots,
            commands::relaunch_elevated,
        ])
        .setup(|app| {
            tray::create(app.handle())?;
            host::spawn_pump(app.handle().clone());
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
