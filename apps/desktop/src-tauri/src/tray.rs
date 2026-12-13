//! Zone de notification : icône selon l'état, infobulle avec l'état et les CPS, menu natif.
//!
//! Le limiteur continue fenêtre fermée et se pilote d'ici : activer ou couper, changer de mode,
//! rouvrir la fenêtre, quitter (ce qui retire le hook). Quatre fois par seconde, l'état de l'hôte
//! est relu et l'icône, l'infobulle ou le menu ne sont touchés que s'ils ont changé.
//!
//! Tout se fait sur le thread principal. Tauri n'y modifie le menu et l'icône que là : appelé
//! d'ailleurs, un setter y renvoie le travail et attend. Le thread de rafraîchissement le faisait en
//! tenant le verrou `shown` ; un clic dans le menu, traité sur le thread principal, rafraîchit aussi
//! et voulait ce verrou : chacun attendait l'autre, l'application ne répondait plus. Le thread
//! `wcl-tray` ne fait donc que poster le rafraîchissement, sans jamais attendre.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{
    AppHandle, Manager, Wry,
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

use crate::contract::{Config, ConfigPatch, Cps, EngineState, MinecraftState, Mode, Status};
use crate::host::Host;
use crate::window;

const ID: &str = "main";
const OPEN: &str = "open";
const ENABLED: &str = "enabled";
const SMART: &str = "mode-smart";
const NO_DEBOUNCE: &str = "mode-no-debounce";
const QUIT: &str = "quit";
const APP: &str = "Wildya CPS Limiter";

/// Relecture de l'état : quatre fois par seconde suffisent pour la pastille de limitation.
const REFRESH: Duration = Duration::from_millis(250);

/// Écart minimal entre deux notifications Windows du même genre : un jeu qui rame peut faire
/// retirer le hook plusieurs fois de suite.
const NOTICE_GAP: Duration = Duration::from_secs(60);

/// Notification Windows d'un changement d'état système (WCL-030).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// Windows a retiré le hook et l'hôte l'a réinstallé.
    HookRestored,
    /// Le filtrage s'est arrêté : relance impossible.
    FilteringStopped,
}

impl Notice {
    fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::HookRestored => (
                "Écoute souris rétablie",
                "Windows avait coupé l'écoute de la souris. Elle est relancée ; entre-temps, \
                 quelques clics ont pu passer sans filtre.",
            ),
            Self::FilteringStopped => (
                "Filtrage arrêté",
                "Windows a coupé l'écoute de la souris et la relance a échoué. Tes clics ne sont \
                 plus filtrés : ouvre le limiteur pour relancer.",
            ),
        }
    }

    fn slot(self) -> usize {
        match self {
            Self::HookRestored => 0,
            Self::FilteringStopped => 1,
        }
    }
}

/// Notification à montrer après un changement de statut, s'il y en a une.
pub fn notice(prev: &Status, next: &Status) -> Option<Notice> {
    if next.engine == EngineState::Error && prev.engine != EngineState::Error {
        return Some(Notice::FilteringStopped);
    }
    (next.hook_restores > prev.hook_restores).then_some(Notice::HookRestored)
}

/// Les cinq icônes de la maquette (docs/images/zone-de-notification.png).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Sous la limite, rien à bloquer.
    Active,
    /// Des clics sont bloqués en ce moment : pastille rouge.
    Limiting,
    /// Aucun filtrage : hexagone orange.
    NoDebounce,
    /// Minecraft absent du premier plan, démarrage ou écoute en cours de rétablissement.
    Idle,
    /// Limiteur coupé ou en erreur : la souris n'est pas filtrée.
    Off,
}

impl Look {
    fn image(self) -> Image<'static> {
        match self {
            Self::Active => tauri::include_image!("icons/tray/active.png"),
            Self::Limiting => tauri::include_image!("icons/tray/limiting.png"),
            Self::NoDebounce => tauri::include_image!("icons/tray/no-debounce.png"),
            Self::Idle => tauri::include_image!("icons/tray/idle.png"),
            Self::Off => tauri::include_image!("icons/tray/off.png"),
        }
    }
}

/// Ce que montrent l'icône et le menu, calculé depuis l'état de l'hôte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub look: Look,
    pub tooltip: String,
    /// Première ligne du menu, grisée.
    pub cps_line: String,
    pub enabled: bool,
    pub mode: Mode,
    pub limit: u8,
}

