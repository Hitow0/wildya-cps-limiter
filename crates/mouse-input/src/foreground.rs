//! Périmètre : la fenêtre au premier plan est-elle un Minecraft à filtrer ? Chaque système la lit à
//! sa façon et la publie ici ; `filter` n'en lit qu'un booléen.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::settings;

/// Ce qu'est la fenêtre au premier plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    /// Pas de Minecraft au premier plan.
    None,
    /// Minecraft filtrable : 1.7.10 et 1.8.9 sous Windows, toute version sous Linux et macOS.
    Supported,
    /// Windows, 1.13 et plus : signalé, jamais filtré.
    Unsupported,
}

/// La fenêtre au premier plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreground {
    /// Nom de l'exécutable, sans chemin ; vide s'il est illisible.
    pub process: String,
    pub game: Game,
    /// Version de Minecraft lue dans le titre de la fenêtre (« 1.8.9 »), si le titre en montre une.
    pub version: Option<String>,
    /// Windows : processus élevé ; `None` si le jeton est illisible, le plus souvent un processus
    /// élevé vu d'un processus non élevé. Toujours `Some(false)` ailleurs.
    pub elevated: Option<bool>,
    /// Vrai si c'est une fenêtre du limiteur lui-même.
    pub own: bool,
    /// Processus de la fenêtre (0 : aucune).
    pub pid: u32,
}

impl Foreground {
    pub(crate) const NONE: Foreground = Foreground {
        process: String::new(),
        game: Game::None,
        version: None,
        elevated: Some(false),
        own: false,
        pid: 0,
    };

    /// Vrai si Windows empêche le hook de voir les clics de cette fenêtre (UIPI) : fenêtre élevée,
    /// ou jeton illisible, alors que le limiteur ne l'est pas.
    pub fn out_of_reach(&self, self_elevated: bool) -> bool {
        !self_elevated && self.elevated != Some(false)
    }
}

/// Première version de Minecraft Java (« 1.x » ou « 1.x.y ») d'un titre de fenêtre. Les numéros
/// qui ne commencent pas par 1 (version d'un launcher, « v2.15.1 ») sont ignorés, comme ceux
/// collés à un autre chiffre ou à un point.
pub fn version_in(title: &str) -> Option<String> {
    let bytes = title.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let starts = bytes.get(i) == Some(&b'1')
            && bytes.get(i + 1) == Some(&b'.')
            && bytes.get(i + 2).is_some_and(u8::is_ascii_digit)
            && (i == 0
                || bytes
                    .get(i - 1)
                    .is_some_and(|b| !b.is_ascii_digit() && *b != b'.'));
        if starts {
            let mut end = i + 2;
            let mut dots = 1;
            while let Some(b) = bytes.get(end) {
                if b.is_ascii_digit() {
                    end += 1;
                } else if *b == b'.'
                    && dots < 2
                    && bytes.get(end + 1).is_some_and(u8::is_ascii_digit)
                {
                    dots += 1;
                    end += 1;
                } else {
                    break;
                }
            }
            return title.get(i..end).map(str::to_owned);
        }
        i += 1;
    }
    None
}

static CURRENT: Mutex<Foreground> = Mutex::new(Foreground::NONE);
/// Incrémenté à chaque changement.
static CHANGES: AtomicU32 = AtomicU32::new(0);
/// Lu par `filter` à chaque appui.
static IN_SCOPE: AtomicBool = AtomicBool::new(false);

fn lock() -> MutexGuard<'static, Foreground> {
    CURRENT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// La fenêtre au premier plan est dans le périmètre.
#[inline]
pub(crate) fn in_scope() -> bool {
    IN_SCOPE.load(Ordering::Relaxed)
}

/// Dernière fenêtre publiée.
pub(crate) fn current() -> Foreground {
    lock().clone()
}

/// Nombre de publications, pour savoir s'il faut relire.
pub(crate) fn changes() -> u32 {
    CHANGES.load(Ordering::Relaxed)
}

/// Publie la fenêtre au premier plan.
pub(crate) fn publish(window: Foreground) {
    *lock() = window;
    CHANGES.fetch_add(1, Ordering::Relaxed);
    refresh();
}

/// Recalcule le périmètre après un changement de réglage ou de premier plan.
///
/// En périmètre global, la fenêtre du limiteur reste dehors : ses boutons répondent toujours, et sa
/// zone d'essai voit chaque appui, puisqu'elle a son propre moteur.
pub(crate) fn refresh() {
    let window = lock();
    let inside = window.game == Game::Supported || (settings::is_global() && !window.own);
    IN_SCOPE.store(inside, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minecraft_version_is_read_from_the_title() {
        assert_eq!(version_in("Minecraft 1.8.9").as_deref(), Some("1.8.9"));
        assert_eq!(version_in("Minecraft 1.7.10").as_deref(), Some("1.7.10"));
        assert_eq!(
            version_in("Lunar Client 1.8.9 (v2.16.0-2412)").as_deref(),
            Some("1.8.9")
        );
        assert_eq!(
            version_in("Badlion Client v3.18.2 (1.8.9)").as_deref(),
            Some("1.8.9")
        );
        assert_eq!(
            version_in("Minecraft* 1.21.4 - Multijoueur").as_deref(),
            Some("1.21.4")
        );
        assert_eq!(version_in("Minecraft 1.8").as_deref(), Some("1.8"));
        assert_eq!(version_in("Minecraft 1.8.9.").as_deref(), Some("1.8.9"));
        assert_eq!(version_in("Lunar Client v2.15.1"), None);
        assert_eq!(version_in("Build 11.8.2"), None);
        assert_eq!(version_in("Minecraft"), None);
        assert_eq!(version_in("1."), None);
        assert_eq!(version_in(""), None);
    }

    #[test]
    fn elevated_window_is_out_of_reach_only_when_not_elevated() {
        let mut w = Foreground::NONE;
        assert!(!w.out_of_reach(false));
        w.elevated = Some(true);
        assert!(w.out_of_reach(false));
        assert!(!w.out_of_reach(true));
        w.elevated = None;
        assert!(w.out_of_reach(false));
    }
}
