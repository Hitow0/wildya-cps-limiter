//! À propos : version, build, signature de l'exécutable sous Windows, site officiel.
//!
//! La signature est vérifiée par Windows (`WinVerifyTrust`, stratégie Authenticode), hors ligne :
//! pas de contrôle de révocation, aucune requête réseau. Le résultat est calculé une fois, à la
//! première demande, hors du thread principal.

use std::sync::OnceLock;

use crate::contract::{About, Platform};

/// Site officiel.
pub const WEBSITE: &str = "https://www.wildya.fr";
/// Pages des versions : avec le site, les seules adresses que l'application ouvre.
pub const RELEASES: &str = "https://github.com/Hitow0/wildya-cps-limiter/releases/tag/v";

/// Build : version, commit et plateforme (« 0.1.0+3f2a9c1 · Windows x64 »).
fn build() -> String {
    let commit = option_env!("WCL_COMMIT").unwrap_or("local");
    let profile = if cfg!(debug_assertions) {
        " · debug"
    } else {
        ""
    };
    format!(
        "{}+{commit} · {} {}{profile}",
        env!("CARGO_PKG_VERSION"),
        match Platform::CURRENT {
            Platform::Windows => "Windows",
            Platform::Linux => "Linux",
            Platform::MacOs => "macOS",
        },
        if cfg!(target_arch = "x86_64") {
            "x64"
        } else {
            std::env::consts::ARCH
        }
    )
}

/// Version, build et signature, calculés une fois.
pub fn about() -> About {
    static ABOUT: OnceLock<About> = OnceLock::new();
    ABOUT
        .get_or_init(|| {
            let (signature, signer) = std::env::current_exe()
                .map(|exe| imp::verify(&exe))
                .unwrap_or((None, None));
            About {
                version: env!("CARGO_PKG_VERSION").to_owned(),
                build: build(),
                signature,
                signer,
            }
        })
        .clone()
}

/// Ouvre la page d'une version (notes, fichiers) dans le navigateur par défaut. La version vient
/// de l'exécutable ou du manifeste vérifié ; seuls chiffres, lettres, points et tirets passent.
pub fn open_release(version: &str) -> Result<(), String> {
    if version.is_empty()
        || !version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    {
        return Err(format!("Version illisible : {version}"));
    }
    imp::open(&format!("{RELEASES}{version}"))
}

