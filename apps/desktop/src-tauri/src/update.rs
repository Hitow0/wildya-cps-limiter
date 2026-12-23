//! Mise à jour automatique (WCL-040).
//!
//! Seul appel réseau du limiteur (ADR D10), désactivable dans les préférences : 30 s après le
//! lancement, puis toutes les six heures, il lit `latest.json` sur la dernière release stable de
//! GitHub. Rien n'est envoyé, pas même la version installée : c'est la lecture d'un fichier
//! public. Les préversions ne sont jamais proposées : GitHub ne les sert pas comme « latest ».
//!
//! Une version plus récente est téléchargée en arrière-plan. Le plugin vérifie sa signature
//! minisign avec la clé publique embarquée (`tauri.conf.json`) avant de rendre l'installeur :
//! un fichier modifié ou signé par une autre clé est refusé. L'installation n'a jamais lieu
//! pendant une partie : quand le joueur quitte le limiteur, ou quand il clique « Redémarrer
//! maintenant ». Une copie portable ou un paquet `.deb` n'est pas remplacé en place : le bandeau
//! renvoie vers la page de la version.
//!
//! Avant l'installeur Windows, l'entrée souris est arrêtée (`Host::shutdown`) : le processus se
//! termine sans passer par la sortie normale de Tauri. Sous Linux et macOS, le fichier est remplacé
//! sur place, puis l'application redémarre.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::contract::UpdateInfo;
use crate::host::Host;

/// Délai avant la première vérification : le démarrage du système passe d'abord.
const FIRST_CHECK: Duration = Duration::from_secs(30);
/// Intervalle entre deux vérifications.
const EVERY: Duration = Duration::from_secs(6 * 3600);
/// Marque laissée par « Redémarrer maintenant » dans le dossier des réglages : le limiteur relancé
/// après la mise à jour montre sa fenêtre, même démarré en arrière-plan.
const RESTART_MARK: &str = "update-restart";
/// Au-delà, la marque est celle d'une installation qui n'a pas abouti : elle est ignorée.
const RESTART_MARK_TTL: Duration = Duration::from_secs(10 * 60);

/// Mise à jour téléchargée, signature vérifiée, prête à installer.
struct Ready {
    update: Update,
    bytes: Vec<u8>,
}

/// État partagé, géré par Tauri.
#[derive(Default)]
pub struct Updates {
    ready: Mutex<Option<Ready>>,
    /// Une seule vérification à la fois : le bouton et la vérification de fond se suivent.
    checking: tauri::async_runtime::Mutex<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Vrai si l'exécutable courant est celui que l'installeur a posé : lui seul peut être remplacé
/// par l'installeur suivant. Une copie portable ou un build de développement ne l'est pas.
#[cfg(windows)]
fn installed() -> bool {
    let Some(location) = crate::autostart::user_value(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Wildya CPS Limiter",
        "InstallLocation",
    ) else {
        return false;
    };
    let location = std::path::PathBuf::from(location.trim_matches('"'));
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .zip(std::fs::canonicalize(&location).ok())
        .is_some_and(|(dir, location)| std::fs::canonicalize(dir).ok() == Some(location))
}

/// Seule une AppImage se remplace elle-même ; un paquet `.deb` appartient au système.
#[cfg(target_os = "linux")]
fn installed() -> bool {
    std::env::var_os("APPIMAGE").is_some()
}

/// Vrai pour une application copiée sur le disque, faux depuis l'image `.dmg` ou un build.
#[cfg(target_os = "macos")]
fn installed() -> bool {
    std::env::current_exe().is_ok_and(|exe| replaceable_app(&exe))
}

/// macOS lance une application non déplacée depuis un dossier temporaire (« AppTranslocation »).
#[cfg(any(target_os = "macos", test))]
fn replaceable_app(exe: &Path) -> bool {
    let path = exe.to_string_lossy();
    path.contains(".app/Contents/MacOS/")
        && !path.starts_with("/Volumes/")
        && !path.contains("/AppTranslocation/")
}

/// Cherche une version plus récente et, pour une installation, la télécharge. `None` : à jour.
/// Le message d'erreur est destiné au joueur.
pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let updates = app.state::<Updates>();
    let _one = updates.checking.lock().await;
    if let Some(found) = app.state::<Host>().state().status.update {
        return Ok(Some(found));
    }
    let failed = |err: tauri_plugin_updater::Error| format!("Vérification impossible : {err}");
    let handle = app.clone();
    let updater = app
        .updater_builder()
        .on_before_exit(move || handle.state::<Host>().shutdown())
        .build()
        .map_err(failed)?;
    let Some(update) = updater.check().await.map_err(failed)? else {
        return Ok(None);
    };
    let info = UpdateInfo {
        version: update.version.clone(),
        installable: installed(),
    };
    if info.installable {
        let bytes = update
            .download(|_, _| {}, || {})
            .await
            .map_err(|err| format!("Téléchargement refusé : {err}"))?;
        *lock(&updates.ready) = Some(Ready { update, bytes });
    }
    app.state::<Host>()
        .update_status(|s| s.update = Some(info.clone()));
    Ok(Some(info))
}

