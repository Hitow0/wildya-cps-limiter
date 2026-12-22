//! Entrée macOS : event tap de session sur les boutons gauche et droit, autorisée par l'utilisateur
//! dans Réglages Système → Confidentialité et sécurité → Accessibilité. Le clavier n'est pas demandé
//! au tap.

mod permission;
mod scope;
mod tap;

pub use crate::unix::{Input, Process, clock, self_elevated};
pub use permission::request_permission;
pub(crate) use scope::follow;

use crate::StartError;
use crate::unix::Control;

/// Vérifie l'autorisation et rend la boucle d'écoute. L'argument ne sert que sous Linux.
pub(crate) fn open(_virtual_mice: bool) -> Result<impl FnOnce(&Control) + Send, StartError> {
    if !permission::granted() {
        return Err(StartError::Permission);
    }
    Ok(tap::run)
}
