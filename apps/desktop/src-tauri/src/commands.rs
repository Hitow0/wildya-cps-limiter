//! Commandes exposées à l'interface (contrat WCL-012, OVERVIEW.md).
//!
//! Chaque commande est autorisée nommément dans `capabilities/main.json` ; aucune autre ne l'est
//! (manifeste déclaré dans `build.rs`).

use tauri::ipc::Channel;
use tauri::{AppHandle, State};

use crate::contract::{
    About, AppState, Config, ConfigError, ConfigPatch, HostMessage, Preferences, PreferencesPatch,
    Reason, Status, TrialPress, UpdateInfo,
};
use crate::elevation::{self, RelaunchError};
use crate::host::Host;

/// Liste des commandes, partagée avec `build.rs` par copie : le test ci-dessous vérifie l'accord.
#[cfg(test)]
const NAMES: [&str; 13] = [
    "get_state",
    "set_config",
    "set_enabled",
    "subscribe_snapshots",
    "request_permission",
    "relaunch_elevated",
    "trial_press",
    "set_preferences",
    "get_about",
    "open_website",
    "check_update",
    "install_update",
    "open_release_notes",
];

/// Réglages et statut, pour l'ouverture de la fenêtre.
#[tauri::command]
pub fn get_state(host: State<'_, Host>) -> AppState {
    host.state()
}

/// Valide chaque champ côté Rust, puis publie les réglages. Refus : le champ et un message.
#[tauri::command]
pub fn set_config(host: State<'_, Host>, patch: ConfigPatch) -> Result<Config, ConfigError> {
    host.set_config(&patch)
}

/// Active ou coupe le limiteur.
#[tauri::command]
pub fn set_enabled(host: State<'_, Host>, enabled: bool) -> Status {
    host.set_enabled(enabled)
}

/// Linux et macOS : demande au système l'autorisation de filtrer la souris, puis démarre.
/// Asynchrone : sous Linux, elle attend le mot de passe administrateur.
#[tauri::command]
pub async fn request_permission(host: State<'_, Host>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(mouse_input::request_permission)
        .await
        .map_err(|e| e.to_string())??;
    host.set_enabled(true);
    Ok(())
}

/// Applique les préférences ; le démarrage automatique est inscrit auprès du système.
#[tauri::command]
pub fn set_preferences(
    host: State<'_, Host>,
    patch: PreferencesPatch,
) -> Result<Preferences, ConfigError> {
    host.set_preferences(&patch)
}

/// Version, build et signature. Asynchrone : la première vérification lit tout l'exécutable.
#[tauri::command]
pub async fn get_about() -> About {
    crate::about::about()
}

/// Ouvre le site officiel ; aucune autre adresse ne peut être ouverte.
#[tauri::command]
pub fn open_website() -> Result<(), String> {
    crate::about::open_website()
}

/// Zone d'essai : décide un front avec les réglages en vigueur, hors de la souris filtrée.
#[tauri::command]
pub fn trial_press(host: State<'_, Host>, press: TrialPress) -> Option<Reason> {
    host.trial_press(&press)
}

/// Ouvre le canal de l'interface : statut tout de suite, puis instantanés à 30 Hz au plus.
#[tauri::command]
pub fn subscribe_snapshots(host: State<'_, Host>, channel: Channel<HostMessage>) {
    host.subscribe(channel);
}

/// Windows : relance l'application en administrateur, puis quitte celle-ci.
#[tauri::command]
pub fn relaunch_elevated(app: AppHandle) -> Result<(), String> {
    if mouse_input::self_elevated() {
        return Err(RelaunchError::AlreadyElevated.to_string());
    }
    elevation::spawn_elevated().map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
}

/// Cherche une version plus récente et, pour une installation, la télécharge. `None` : à jour.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    crate::update::check(&app).await
}

/// « Redémarrer maintenant » : installe la mise à jour prête ; le limiteur se relance.
#[tauri::command]
pub fn install_update(app: AppHandle) -> Result<(), String> {
    crate::update::install_now(&app)
}

/// Ouvre la page de la version installée, ou de la version trouvée si `next`.
#[tauri::command]
pub fn open_release_notes(host: State<'_, Host>, next: bool) -> Result<(), String> {
    let version = if next {
        host.state()
            .status
            .update
            .map(|u| u.version)
            .ok_or_else(|| "Aucune nouvelle version trouvée.".to_owned())?
    } else {
        env!("CARGO_PKG_VERSION").to_owned()
    };
    crate::about::open_release(&version)
}

#[cfg(test)]
mod tests {
    use super::NAMES;

    #[test]
    fn build_manifest_and_capability_list_the_same_commands() {
        let build = include_str!("../build.rs");
        let capability = include_str!("../capabilities/main.json");
        for name in NAMES {
            assert!(
                build.contains(&format!("\"{name}\"")),
                "{name} absent de build.rs"
            );
            let permission = format!("\"allow-{}\"", name.replace('_', "-"));
            assert!(
                capability.contains(&permission),
                "{permission} absente de la capacité"
            );
        }
    }
}
