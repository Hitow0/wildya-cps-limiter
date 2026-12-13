//! Hôte Tauri 2 de Wildya CPS Limiter.
//!
//! - Une seule instance : une deuxième ouverture remet la fenêtre existante au premier plan
//!   (deux hooks se feraient concurrence).
//! - Fermer la fenêtre la détruit (WebView libérée) ; l'application reste dans la zone de
//!   notification, sauf si la préférence « Réduire dans la zone de notification » est coupée.
//!   « Quitter » dans le menu de l'icône arrête tout.
//! - La fenêtre est créée cachée et montrée au démarrage, sauf lancement par la clé Run ou
//!   préférence « Lancer minimisé » : l'application démarre alors dans la zone de notification.
//!
//! Le menu complet de la zone de notification (CPS, mode, activation) arrive avec WCL-029.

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

/// Réglages du démarrage : ceux enregistrés, avec le mode, la limite et le périmètre par défaut
/// des préférences. Une relance en administrateur continue la session : elle reprend tels quels
/// les réglages enregistrés juste avant (`Host::save_config`). Avec les défauts, la limite
/// revenait à 18 au milieu d'une partie (trouvé en jeu, WCL-035).
pub(crate) fn startup_config(
    preferences: &contract::Preferences,
    saved: contract::Config,
    relaunched: bool,
) -> contract::Config {
    if relaunched {
        saved
    } else {
        preferences.launch_config(&saved)
    }
}

/// Crée l'état de l'hôte : réglages du démarrage ; démarrage avec Windows relu dans le registre.
fn load_host(relaunched: bool) -> host::Host {
    let dir = store::dir();
    let saved = load_stored::<contract::Config>(dir.as_deref());
    let mut preferences = load_stored::<contract::Preferences>(dir.as_deref());
    preferences.autostart = autostart::is_enabled();
    autostart::refresh();
    let config = startup_config(&preferences, saved, relaunched);
    host::Host::new(elevation::is_elevated(), config, dir).with_preferences(preferences)
}

/// Démarre l'application. Ne rend la main qu'à la sortie.
pub fn run() {
    // Relance en administrateur : l'ancienne instance doit être partie avant que le plugin
    // single-instance ne regarde.
    let relaunched = elevation::relaunched_from(std::env::args());
    if let Some(pid) = relaunched {
        elevation::wait_for_exit(pid, Duration::from_secs(10));
    }
    // « Redémarrer maintenant » après une mise à jour continue la session, comme une relance.
    let updated = update::take_restart_mark(store::dir().as_deref());
    let host = load_host(relaunched.is_some() || updated);
    // Une relance en administrateur montre toujours la fenêtre : le joueur vient de la demander.
    let hidden = relaunched.is_none()
        && !updated
        && (autostart::launched_by(std::env::args()) || host.preferences().start_minimized);

    let app = tauri::Builder::default()
        // Le plugin single-instance doit être enregistré en premier.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        // Notifications Windows, appelées seulement depuis le Rust : aucune permission côté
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
            commands::reset_stats,
            commands::subscribe_snapshots,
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
            host.set_enabled(host.preferences().filter_on_launch);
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
        // Retire le hook avant la fin du processus (Windows le ferait aussi, à la fin du thread).
        RunEvent::Exit => handle.state::<host::Host>().shutdown(),
        _ => {}
    });
}