/// Même règle que la phase de l'interface (`phaseOf`, derive.ts).
pub fn view(status: &Status, config: &Config, cps: &Cps) -> View {
    let (look, line) = match status.engine {
        EngineState::Stopped => (
            Look::Off,
            "Désactivé · la souris n'est pas filtrée".to_owned(),
        ),
        EngineState::Error => (Look::Off, "Erreur · la souris n'est pas filtrée".to_owned()),
        EngineState::Starting => (Look::Idle, "Démarrage du limiteur…".to_owned()),
        EngineState::Degraded => (
            Look::Idle,
            "Écoute souris en cours de rétablissement".to_owned(),
        ),
        EngineState::Idle if status.minecraft == MinecraftState::Unsupported => (
            Look::Idle,
            "En veille · version de Minecraft non prise en charge".to_owned(),
        ),
        EngineState::Idle => (
            Look::Idle,
            "En veille · Minecraft n'est pas au premier plan".to_owned(),
        ),
        EngineState::Active if config.mode == Mode::NoDebounce => (
            Look::NoDebounce,
            format!("No Debounce · {} CPS, aucun filtrage", cps.detected),
        ),
        EngineState::Active if cps.blocked > 0 => (
            Look::Limiting,
            format!(
                "Limitation · {} CPS détectés, {} max",
                cps.detected, config.limit
            ),
        ),
        EngineState::Active => (
            Look::Active,
            format!(
                "Actif · {} CPS détectés, {} max",
                cps.detected, config.limit
            ),
        ),
    };
    let watching = matches!(status.engine, EngineState::Active | EngineState::Degraded);
    let cps_line = match (watching, cps.blocked) {
        (false, _) => "CPS actuel : —".to_owned(),
        (true, 0) => format!("CPS actuel : {}", cps.detected),
        (true, 1) => format!("CPS actuel : {} · 1 bloqué", cps.detected),
        (true, b) => format!("CPS actuel : {} · {b} bloqués", cps.detected),
    };
    View {
        look,
        tooltip: format!("{APP}\n{line}"),
        cps_line,
        enabled: status.engine != EngineState::Stopped,
        mode: config.mode,
        limit: config.limit,
    }
}

fn smart_label(limit: u8) -> String {
    format!("Smart CPS Limiter · {limit} CPS")
}

/// Éléments du menu modifiés à chaque changement d'état.
struct Items {
    tray: TrayIcon<Wry>,
    cps: MenuItem<Wry>,
    enabled: CheckMenuItem<Wry>,
    smart: CheckMenuItem<Wry>,
    no_debounce: CheckMenuItem<Wry>,
    /// Dernier état appliqué ; `None` force le prochain.
    shown: Mutex<Option<View>>,
    /// Dernier statut vu, pour repérer les changements à notifier.
    last_status: Mutex<Option<Status>>,
    /// Dernière notification de chaque genre.
    last_notice: Mutex<[Option<Instant>; 2]>,
}

impl Items {
    /// Applique ce qui a changé depuis le dernier passage.
    fn apply(&self, next: View) {
        let mut shown = crate::host::lock(&self.shown);
        let prev = shown.as_ref();
        if prev.map(|v| v.look) != Some(next.look) {
            let _ = self.tray.set_icon(Some(next.look.image()));
        }
        if prev.map(|v| &v.tooltip) != Some(&next.tooltip) {
            let _ = self.tray.set_tooltip(Some(&next.tooltip));
        }
        if prev.map(|v| &v.cps_line) != Some(&next.cps_line) {
            let _ = self.cps.set_text(&next.cps_line);
        }
        if prev.map(|v| v.limit) != Some(next.limit) {
            let _ = self.smart.set_text(smart_label(next.limit));
        }
        // Un élément coché bascule tout seul au clic : on remet toujours l'état réel.
        let _ = self.enabled.set_checked(next.enabled);
        let _ = self.smart.set_checked(next.mode == Mode::Smart);
        let _ = self.no_debounce.set_checked(next.mode == Mode::NoDebounce);
        *shown = Some(next);
    }

    /// Thread principal seulement (voir l'en-tête du module).
    fn refresh(&self, app: &AppHandle) {
        let (status, config, cps) = app.state::<Host>().live();
        self.apply(view(&status, &config, &cps));
        let prev = crate::host::lock(&self.last_status).replace(status.clone());
        if let Some(n) = prev.and_then(|prev| notice(&prev, &status)) {
            self.notify(app, n);
        }
    }

