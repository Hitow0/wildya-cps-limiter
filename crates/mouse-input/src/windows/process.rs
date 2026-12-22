//! Processus suivi pour savoir s'il tourne encore. Lecture seule : ouvert avec
//! `PROCESS_QUERY_LIMITED_INFORMATION`, que Windows accorde aussi sur un processus élevé, et lu
//! par `GetExitCodeProcess`. Le handle gardé ouvert empêche qu'un autre processus reprenne le même
//! identifiant et passe pour lui.

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, STILL_ACTIVE};
use windows_sys::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Un processus d'un autre programme, suivi jusqu'à sa fin.
#[derive(Debug)]
pub struct Process {
    handle: HANDLE,
    pid: u32,
}

// SAFETY: un handle de processus est un objet noyau utilisable depuis n'importe quel thread ;
// `Process` n'en fait qu'une lecture et le ferme une seule fois, dans `drop`.
unsafe impl Send for Process {}

impl Process {
    /// Ouvre le processus `pid` ; `None` s'il n'existe plus ou si Windows refuse.
    pub fn open(pid: u32) -> Option<Self> {
        if pid == 0 {
            return None;
        }
        // SAFETY: renvoie null en cas d'échec, sans autre effet.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        (!handle.is_null()).then_some(Self { handle, pid })
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Vrai tant que le processus n'est pas terminé.
    pub fn alive(&self) -> bool {
        let mut code = 0u32;
        // SAFETY: `handle` est ouvert avec un droit de lecture suffisant ; `code` est local.
        let read = unsafe { GetExitCodeProcess(self.handle, &mut code) };
        read != 0 && code == STILL_ACTIVE as u32
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: `handle` vient d'OpenProcess et n'est fermé qu'ici.
        unsafe { CloseHandle(self.handle) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_process_is_alive_and_an_ended_one_is_not() {
        let own = Process::open(std::process::id()).expect("ce processus");
        assert!(own.alive());

        let mut child = std::process::Command::new("cmd")
            .args(["/C", "exit 0"])
            .spawn()
            .expect("cmd");
        // `child` garde son propre handle : le processus reste ouvrable même s'il a déjà fini.
        let watched = Process::open(child.id()).expect("cmd ouvert");
        assert_eq!(watched.pid(), child.id());
        child.wait().expect("fin de cmd");
        assert!(!watched.alive());
        assert!(Process::open(0).is_none());
    }
}
