//! Autorisation d'accessibilité, exigée par macOS pour supprimer un clic.

use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::string::CFString;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> u8;
}

fn trusted(prompt: bool) -> bool {
    let options = CFDictionary::from_CFType_pairs(&[(
        CFString::from_static_string("AXTrustedCheckOptionPrompt"),
        CFBoolean::from(prompt),
    )]);
    // SAFETY: dictionnaire valide pendant l'appel, que la fonction ne garde pas.
    unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) != 0 }
}

pub(super) fn granted() -> bool {
    trusted(false)
}

/// Inscrit l'application dans la liste et fait ouvrir par macOS la page où l'autoriser.
pub fn request_permission() -> Result<(), String> {
    trusted(true);
    Ok(())
}
