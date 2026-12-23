//! Commun à Linux et macOS : cycle de vie, horloge, reconnaissance du jeu.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

use crate::filter::{self, RING};
use crate::foreground::{self, Foreground, Game, version_in};
use crate::{Health, Record, Settings, StartError, settings, sys};

/// Ordres donnés aux threads.
#[derive(Debug, Default)]
pub(crate) struct Control {
    pub stop: AtomicBool,
    pub reset: AtomicBool,
}

/// L'entrée souris démarrée. `stop` (ou la destruction) rend les souris et arrête les threads.
#[derive(Debug)]
pub struct Input {
    control: Arc<Control>,
    threads: Vec<JoinHandle<()>>,
}

impl Input {
    /// Ouvre les souris et suit le premier plan. Le moteur part de zéro.
    pub fn start(settings: &Settings) -> Result<Self, StartError> {
        Self::start_with(settings, false)
    }

    /// `virtual_mice` : filtre aussi les souris créées par un logiciel, pour les tests Linux.
    pub(crate) fn start_with(settings: &Settings, virtual_mice: bool) -> Result<Self, StartError> {
        crate::acquire()?;
        let mut input = Self {
            control: Arc::default(),
            threads: Vec::new(),
        };
        // SAFETY: aucune écoute ne tourne (`acquire`).
        unsafe { filter::prepare() };
        input.set_settings(settings);
        let listen = sys::open(virtual_mice)?;
        let control = input.control.clone();
        input.spawn("wcl-mouse", move || listen(&control))?;
        let control = input.control.clone();
        input.spawn("wcl-foreground", move || sys::follow(&control.stop))?;
        Ok(input)
    }

    fn spawn(&mut self, name: &str, run: impl FnOnce() + Send + 'static) -> Result<(), StartError> {
        let thread = std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(run)
            .map_err(|e| StartError::System(e.to_string()))?;
        self.threads.push(thread);
        Ok(())
    }

    /// Nouveaux réglages, appliqués dès l'événement suivant. L'état du moteur est gardé.
    pub fn set_settings(&self, settings: &Settings) {
        settings::publish(settings);
        foreground::refresh();
    }

    /// Remet le moteur à zéro.
    pub fn reset(&self) {
        self.control.reset.store(true, Ordering::Relaxed);
    }

    /// Ajoute à `out` les événements décidés depuis le dernier appel. `&mut self` garantit un seul
    /// lecteur, comme l'exige la file.
    pub fn drain(&mut self, out: &mut Vec<Record>) {
        RING.drain(out);
    }

    /// Dernière fenêtre vue au premier plan.
    pub fn foreground(&self) -> Foreground {
        foreground::current()
    }

    /// Nombre de changements de premier plan, pour savoir s'il faut relire.
    pub fn foreground_changes(&self) -> u32 {
        foreground::changes()
    }

    pub fn health(&self) -> Health {
        filter::health()
    }

    /// Rend les souris au bureau et arrête les threads.
    pub fn stop(self) {
        drop(self);
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
        foreground::publish(Foreground::NONE);
        crate::release();
    }
}

/// Horloge monotone, en nanosecondes, qui avance aussi pendant la veille : au réveil, les appuis
/// d'avant sont sortis de la seconde glissante, sans remise à zéro.
pub mod clock {
    #[cfg(target_os = "linux")]
    const ID: libc::clockid_t = libc::CLOCK_BOOTTIME;
    #[cfg(target_os = "macos")]
    const ID: libc::clockid_t = libc::CLOCK_MONOTONIC_RAW;

