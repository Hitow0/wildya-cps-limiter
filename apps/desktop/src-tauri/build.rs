fn main() {
    // Seules ces commandes existent pour l'interface ; chacune doit être autorisée dans
    // capabilities/main.json (allow-get-state…). Liste identique à `commands::NAMES`.
    let commands = &[
        "get_state",
        "set_config",
        "set_enabled",
        "reset_stats",
        "subscribe_snapshots",
        "relaunch_elevated",
        "trial_press",
    ];
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(commands));
    if let Err(err) = tauri_build::try_build(attributes) {
        panic!("tauri-build : {err:#}");
    }
}
