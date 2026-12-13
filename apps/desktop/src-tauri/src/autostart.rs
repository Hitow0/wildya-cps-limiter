//! Démarrage avec Windows : une valeur dans la clé Run de l'utilisateur
//! (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), sans droits d'administrateur.
//!
//! La valeur lance l'exécutable courant avec `--autostart` : l'application démarre alors dans la
//! zone de notification, sans fenêtre. Le registre est la seule source de vérité : l'état affiché
//! y est relu à chaque lancement.

use std::path::Path;

/// Argument ajouté par la clé Run.
pub const ARG: &str = "--autostart";
/// Clé lue par Windows à l'ouverture de session.
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Nom de la valeur, tel que le Gestionnaire des tâches l'affiche.
const VALUE: &str = "Wildya CPS Limiter";

/// Vrai si l'application a été lancée par la clé Run.
pub fn launched_by(args: impl IntoIterator<Item = String>) -> bool {
    args.into_iter().any(|a| a == ARG)
}

/// Commande enregistrée pour un exécutable.
fn command(exe: &Path) -> String {
    format!("\"{}\" {ARG}", exe.display())
}

/// Vrai si la valeur existe dans la clé Run.
pub fn is_enabled() -> bool {
    imp::read(RUN, VALUE).is_some()
}

/// Ajoute ou retire la valeur. Le message d'erreur est destiné au joueur.
pub fn set(enabled: bool) -> Result<(), String> {
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        imp::write(RUN, VALUE, &command(&exe))
    } else {
        imp::delete(RUN, VALUE)
    }
}

/// Lit une valeur texte sous `HKCU` (entrée de désinstallation, pour la mise à jour).
pub(crate) fn user_value(path: &str, name: &str) -> Option<String> {
    imp::read(path, name)
}

/// Au lancement : une valeur qui vise un autre exécutable (application déplacée ou mise à jour
/// ailleurs) est réécrite pour l'exécutable courant.
pub fn refresh() {
    let (Some(current), Ok(exe)) = (imp::read(RUN, VALUE), std::env::current_exe()) else {
        return;
    };
    let wanted = command(&exe);
    if current != wanted
        && let Err(err) = imp::write(RUN, VALUE, &wanted)
    {
        eprintln!("démarrage avec Windows : mise à jour impossible : {err}");
    }
}

#[cfg(windows)]
mod imp {
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Clé ouverte, refermée en fin de portée.
    struct Key(HKEY);

    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY: la clé a été ouverte par RegOpenKeyExW ou RegCreateKeyExW et n'est fermée qu'ici.
            unsafe { RegCloseKey(self.0) };
        }
    }

    fn open(path: &str, access: u32) -> Option<Key> {
        let path = wide(path);
        let mut key: HKEY = null_mut();
        // SAFETY: chemin terminé par un nul ; `key` reçoit la clé ouverte.
        let status =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, access, &mut key) };
        (status == ERROR_SUCCESS).then_some(Key(key))
    }

    pub fn read(path: &str, name: &str) -> Option<String> {
        let key = open(path, KEY_QUERY_VALUE)?;
        let name = wide(name);
        let mut kind = 0u32;
        let mut len = 0u32;
        // SAFETY: premier appel sans tampon, pour la taille ; tous les pointeurs sont locaux.
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                name.as_ptr(),
                null_mut(),
                &mut kind,
                null_mut(),
                &mut len,
            )
        };
        if status != ERROR_SUCCESS || kind != REG_SZ {
            return None;
        }
        let mut buf = vec![0u16; (len as usize).div_ceil(2)];
        // SAFETY: tampon de `len` octets au moins, annoncé à l'appel.
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                name.as_ptr(),
                null_mut(),
                &mut kind,
                buf.as_mut_ptr().cast::<u8>(),
                &mut len,
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        buf.truncate((len as usize) / 2);
        while buf.last() == Some(&0) {
            buf.pop();
        }
        Some(String::from_utf16_lossy(&buf))
    }

    pub fn write(path: &str, name: &str, data: &str) -> Result<(), String> {
        let wpath = wide(path);
        let mut key: HKEY = null_mut();
        // SAFETY: chemin terminé par un nul ; `key` reçoit la clé, créée au besoin.
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                wpath.as_ptr(),
                0,
                null_mut(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                null_mut(),
                &mut key,
                null_mut(),
            )
        };
        if status != ERROR_SUCCESS {
            return Err(format!("clé du registre inaccessible (code {status})"));
        }
        let key = Key(key);
        let name = wide(name);
        let data = wide(data);
        let bytes = u32::try_from(data.len() * 2).map_err(|_| "valeur trop longue".to_owned())?;
        // SAFETY: `data` est une chaîne UTF-16 terminée par un nul, de `bytes` octets.
        let status = unsafe {
            RegSetValueExW(
                key.0,
                name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr().cast::<u8>(),
                bytes,
            )
        };
        if status == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("écriture refusée par Windows (code {status})"))
        }
    }

    pub fn delete(path: &str, name: &str) -> Result<(), String> {
        let Some(key) = open(path, KEY_SET_VALUE) else {
            return Ok(());
        };
        let name = wide(name);
        // SAFETY: nom terminé par un nul, clé ouverte en écriture.
        let status = unsafe { RegDeleteValueW(key.0, name.as_ptr()) };
        if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(format!("suppression refusée par Windows (code {status})"))
        }
    }

    /// Efface une clé de test puis ses parents restés vides (une clé non vide n'est pas effacée).
    #[cfg(test)]
    pub fn delete_key(path: &str) {
        use windows_sys::Win32::System::Registry::RegDeleteKeyW;
        let mut path = path.to_owned();
        while path.contains('\\') && path != "Software" {
            let wpath = wide(&path);
            // SAFETY: chemin terminé par un nul ; une clé absente ou non vide renvoie une erreur.
            if unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wpath.as_ptr()) } != ERROR_SUCCESS {
                break;
            }
            path.truncate(path.rfind('\\').unwrap_or(0));
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn read(_path: &str, _name: &str) -> Option<String> {
        None
    }

    pub fn write(_path: &str, _name: &str, _data: &str) -> Result<(), String> {
        Err("Windows uniquement".into())
    }

    pub fn delete(_path: &str, _name: &str) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_quotes_the_path_and_adds_the_argument() {
        let exe = Path::new(r"C:\Program Files\Wildya CPS Limiter\wcl.exe");
        assert_eq!(
            command(exe),
            r#""C:\Program Files\Wildya CPS Limiter\wcl.exe" --autostart"#
        );
        assert!(launched_by(["wcl.exe".into(), ARG.into()]));
        assert!(!launched_by(["wcl.exe".into()]));
    }

    /// Écrit, relit et retire une valeur dans une clé de test, jamais dans la clé Run.
    #[cfg(windows)]
    #[test]
    fn registry_value_round_trip() {
        let path = format!(r"Software\Wildya\CPS Limiter\Test {}", std::process::id());
        assert_eq!(imp::read(&path, VALUE), None);
        imp::write(&path, VALUE, r#""C:\été\wcl.exe" --autostart"#).unwrap();
        assert_eq!(
            imp::read(&path, VALUE).as_deref(),
            Some(r#""C:\été\wcl.exe" --autostart"#)
        );
        imp::delete(&path, VALUE).unwrap();
        assert_eq!(imp::read(&path, VALUE), None);
        // Retirer une valeur absente n'est pas une erreur.
        imp::delete(&path, VALUE).unwrap();
        imp::delete_key(&path);
    }
}