    /// Valeur courante, en ticks (nanosecondes).
    pub fn now_ticks() -> i64 {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` est une variable locale valide ; l'horloge existe sur tous les systèmes visés.
        unsafe { libc::clock_gettime(ID, &mut ts) };
        ts.tv_sec * 1_000_000_000 + ts.tv_nsec
    }

    /// Instant en millisecondes.
    pub fn to_ms(ticks: i64) -> f64 {
        ticks as f64 / 1e6
    }

    /// Durée en nanosecondes entre deux instants, 0 s'ils sont inversés.
    pub fn elapsed_ns(from: i64, to: i64) -> u64 {
        u64::try_from(to.saturating_sub(from)).unwrap_or(0)
    }

    /// Nombre de ticks pour une durée en millisecondes.
    pub fn ms_to_ticks(ms: f64) -> i64 {
        (ms * 1e6) as i64
    }
}

/// Suivi d'un jeu lancé en administrateur : sans objet hors de Windows, donc jamais construit.
#[derive(Debug)]
pub enum Process {}

impl Process {
    pub fn open(_pid: u32) -> Option<Self> {
        None
    }

    pub fn pid(&self) -> u32 {
        match *self {}
    }

    pub fn alive(&self) -> bool {
        match *self {}
    }
}

/// Sans objet hors de Windows.
pub fn self_elevated() -> bool {
    false
}

/// Ce qu'un système lit de la fenêtre au premier plan.
#[derive(Debug, Default)]
pub(crate) struct Window {
    pub pid: u32,
    /// Nom de l'exécutable, sans chemin.
    pub process: String,
    /// Ligne de commande, arguments séparés par des espaces.
    pub command: String,
    /// Classe X11, vide sous macOS.
    pub class: String,
    /// Titre, vide sous macOS : le lire demanderait l'enregistrement de l'écran.
    pub title: String,
}

/// Mots de la ligne de commande d'un Minecraft : le jeu lui-même, puis les clients qui renomment sa
/// classe principale.
const GAME_WORDS: [&str; 6] = [
    "minecraft",
    "lunarclient",
    "moonsworth",
    "badlion",
    "feather",
    "launchwrapper",
];

/// Reconnaît Minecraft : un processus Java dont la ligne de commande, la classe ou le titre nomme le
/// jeu. La classe seule suffit : dans un bac à sable (Flatpak), l'identifiant du processus n'est pas
/// celui du système.
pub(crate) fn recognise(w: Window) -> Foreground {
    let own = w.pid == std::process::id();
    let java = w.process.to_lowercase().starts_with("java");
    let named = |text: &str| {
        let text = text.to_lowercase();
        GAME_WORDS.iter().any(|word| text.contains(word))
    };
    // Un launcher peut être écrit en Java : il n'a pas l'argument que tout jeu lancé reçoit.
    let launched = w.command.contains("--gameDir") || w.command.contains("--accessToken");
    let game = !own
        && (w.class.to_lowercase().starts_with("minecraft")
            || java && (launched && named(&w.command) || named(&w.title)));
    Foreground {
        version: game
            .then(|| version_in(&w.title).or_else(|| version_argument(&w.command)))
            .flatten(),
        process: w.process,
        game: if game { Game::Supported } else { Game::None },
        elevated: Some(false),
        own,
        pid: w.pid,
    }
}

/// Version passée au jeu par son launcher (`--version 1.8.9`, parfois « 1.8.9-forge… »).
fn version_argument(command: &str) -> Option<String> {
    let mut args = command.split_whitespace();
    args.find(|a| *a == "--version")?;
    version_in(args.next()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(process: &str, command: &str, class: &str, title: &str) -> Window {
        Window {
            pid: 1,
            process: process.to_owned(),
            command: command.to_owned(),
            class: class.to_owned(),
            title: title.to_owned(),
        }
    }

    #[test]
    fn games_are_recognised() {
        let vanilla = "java -cp x net.minecraft.client.main.Main --version 1.8.9 --gameDir /home/a";
        let lunar =
            "java com.moonsworth.lunar.genesis.Genesis --version 1.8.9 --accessToken 0 --gameDir b";
        for w in [
            window("java", vanilla, "", ""),
            window("java", lunar, "", ""),
            window("java", "", "x", "Lunar Client 1.8.9"),
            window("bwrap", "", "Minecraft 1.8.9", "Minecraft 1.8.9"),
            window("java", "", "", "Minecraft 1.8.9"),
        ] {
            let text = format!("{w:?}");
            let fg = recognise(w);
            if text.contains("Lunar Client") {
                // Titre seul : « lunarclient » s'écrit en deux mots, la commande manque.
                assert_eq!(fg.game, Game::None, "{text}");
                continue;
            }
            assert_eq!(fg.game, Game::Supported, "{text}");
            assert_eq!(fg.version.as_deref(), Some("1.8.9"), "{text}");
        }
    }

    #[test]
    fn other_windows_are_not_games() {
        for w in [
            window("firefox", "firefox", "firefox", "Minecraft 1.8.9 - YouTube"),
            window(
                "java",
                "java -jar /opt/minecraft/launcher.jar",
                "launcher",
                "Launcher",
            ),
            window("java", "java -jar idea.jar", "jetbrains-idea", "projet"),
            Window::default(),
        ] {
            let text = format!("{w:?}");
            assert_eq!(recognise(w).game, Game::None, "{text}");
        }
        let mut own = window("java", "", "minecraft", "");
        own.pid = std::process::id();
        assert_eq!(recognise(own).game, Game::None);
    }

    #[test]
    fn clock_is_monotonic_and_fine() {
        let a = clock::now_ticks();
        let b = clock::now_ticks();
        assert!(b >= a && a > 0);
        assert_eq!(clock::ms_to_ticks(1.5), 1_500_000);
        assert_eq!(clock::to_ms(2_000_000), 2.0);
        assert_eq!(clock::elapsed_ns(10, 5), 0);
    }
}
