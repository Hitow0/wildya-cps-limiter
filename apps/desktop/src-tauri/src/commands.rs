//! Commandes exposées à l'interface (contrat WCL-012, OVERVIEW.md).
//!
//! Chaque commande est autorisée nommément dans `capabilities/main.json` ; aucune autre ne l'est
//! (manifeste déclaré dans `build.rs`).

use tauri::ipc::Channel;
use tauri::{AppHandle, State};

use crate::contract::{
    AppState, Config, ConfigError, ConfigPatch, HostMessage, Reason, SessionTotals, Status,
    TrialPress,
};
use crate::elevation::{self, RelaunchError};
use crate::host::Host;

/// Liste des commandes, partagée avec `build.rs` par copie : le test ci-dessous vérifie l'accord.
#[cfg(test)]
const NAMES: [&str; 7] = [
    "get_state",
    "set_config",
    "set_enabled",
    "reset_stats",
    "subscribe_snapshots",
    "relaunch_elevated",
    "trial_press",
];

/// Réglages, statut et totaux, pour l'ouverture de la fenêtre.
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

/// Remet les totaux de session à zéro.
#[tauri::command]
pub fn reset_stats(host: State<'_, Host>) -> SessionTotals {
    host.reset_stats()
}

/// Zone d'essai : décide un front avec les réglages en vigueur, hors session.
#[tauri::command]
pub fn trial_press(host: State<'_, Host>, press: TrialPress) -> Option<Reason> {
    host.trial_press(&press)
}

/// Ouvre le canal de l'interface : statut tout de suite, puis instantanés à 30 Hz au plus.
#[tauri::command]
pub fn subscribe_snapshots(host: State<'_, Host>, channel: Channel<HostMessage>) {
    host.subscribe(channel);
}

/// Relance l'application en administrateur, puis quitte celle-ci.
#[tauri::command]
pub fn relaunch_elevated(app: AppHandle, host: State<'_, Host>) -> Result<(), String> {
    if host.state().status.elevated {
        return Err(RelaunchError::AlreadyElevated.to_string());
    }
    elevation::spawn_elevated().map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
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
