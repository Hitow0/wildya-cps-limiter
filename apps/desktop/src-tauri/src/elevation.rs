//! Droits administrateur : détection et relance élevée.
//!
//! Un hook d'une application non élevée ne reçoit pas les clics destinés à une fenêtre élevée
//! (Minecraft lancé en administrateur). L'interface propose alors de relancer l'application en
//! administrateur ; Windows demande l'accord du joueur (UAC).
//!
//! Instance unique oblige, la nouvelle instance attend la fin de l'ancienne avant de démarrer :
//! elle reçoit le PID de l'ancienne par `--relaunched-from <pid>`.

/// Argument qui porte le PID de l'instance remplacée.
pub const RELAUNCH_ARG: &str = "--relaunched-from";

/// Lit le PID de l'instance remplacée dans les arguments, s'il y en a un.
pub fn relaunched_from(args: impl IntoIterator<Item = String>) -> Option<u32> {
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == RELAUNCH_ARG {
            return args.next().and_then(|pid| pid.parse().ok());
        }
    }
    None
}

/// Échec de la relance, avec un message pour le joueur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelaunchError {
    AlreadyElevated,
    Cancelled,
    Failed(String),
}

impl std::fmt::Display for RelaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyElevated => f.write_str("L'application tourne déjà en administrateur."),
            Self::Cancelled => f.write_str("Relance annulée dans la fenêtre de Windows."),
            Self::Failed(detail) => write!(f, "Relance impossible : {detail}"),
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::{RELAUNCH_ARG, RelaunchError};
    use std::os::windows::ffi::OsStrExt;
    use std::time::Duration;
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };
    use windows_sys::Win32::UI::Shell::{SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// Le processus courant a-t-il un jeton élevé ?
    pub fn is_elevated() -> bool {
        let mut token: HANDLE = std::ptr::null_mut();
        // SAFETY: GetCurrentProcess renvoie un pseudo-handle toujours valide ; `token` est une
        // variable locale valide pour l'écriture.
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut len = 0u32;
        // SAFETY: `token` vient d'être ouvert avec TOKEN_QUERY ; le tampon est une structure
        // TOKEN_ELEVATION locale dont la taille est passée exactement.
        let ok = unsafe {
            GetTokenInformation(
                token,
                TokenElevation,
                (&raw mut elevation).cast(),
                size_of::<TOKEN_ELEVATION>() as u32,
                &mut len,
            )
        };
        // SAFETY: `token` est un handle ouvert par cette fonction et fermé une seule fois.
        unsafe { CloseHandle(token) };
        ok != 0 && elevation.TokenIsElevated != 0
    }

    /// Lance une copie élevée de l'exécutable courant. Rend la main une fois l'accord UAC donné.
    pub fn spawn_elevated() -> Result<(), RelaunchError> {
        let exe = std::env::current_exe().map_err(|e| RelaunchError::Failed(e.to_string()))?;
        let exe = wide(exe.as_os_str());
        let verb = wide("runas".as_ref());
        let params = wide(format!("{RELAUNCH_ARG} {}", std::process::id()).as_ref());
        // SAFETY: SHELLEXECUTEINFOW est une structure C sans invariant ; tout à zéro est valide.
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOASYNC;
        info.lpVerb = verb.as_ptr();
        info.lpFile = exe.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        // SAFETY: `info` est initialisée, les chaînes terminées par zéro vivent jusqu'au retour.
        if unsafe { ShellExecuteExW(&mut info) } != 0 {
            return Ok(());
        }
        // SAFETY: lecture de l'erreur du thread courant, juste après l'appel qui a échoué.
        let err = unsafe { GetLastError() };
        if err == ERROR_CANCELLED {
            Err(RelaunchError::Cancelled)
        } else {
            Err(RelaunchError::Failed(format!("erreur Windows {err}")))
        }
    }

    /// Attend la fin d'un processus, au plus `timeout`. Sans effet si le PID n'existe plus.
    pub fn wait_for_exit(pid: u32, timeout: Duration) {
        // SAFETY: OpenProcess accepte n'importe quel PID et renvoie un handle nul en cas d'échec.
        let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
        if process.is_null() {
            return;
        }
        let ms = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: `process` est un handle valide ouvert avec SYNCHRONIZE, fermé une seule fois.
        unsafe {
            WaitForSingleObject(process, ms);
            CloseHandle(process);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::RelaunchError;
    use std::time::Duration;

    pub fn is_elevated() -> bool {
        false
    }

    pub fn spawn_elevated() -> Result<(), RelaunchError> {
        Err(RelaunchError::Failed("Windows uniquement".into()))
    }

    pub fn wait_for_exit(_pid: u32, _timeout: Duration) {}
}

pub use imp::{is_elevated, spawn_elevated, wait_for_exit};

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn relaunch_pid_is_read_from_args() {
        assert_eq!(relaunched_from(args(&["wcl.exe"])), None);
        assert_eq!(
            relaunched_from(args(&["wcl.exe", RELAUNCH_ARG, "4242"])),
            Some(4242)
        );
        assert_eq!(relaunched_from(args(&["wcl.exe", RELAUNCH_ARG])), None);
        assert_eq!(
            relaunched_from(args(&["wcl.exe", RELAUNCH_ARG, "abc"])),
            None
        );
    }

    #[test]
    fn waiting_for_a_missing_process_returns_at_once() {
        let start = std::time::Instant::now();
        // Les PID Windows sont des multiples de 4 : 3 n'existe jamais.
        wait_for_exit(3, std::time::Duration::from_secs(5));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
    }
}