/// « Redémarrer maintenant » : installe la mise à jour et relance le limiteur. Le processus se
/// termine ici en cas de succès.
pub fn install_now(app: &AppHandle) -> Result<(), String> {
    let ready = lock(&app.state::<Updates>().ready)
        .take()
        .ok_or_else(|| "Aucune mise à jour prête.".to_owned())?;
    let mark = crate::store::dir().map(|dir| dir.join(RESTART_MARK));
    if let Some(mark) = &mark
        && let Err(err) = std::fs::write(mark, b"")
    {
        // Sans la marque, le limiteur relancé peut rester dans la zone de notification.
        eprintln!("marque de redémarrage non écrite : {err}");
    }
    match ready.update.install(&ready.bytes) {
        // Linux et macOS ; sous Windows, l'installeur a déjà pris la main.
        Ok(()) => {
            app.state::<Host>().shutdown();
            app.restart()
        }
        Err(err) => {
            if let Some(mark) = mark {
                let _ = std::fs::remove_file(mark);
            }
            *lock(&app.state::<Updates>().ready) = Some(ready);
            Err(format!("Installation impossible : {err}"))
        }
    }
}

/// Au lancement : vrai si « Redémarrer maintenant » vient de relancer le limiteur. La marque est
/// retirée dans tous les cas.
pub fn take_restart_mark(dir: Option<&Path>) -> bool {
    let Some(path) = dir.map(|d| d.join(RESTART_MARK)) else {
        return false;
    };
    let Ok(written) = std::fs::metadata(&path).and_then(|m| m.modified()) else {
        return false;
    };
    let _ = std::fs::remove_file(&path);
    recent(written, SystemTime::now())
}

/// Vrai si la marque a moins de dix minutes. Une horloge qui recule la rend caduque.
fn recent(written: SystemTime, now: SystemTime) -> bool {
    now.duration_since(written)
        .is_ok_and(|age| age < RESTART_MARK_TTL)
}

/// Le joueur quitte le limiteur : une mise à jour prête s'installe, sans relancer l'application.
/// Sans mise à jour, ne fait rien. En cas de succès, le processus se termine ici.
pub fn install_on_quit(app: &AppHandle) {
    let Some(ready) = lock(&app.state::<Updates>().ready).take() else {
        return;
    };
    if let Err(err) = ready
        .update
        .restart_after_install(false)
        .install(&ready.bytes)
    {
        eprintln!("mise à jour non installée : {err}");
    }
}