    /// Notification Windows, sauf si le joueur regarde déjà la fenêtre : le bandeau y suffit.
    fn notify(&self, app: &AppHandle, n: Notice) {
        use tauri_plugin_notification::NotificationExt;

        let focused = app
            .get_webview_window(window::MAIN)
            .and_then(|w| w.is_focused().ok())
            .unwrap_or(false);
        if focused {
            return;
        }
        let now = Instant::now();
        {
            let mut last = crate::host::lock(&self.last_notice);
            let Some(slot) = last.get_mut(n.slot()) else {
                return;
            };
            if slot.is_some_and(|t| now.duration_since(t) < NOTICE_GAP) {
                return;
            }
            *slot = Some(now);
        }
        let (title, body) = n.text();
        if let Err(err) = app.notification().builder().title(title).body(body).show() {
            eprintln!("notification non affichée : {err}");
        }
    }
}

/// Crée l'icône et son menu, puis le thread qui les tient à jour.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let (status, config, cps) = app.state::<Host>().live();
    let first = view(&status, &config, &cps);

    let cps_item = MenuItem::with_id(app, "cps", &first.cps_line, false, None::<&str>)?;
    let open = MenuItem::with_id(app, OPEN, "Ouvrir", true, None::<&str>)?;
    let enabled = CheckMenuItem::with_id(
        app,
        ENABLED,
        "Limiteur activé",
        true,
        first.enabled,
        None::<&str>,
    )?;
    let smart = CheckMenuItem::with_id(
        app,
        SMART,
        smart_label(first.limit),
        true,
        first.mode == Mode::Smart,
        None::<&str>,
    )?;
    let no_debounce = CheckMenuItem::with_id(
        app,
        NO_DEBOUNCE,
        "No Debounce · sans filtre",
        true,
        first.mode == Mode::NoDebounce,
        None::<&str>,
    )?;
    let modes = Submenu::with_items(app, "Changer de mode", true, &[&smart, &no_debounce])?;
    let quit = MenuItem::with_id(app, QUIT, "Quitter", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &cps_item,
            &PredefinedMenuItem::separator(app)?,
            &open,
            &enabled,
            &modes,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;

    // Infobulle de création : le nom seul. Windows 11 la garde dans le nom accessible de l'icône,
    // devant l'infobulle courante ; un état y deviendrait faux. Le premier passage la complète.
    let tray = TrayIconBuilder::with_id(ID)
        .icon(first.look.image())
        .tooltip(APP)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let host = app.state::<Host>();
            match event.id().as_ref() {
                OPEN => window::show_main(app),
                ENABLED => {
                    let on = host.live().0.engine == EngineState::Stopped;
                    host.set_enabled(on);
                }
                SMART | NO_DEBOUNCE => {
                    let mode = if event.id().as_ref() == SMART {
                        Mode::Smart
                    } else {
                        Mode::NoDebounce
                    };
                    let patch = ConfigPatch {
                        mode: Some(mode),
                        ..ConfigPatch::default()
                    };
                    if let Err(err) = host.set_config(&patch) {
                        eprintln!("mode refusé : {}", err.message);
                    }
                }
                QUIT => {
                    // Une mise à jour prête s'installe maintenant, jamais pendant une partie.
                    crate::update::install_on_quit(app);
                    app.exit(0);
                }
                _ => {}
            }
            if let Some(items) = app.try_state::<Items>() {
                items.refresh(app);
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::show_main(tray.app_handle());
            }
        })
        .build(app)?;

    app.manage(Items {
        tray,
        cps: cps_item,
        enabled,
        smart,
        no_debounce,
        shown: Mutex::new(None),
        last_status: Mutex::new(None),
        last_notice: Mutex::new([None, None]),
    });

    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("wcl-tray".into())
        .spawn(move || {
            loop {
                // Posté, jamais attendu : voir l'en-tête du module.
                let app = handle.clone();
                let _ = handle.run_on_main_thread(move || app.state::<Items>().refresh(&app));
                std::thread::sleep(REFRESH);
            }
        });
    if let Err(err) = spawned {
        eprintln!("thread de la zone de notification non démarré : {err}");
    }
    Ok(())
}

/// Première fermeture de la fenêtre : une notification Windows, une seule fois, dit que le
/// limiteur reste dans la zone de notification. Un fichier témoin à côté des réglages s'en
/// souvient.
pub fn notify_first_close(app: &AppHandle) {
    use tauri_plugin_notification::NotificationExt;

    let host = app.state::<Host>();
    let Some(dir) = host.store_dir() else {
        return;
    };
    let marker = dir.join(NOTICE_MARKER);
    if marker.exists() {
        return;
    }
    let (title, body) = if host.live().0.engine == EngineState::Stopped {
        (
            "Toujours dans la zone de notification",
            "La fenêtre est fermée ; le limiteur est désactivé. Clic droit sur l'icône pour le menu.",
        )
    } else {
        (
            "Toujours actif en arrière-plan",
            "La fenêtre est fermée, le limiteur filtre toujours. Clic droit sur l'icône pour le menu.",
        )
    };
    if let Err(err) = app.notification().builder().title(title).body(body).show() {
        eprintln!("notification non affichée : {err}");
        return;
    }
    if let Err(err) = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&marker, b"")) {
        eprintln!("témoin de notification non écrit : {err}");
    }
}

