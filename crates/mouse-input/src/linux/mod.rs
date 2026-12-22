//! Entrée Linux : chaque souris est lue par evdev et rejouée à l'identique par une souris uinput,
//! sauf les appuis supprimés. Marche sous X11 comme sous Wayland.
//!
//! La souris n'est prise (`EVIOCGRAB`) que lorsque la fenêtre au premier plan est dans le périmètre :
//! le reste du temps, elle parle directement au bureau.

mod mouse;
mod permission;
mod scope;

pub use crate::unix::{Input, Process, clock, self_elevated};
pub use permission::request_permission;
pub(crate) use scope::follow;

use crate::StartError;
use crate::unix::Control;

/// Ouvre les souris et rend la boucle d'écoute.
pub(crate) fn open(virtual_mice: bool) -> Result<impl FnOnce(&Control) + Send, StartError> {
    let mice = mouse::Mice::open(virtual_mice)?;
    Ok(move |control: &Control| mice.run(control))
}
