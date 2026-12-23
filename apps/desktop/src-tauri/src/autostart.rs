//! Démarrage automatique avec la session, sans droits d'administrateur :
//!
//! - Windows : une valeur dans la clé Run de l'utilisateur ;
//! - Linux : un fichier `.desktop` dans `~/.config/autostart` ;
//! - macOS : un agent dans `~/Library/LaunchAgents`.
//!
//! L'entrée lance l'exécutable courant avec `--autostart` : l'application démarre alors dans la
//! zone de notification, sans fenêtre. Le système est la seule source de vérité : l'état affiché y
//! est relu à chaque lancement.

use std::path::{Path, PathBuf};

/// Argument ajouté par le démarrage automatique.
pub const ARG: &str = "--autostart";
/// Nom de l'entrée, tel que le système l'affiche.
#[cfg(not(target_os = "macos"))]
const NAME: &str = "Wildya CPS Limiter";

/// Vrai si l'application a été lancée par le démarrage automatique.
pub fn launched_by(args: impl IntoIterator<Item = String>) -> bool {
    args.into_iter().any(|a| a == ARG)
}

/// Fichier à lancer. Une AppImage s'exécute depuis un montage temporaire : son vrai chemin est
/// dans `APPIMAGE`.
fn executable() -> std::io::Result<PathBuf> {
    match std::env::var_os("APPIMAGE") {
        Some(image) if cfg!(target_os = "linux") => Ok(PathBuf::from(image)),
        _ => std::env::current_exe(),
    }
}

/// Vrai si l'entrée existe.
pub fn is_enabled() -> bool {
    imp::read().is_some()
}

/// Ajoute ou retire l'entrée. Le message d'erreur est destiné au joueur.
pub fn set(enabled: bool) -> Result<(), String> {
    if enabled {
        let exe = executable().map_err(|e| e.to_string())?;
        imp::write(&imp::entry(&exe))
    } else {
        imp::delete()
    }
}

/// Au lancement : une entrée qui vise un autre exécutable (application déplacée ou mise à jour
/// ailleurs) est réécrite pour l'exécutable courant.
pub fn refresh() {
    let (Some(current), Ok(exe)) = (imp::read(), executable()) else {
        return;
    };
    let wanted = imp::entry(&exe);
    if current != wanted
        && let Err(err) = imp::write(&wanted)
    {
        eprintln!("démarrage automatique : mise à jour impossible : {err}");
    }
}

#[cfg(windows)]
pub(crate) use registry::read as user_value;

#[cfg(windows)]
mod imp {
    use super::{ARG, NAME, Path, registry};

    /// Clé lue par Windows à l'ouverture de session.
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    pub fn entry(exe: &Path) -> String {
        format!("\"{}\" {ARG}", exe.display())
    }

    pub fn read() -> Option<String> {
        registry::read(RUN, NAME)
    }

    pub fn write(entry: &str) -> Result<(), String> {
        registry::write(RUN, NAME, entry)
    }

    pub fn delete() -> Result<(), String> {
        registry::delete(RUN, NAME)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{ARG, Path, PathBuf};

    #[cfg(target_os = "linux")]
    fn file() -> Option<PathBuf> {
        Some(crate::store::xdg_config()?.join("autostart/wildya-cps-limiter.desktop"))
    }

    #[cfg(target_os = "macos")]
    fn file() -> Option<PathBuf> {
        Some(crate::store::home()?.join("Library/LaunchAgents/net.wildya.cpslimiter.plist"))
    }

    /// Fichier `.desktop`. Dans `Exec`, le chemin est entre guillemets ; `\`, `"`, `` ` `` et `$` y
    /// sont échappés, puis chaque `\` doublé (règle des chaînes), et `%` doublé.
    #[cfg(target_os = "linux")]
    pub fn entry(exe: &Path) -> String {
        let mut path = String::new();
        for c in exe.to_string_lossy().chars() {
            match c {
                '\\' => path.push_str(r"\\\\"),
                '"' | '`' | '$' => {
                    path.push_str(r"\\");
                    path.push(c);
                }
                '%' => path.push_str("%%"),
                _ => path.push(c),
            }
        }
        format!(
            "[Desktop Entry]\nType=Application\nName={}\nExec=\"{path}\" {ARG}\nTerminal=false\n",
            super::NAME
        )
    }

    #[cfg(target_os = "macos")]
    pub fn entry(exe: &Path) -> String {
        let path = exe
            .to_string_lossy()
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>net.wildya.cpslimiter</string>
  <key>ProgramArguments</key>
  <array>
    <string>{path}</string>
    <string>{ARG}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#
        )
    }

    pub fn read() -> Option<String> {
        std::fs::read_to_string(file()?).ok()
    }

    pub fn write(entry: &str) -> Result<(), String> {
        let file = file().ok_or("dossier de l'utilisateur introuvable")?;
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(file, entry).map_err(|e| e.to_string())
    }

    pub fn delete() -> Result<(), String> {
        let file = file().ok_or("dossier de l'utilisateur introuvable")?;
        match std::fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
}

/// Valeurs texte sous `HKCU`.
#[cfg(windows)]
mod registry {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_argument_is_recognised() {
        assert!(launched_by(["wcl".into(), ARG.into()]));
        assert!(!launched_by(["wcl".into()]));
    }

    #[cfg(windows)]
    #[test]
    fn entry_quotes_the_path_and_adds_the_argument() {
        let exe = Path::new(r"C:\Program Files\Wildya CPS Limiter\wcl.exe");
        assert_eq!(
            imp::entry(exe),
            r#""C:\Program Files\Wildya CPS Limiter\wcl.exe" --autostart"#
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn entry_escapes_the_path() {
        let entry = imp::entry(Path::new(r#"/home/é a/50% "$x".AppImage"#));
        assert!(
            entry.contains(r#"Exec="/home/é a/50%% \\"\\$x\\".AppImage" --autostart"#),
            "{entry}"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn entry_escapes_the_path() {
        let entry = imp::entry(Path::new("/Applications/A & B.app/x"));
        assert!(entry.contains("<string>/Applications/A &amp; B.app/x</string>"));
    }

    /// Écrit, relit et retire une valeur dans une clé de test, jamais dans la clé Run.
    #[cfg(windows)]
    #[test]
    fn registry_value_round_trip() {
        let path = format!(r"Software\Wildya\CPS Limiter\Test {}", std::process::id());
        assert_eq!(registry::read(&path, NAME), None);
        registry::write(&path, NAME, r#""C:\été\wcl.exe" --autostart"#).unwrap();
        assert_eq!(
            registry::read(&path, NAME).as_deref(),
            Some(r#""C:\été\wcl.exe" --autostart"#)
        );
        registry::delete(&path, NAME).unwrap();
        assert_eq!(registry::read(&path, NAME), None);
        // Retirer une valeur absente n'est pas une erreur.
        registry::delete(&path, NAME).unwrap();
        registry::delete_key(&path);
    }
}