/// Fichier témoin de la notification de première fermeture.
pub const NOTICE_MARKER: &str = "tray-notice-shown";

#[cfg(test)]
mod tests {
    use super::*;

    fn status(engine: EngineState) -> Status {
        Status {
            engine,
            minecraft: MinecraftState::Detected,
            process: None,
            minecraft_version: None,
            elevated: false,
            injected_clicks_seen: false,
            game_out_of_reach: false,
            hook_restores: 0,
            update: None,
        }
    }

    fn cps(detected: u32, blocked: u32) -> Cps {
        Cps {
            detected,
            passed: detected - blocked,
            blocked,
        }
    }

    #[test]
    fn five_looks_follow_the_interface_phases() {
        let smart = Config::default();
        let nd = Config {
            mode: Mode::NoDebounce,
            ..Config::default()
        };
        let look = |e, c: &Config, k: Cps| view(&status(e), c, &k).look;
        assert_eq!(look(EngineState::Active, &smart, cps(12, 0)), Look::Active);
        assert_eq!(
            look(EngineState::Active, &smart, cps(21, 3)),
            Look::Limiting
        );
        assert_eq!(look(EngineState::Active, &nd, cps(25, 0)), Look::NoDebounce);
        assert_eq!(look(EngineState::Idle, &smart, cps(0, 0)), Look::Idle);
        assert_eq!(look(EngineState::Starting, &smart, cps(0, 0)), Look::Idle);
        assert_eq!(look(EngineState::Degraded, &smart, cps(0, 0)), Look::Idle);
        assert_eq!(look(EngineState::Stopped, &smart, cps(0, 0)), Look::Off);
        assert_eq!(look(EngineState::Error, &smart, cps(0, 0)), Look::Off);
    }

    #[test]
    fn tooltip_and_menu_line_give_state_and_cps() {
        let v = view(
            &status(EngineState::Active),
            &Config::default(),
            &cps(21, 3),
        );
        assert_eq!(
            v.tooltip,
            "Wildya CPS Limiter\nLimitation · 21 CPS détectés, 18 max"
        );
        assert_eq!(v.cps_line, "CPS actuel : 21 · 3 bloqués");
        assert!(v.enabled);
        assert_eq!(
            view(&status(EngineState::Active), &Config::default(), &cps(9, 1)).cps_line,
            "CPS actuel : 9 · 1 bloqué"
        );
        let off = view(
            &status(EngineState::Stopped),
            &Config::default(),
            &cps(0, 0),
        );
        assert_eq!(off.cps_line, "CPS actuel : —");
        assert!(!off.enabled);
        // Infobulle Windows : 127 caractères au plus.
        for e in [
            EngineState::Stopped,
            EngineState::Starting,
            EngineState::Active,
            EngineState::Idle,
            EngineState::Degraded,
            EngineState::Error,
        ] {
            let t = view(&status(e), &Config::default(), &cps(99, 9)).tooltip;
            assert!(t.encode_utf16().count() < 128, "{t}");
        }
    }

    #[test]
    fn notices_follow_restores_and_stops() {
        let active = status(EngineState::Active);
        let restored = Status {
            engine: EngineState::Degraded,
            hook_restores: 1,
            ..active.clone()
        };
        assert_eq!(notice(&active, &restored), Some(Notice::HookRestored));
        assert_eq!(notice(&restored, &restored), None);
        let failed = Status {
            engine: EngineState::Error,
            ..restored.clone()
        };
        assert_eq!(notice(&restored, &failed), Some(Notice::FilteringStopped));
        assert_eq!(notice(&failed, &failed), None);
        // Désactivé puis réactivé : le compteur repart de zéro, rien à dire.
        assert_eq!(notice(&restored, &active), None);
    }

    #[test]
    fn tray_icons_are_32_pixels() {
        for look in [
            Look::Active,
            Look::Limiting,
            Look::NoDebounce,
            Look::Idle,
            Look::Off,
        ] {
            let image = look.image();
            assert_eq!((image.width(), image.height()), (32, 32), "{look:?}");
        }
    }
}
