//! Accès à la souris : une règle udev l'accorde à l'utilisateur assis devant l'ordinateur.
//!
//! Le paquet `.deb` l'installe ; pour l'AppImage, `request_permission` l'installe après le mot de
//! passe administrateur demandé par le système (`pkexec`). L'application, elle, n'est jamais root.

use std::process::Command;

const RULE: &str = include_str!("../../linux/70-wildya-cps-limiter.rules");

/// `$1` : la règle. Relit les règles et les applique sans redémarrer.
const INSTALL: &str = r#"set -e
printf '%s' "$1" > /etc/udev/rules.d/70-wildya-cps-limiter.rules
chmod 644 /etc/udev/rules.d/70-wildya-cps-limiter.rules
modprobe uinput || true
udevadm control --reload
udevadm trigger --action=change --subsystem-match=input --subsystem-match=misc
udevadm settle --timeout=5 || true
"#;

/// Installe la règle udev. Bloque jusqu'à la réponse de l'utilisateur.
pub fn request_permission() -> Result<(), String> {
    let status = Command::new("pkexec")
        .args(["/bin/sh", "-c", INSTALL, "sh", RULE])
        .status()
        .map_err(|e| format!("pkexec est introuvable ({e}) : voir le guide d'installation"))?;
    match status.code() {
        Some(0) => Ok(()),
        // 126 : fenêtre fermée. 127 : mot de passe refusé.
        Some(126 | 127) => Err("autorisation refusée".to_owned()),
        _ => Err(format!(
            "la règle udev n'a pas pu être installée ({status})"
        )),
    }
}
