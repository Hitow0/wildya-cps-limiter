fn main() {
    // Commit affiché dans « À propos » ; absent hors d'un dépôt Git.
    println!("cargo:rerun-if-changed=../../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../../.git/refs/heads");
    if let Ok(out) = std::process::Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .output()
        && out.status.success()
    {
        let commit = String::from_utf8_lossy(&out.stdout);
        println!("cargo:rustc-env=WCL_COMMIT={}", commit.trim());
    }
    // Seules ces commandes existent pour l'interface ; chacune doit être autorisée dans
    // capabilities/main.json (allow-get-state…). Liste identique à `commands::NAMES`.
    let commands = &[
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
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(commands));
    if let Err(err) = tauri_build::try_build(attributes) {
        panic!("tauri-build : {err:#}");
    }
}