/// Retire les installeurs des mises à jour précédentes. Le plugin les écrit dans un dossier
/// `<application>-<version>-updater-*` du dossier temporaire et l'y laisse (le processus se termine
/// aussitôt l'installeur lancé). Au mieux : un installeur encore ouvert reste, et part la fois
/// suivante.
fn clean_installers(temp: &Path, app_name: &str) {
    let Ok(entries) = std::fs::read_dir(temp) else {
        return;
    };
    let prefix = format!("{app_name}-");
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&prefix)
            && name.contains("-updater-")
            && entry.file_type().is_ok_and(|t| t.is_dir())
        {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Vérification de fond : une première fois après le lancement, puis toutes les six heures, tant
/// que la préférence est active. Les échecs (hors ligne, GitHub injoignable) sont silencieux :
/// la prochaine vérification réessaie. Juste avant la première, les installeurs des mises à jour
/// précédentes sont retirés : l'installeur qui vient de relancer le limiteur s'est terminé.
pub fn spawn(app: AppHandle) {
    let spawned = std::thread::Builder::new()
        .name("wcl-update".into())
        .spawn(move || {
            std::thread::sleep(FIRST_CHECK);
            clean_installers(&std::env::temp_dir(), &app.package_info().name);
            loop {
                if app.state::<Host>().preferences().check_updates
                    && let Err(err) = tauri::async_runtime::block_on(check(&app))
                {
                    eprintln!("{err}");
                }
                std::thread::sleep(EVERY);
            }
        });
    if let Err(err) = spawned {
        eprintln!("vérification des mises à jour impossible : {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_restart_mark_is_read_once() {
        let dir = std::env::temp_dir().join(format!("wcl-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!take_restart_mark(Some(&dir)));
        std::fs::write(dir.join(RESTART_MARK), b"").unwrap();
        assert!(take_restart_mark(Some(&dir)));
        assert!(!dir.join(RESTART_MARK).exists());
        assert!(!take_restart_mark(Some(&dir)));
        assert!(!take_restart_mark(None));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_old_restart_mark_is_ignored() {
        let now = SystemTime::now();
        assert!(recent(now - Duration::from_secs(5), now));
        assert!(!recent(now - RESTART_MARK_TTL, now));
        assert!(!recent(now + Duration::from_secs(5), now));
    }

    #[test]
    fn only_a_copied_app_is_replaced() {
        let app = |dir: &str| {
            let exe = format!("{dir}/Wildya CPS Limiter.app/Contents/MacOS/wcl-desktop");
            replaceable_app(Path::new(&exe))
        };
        assert!(app("/Applications") && app("/Users/a/Applications"));
        assert!(!app("/Volumes/Wildya CPS Limiter"));
        assert!(!app("/private/var/folders/x/AppTranslocation/y/d"));
        assert!(!replaceable_app(Path::new("/src/target/debug/wcl-desktop")));
    }

    #[test]
    fn previous_installers_are_removed() {
        let temp = std::env::temp_dir().join(format!("wcl-update-temp-{}", std::process::id()));
        let old = temp.join("Wildya CPS Limiter-0.1.1-updater-KjJh7J");
        let other_app = temp.join("Autre-0.1.1-updater-a1b2c3");
        let not_updater = temp.join("Wildya CPS Limiter-notes");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("Wildya CPS Limiter_0.1.1_x64-setup.exe"), b"MZ").unwrap();
        std::fs::create_dir_all(&other_app).unwrap();
        std::fs::create_dir_all(&not_updater).unwrap();
        std::fs::write(temp.join("Wildya CPS Limiter-0.1.2-updater-file"), b"").unwrap();
        clean_installers(&temp, "Wildya CPS Limiter");
        assert!(!old.exists());
        assert!(other_app.exists());
        assert!(not_updater.exists());
        assert!(temp.join("Wildya CPS Limiter-0.1.2-updater-file").exists());
        clean_installers(&temp.join("absent"), "Wildya CPS Limiter");
        std::fs::remove_dir_all(&temp).unwrap();
    }
}
