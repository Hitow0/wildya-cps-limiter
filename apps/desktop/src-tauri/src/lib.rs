//! Hôte Tauri 2 de Wildya CPS Limiter.
//!
//! - Une seule instance : une deuxième ouverture remet la fenêtre existante au premier plan
//!   (deux limiteurs se feraient concurrence).
//! - Fermer la fenêtre la détruit (WebView libérée) ; l'application reste dans la zone de
//!   notification, sauf si la préférence « Réduire dans la zone de notification » est coupée.
//!   « Quitter » dans le menu de l'icône arrête tout.
//! - La fenêtre est créée cachée et montrée au démarrage, sauf démarrage automatique ou préférence
//!   « Lancer minimisé » : l'application démarre alors dans la zone de notification.

mod about;
mod autostart;
mod commands;
pub mod contract;
mod elevation;
mod host;
mod session;
mod store;
mod tray;
mod update;
mod window;

use std::time::Duration;

use tauri::{Manager, RunEvent};

/// Lit une valeur enregistrée et signale ce qui a été remplacé.
fn load_stored<T: store::Stored>(dir: Option<&std::path::Path>) -> T {
    let Some(dir) = dir else {
        return T::default();
    };
    let loaded = store::load::<T>(dir);
    if loaded.corrupt {
        eprintln!(
            "{}.json illisible, mis de côté : valeurs par défaut",
            T::NAME
        );
    }
    if !loaded.rejected.is_empty() {
        eprintln!(
            "{}.json : champs invalides remplacés : {}",
            T::NAME,
            loaded.rejected.join(", ")
        );
    }
    loaded.value
}

/// Crée l'état de l'hôte : réglages enregistrés, démarrage automatique relu auprès du système.
fn load_host() -> host::Host {
    let dir = store::dir();
    let config = load_stored::<contract::Config>(dir.as_deref());
    let mut preferences = load_stored::<contract::Preferences>(dir.as_deref());
    preferences.autostart = autostart::is_enabled();
    autostart::refresh();
    host::Host::new(config, preferences, dir)
}

/// Linux : la fenêtre passe par X11 (XWayland sous Wayland). Le premier plan est lu sur X11 : une
/// fenêtre Wayland n'y serait pas reconnue, et sa zone d'essai serait filtrée deux fois.
#[cfg(target_os = "linux")]
fn prefer_x11() {
    if std::env::var_os("GDK_BACKEND").is_none() {
        // SAFETY: première instruction du programme, aucun autre thread ne lit l'environnement.
        unsafe { std::env::set_var("GDK_BACKEND", "x11,wayland") };
    }
}

/// Démarre l'application. Ne rend la main qu'à la sortie.
pub fn run() {
    #[cfg(target_os = "linux")]
    prefer_x11();
    // Relance en administrateur : l'ancienne instance doit être partie avant que le plugin
    // single-instance ne regarde.
    let relaunched = elevation::relaunched_from(std::env::args());
    if let Some(pid) = relaunched {
        elevation::wait_for_exit(pid, Duration::from_secs(10));
    }
    let updated = update::take_restart_mark(store::dir().as_deref());
    let host = load_host();
    // Une relance demandée par le joueur montre toujours la fenêtre.
    let hidden = relaunched.is_none()
        && !updated
        && (autostart::launched_by(std::env::args()) || host.preferences().start_minimized);

    let app = tauri::Builder::default()
        // Le plugin single-instance doit être enregistré en premier.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        // Notifications du système, appelées seulement depuis le Rust : aucune permission côté
        // interface (capabilities/main.json).
        .plugin(tauri_plugin_notification::init())
        // Mise à jour signée (WCL-040), pilotée depuis le Rust seulement : aucune permission du
        // plugin côté interface.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(host)
        .manage(update::Updates::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::set_config,
            commands::set_enabled,
            commands::subscribe_snapshots,
            commands::request_permission,
            commands::relaunch_elevated,
            commands::trial_press,
            commands::set_preferences,
            commands::get_about,
            commands::open_website,
            commands::check_update,
            commands::install_update,
            commands::open_release_notes,
        ])
        .setup(move |app| {
            let host = app.state::<host::Host>();
            host.set_enabled(true);
            tray::create(app.handle())?;
            if !hidden {
                window::show_main(app.handle());
            }
            host::spawn_pump(app.handle().clone());
            update::spawn(app.handle().clone());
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

    app.run(|handle, event| match event {
        RunEvent::ExitRequested { code, api, .. } => {
            // `code` est vide quand la dernière fenêtre se ferme : on reste dans la zone de
            // notification. Un `exit(…)` explicite (menu « Quitter ») porte un code.
            if code.is_none() && handle.webview_windows().is_empty() {
                if handle.state::<host::Host>().preferences().close_to_tray {
                    api.prevent_exit();
                    tray::notify_first_close(handle);
                } else {
                    // Fermer la fenêtre quitte : une mise à jour prête s'installe maintenant.
                    update::install_on_quit(handle);
                }
            }
        }
        // Rend la souris avant la fin du processus (le système le ferait aussi).
        RunEvent::Exit => handle.state::<host::Host>().shutdown(),
        // Clic sur l'icône du Dock.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => window::show_main(handle),
        _ => {}
    });
}