/// Ouvre le site officiel dans le navigateur par défaut.
pub fn open_website() -> Result<(), String> {
    imp::open(WEBSITE)
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Security::Cryptography::{
        CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW,
    };
    use windows_sys::Win32::Security::WinTrust::{
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
        WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE,
        WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvSignerFromChain,
        WTHelperProvDataFromStateData, WinVerifyTrust,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    use crate::contract::SignatureState;

    /// Aucune signature (`TRUST_E_NOSIGNATURE`).
    const TRUST_E_NOSIGNATURE: i32 = 0x800B_0100_u32 as i32;

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn verify(exe: &Path) -> (Option<SignatureState>, Option<String>) {
        let path = wide(exe.as_os_str());
        let mut file = WINTRUST_FILE_INFO {
            cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
            pcwszFilePath: path.as_ptr(),
            hFile: null_mut(),
            pgKnownSubject: null_mut(),
        };
        // SAFETY: structure C sans invariant ; les champs utiles sont remplis ci-dessous.
        let mut data: WINTRUST_DATA = unsafe { std::mem::zeroed() };
        data.cbStruct = size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.fdwRevocationChecks = WTD_REVOKE_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous = WINTRUST_DATA_0 { pFile: &mut file };
        data.dwStateAction = WTD_STATEACTION_VERIFY;
        data.dwProvFlags = WTD_CACHE_ONLY_URL_RETRIEVAL;
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        // SAFETY: `data` et `file` vivent jusqu'à la fermeture de l'état, plus bas.
        let status =
            unsafe { WinVerifyTrust(null_mut(), &mut action, (&raw mut data).cast::<c_void>()) };
        let signer = (status == 0)
            .then(|| signer_name(data.hWVTStateData))
            .flatten();
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        // SAFETY: libère l'état ouvert par l'appel précédent.
        unsafe { WinVerifyTrust(null_mut(), &mut action, (&raw mut data).cast::<c_void>()) };
        let state = match status {
            0 => SignatureState::Signed,
            TRUST_E_NOSIGNATURE => SignatureState::Unsigned,
            _ => SignatureState::Invalid,
        };
        (Some(state), signer)
    }

    /// Nom du signataire, lu dans le certificat de l'état de vérification encore ouvert.
    fn signer_name(state: windows_sys::Win32::Foundation::HANDLE) -> Option<String> {
        // SAFETY: état ouvert par WinVerifyTrust et pas encore fermé ; chaque pointeur est vérifié.
        unsafe {
            let provider = WTHelperProvDataFromStateData(state);
            if provider.is_null() {
                return None;
            }
            let signer = WTHelperGetProvSignerFromChain(provider, 0, 0, 0);
            if signer.is_null() || (*signer).csCertChain == 0 || (*signer).pasCertChain.is_null() {
                return None;
            }
            let cert = (*(*signer).pasCertChain).pCert;
            if cert.is_null() {
                return None;
            }
            let mut buf = [0u16; 256];
            let len = CertGetNameStringW(
                cert,
                CERT_NAME_SIMPLE_DISPLAY_TYPE,
                0,
                null(),
                buf.as_mut_ptr(),
                buf.len() as u32,
            );
            let len = (len as usize).saturating_sub(1);
            (len > 0).then(|| String::from_utf16_lossy(buf.get(..len).unwrap_or_default()))
        }
    }

    pub fn open(url: &str) -> Result<(), String> {
        let verb = wide("open".as_ref());
        let url = wide(url.as_ref());
        // SAFETY: chaînes terminées par un nul ; l'adresse est une constante du programme.
        let result = unsafe {
            ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                url.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
        // ShellExecuteW renvoie une valeur supérieure à 32 en cas de succès.
        if result as usize > 32 {
            Ok(())
        } else {
            Err(format!(
                "Windows n'a pas pu ouvrir le navigateur (code {})",
                result as usize
            ))
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::Path;
    use std::process::Command;

    use crate::contract::SignatureState;

    pub fn verify(_exe: &Path) -> (Option<SignatureState>, Option<String>) {
        (None, None)
    }

    /// `url` est une adresse construite par ce module, passée sans shell.
    pub fn open(url: &str) -> Result<(), String> {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        let mut child = Command::new(opener)
            .arg(url)
            .spawn()
            .map_err(|e| format!("Le navigateur n'a pas pu être ouvert : {e}"))?;
        // Récupère la fin du processus, sans attendre le navigateur.
        std::thread::spawn(move || child.wait());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    use crate::contract::SignatureState;

    #[test]
    fn build_names_version_and_platform() {
        let b = build();
        assert!(
            b.starts_with(&format!("{}+", env!("CARGO_PKG_VERSION"))),
            "{b}"
        );
        assert!(b.contains(" · "), "{b}");
    }

    /// L'exécutable de test n'est pas signé ; un exécutable de Windows l'est.
    #[cfg(windows)]
    #[test]
    fn windows_tells_signed_from_unsigned() {
        let exe = std::env::current_exe().unwrap();
        assert_eq!(imp::verify(&exe).0, Some(SignatureState::Unsigned));
        // Contrôle à la main sur un exécutable à signature intégrée :
        // WCL_SIGNED_EXE=… cargo test -p wcl-desktop windows_tells
        if let Some(path) = std::env::var_os("WCL_SIGNED_EXE") {
            let (state, signer) = imp::verify(std::path::Path::new(&path));
            assert_eq!(state, Some(SignatureState::Signed));
            assert!(signer.is_some_and(|s| !s.is_empty()));
        }
    }
}
