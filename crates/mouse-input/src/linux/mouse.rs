//! Souris lues par evdev et rejouées par uinput.
//!
//! Si le limiteur s'arrête ou plante, le noyau ferme ses descripteurs : la souris est rendue et la
//! souris uinput disparaît, boutons relâchés.

use std::ffi::OsString;
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use cps_engine::Button;
use evdev::raw_stream::RawDevice;
use evdev::uinput::VirtualDevice;
use evdev::{EventType, InputEvent, KeyCode, RelativeAxisCode, SynchronizationCode};

use crate::filter::{self, FAILED};
use crate::unix::{Control, clock};
use crate::{StartError, foreground};

const INPUT_DIR: &str = "/dev/input";
/// Attente au plus d'un événement : borne le délai d'un changement de périmètre ou d'un arrêt.
const POLL_MS: i32 = 20;
/// Relecture de la liste des souris.
const RESCAN: Duration = Duration::from_secs(2);
/// Temps laissé au bureau pour adopter la souris uinput avant de prendre la vraie.
const SETTLE: Duration = Duration::from_millis(700);
/// Nom le plus long accepté par uinput, sans le zéro final.
const MAX_NAME: usize = 78;

/// Une souris physique et sa copie.
struct Mouse {
    node: OsString,
    device: RawDevice,
    copy: VirtualDevice,
    ready_at: Instant,
    /// Événements depuis le dernier `SYN_REPORT`.
    frame: Vec<InputEvent>,
}

/// La souris est-elle créée par un logiciel ? La nôtre l'est aussi.
fn is_virtual(node: &str) -> bool {
    std::fs::canonicalize(format!("/sys/class/input/{node}"))
        .is_ok_and(|path| path.starts_with("/sys/devices/virtual"))
}

/// Une souris a un bouton gauche et des axes relatifs ; un pavé tactile a des axes absolus. Un
/// périphérique qui est aussi un clavier est laissé tranquille.
fn is_mouse(device: &RawDevice) -> bool {
    device
        .supported_keys()
        .is_some_and(|keys| keys.contains(KeyCode::BTN_LEFT) && !keys.contains(KeyCode::KEY_A))
        && device
            .supported_relative_axes()
            .is_some_and(|axes| axes.contains(RelativeAxisCode::REL_X))
}

/// Copie : mêmes nom, identifiants, boutons et axes, pour que le bureau lui applique les réglages de
/// la vraie.
fn copy_of(device: &RawDevice) -> io::Result<VirtualDevice> {
    let name = device.name().unwrap_or("Souris").as_bytes();
    let mut builder = VirtualDevice::builder()?
        .name(name.get(..MAX_NAME).unwrap_or(name))
        .input_id(device.input_id())
        .with_properties(device.properties())?;
    if let Some(keys) = device.supported_keys() {
        builder = builder.with_keys(keys)?;
    }
    if let Some(axes) = device.supported_relative_axes() {
        builder = builder.with_relative_axes(axes)?;
    }
    if let Some(misc) = device.misc_properties() {
        builder = builder.with_msc(misc)?;
    }
    builder.build()
}

fn button_of(event: &InputEvent) -> Option<Button> {
    if event.event_type() != EventType::KEY {
        return None;
    }
    match KeyCode(event.code()) {
        KeyCode::BTN_LEFT => Some(Button::Left),
        KeyCode::BTN_RIGHT => Some(Button::Right),
        _ => None,
    }
}

/// Retire d'une trame les appuis que `block` refuse ; tout le reste passe, dans l'ordre. Le noyau
/// ignore ensuite le relâchement d'un bouton que la copie n'a jamais enfoncé.
fn filter_frame(frame: &mut Vec<InputEvent>, mut block: impl FnMut(Button, bool) -> bool) {
    frame.retain(|event| match (button_of(event), event.value()) {
        (Some(button), value @ (0 | 1)) => !block(button, value == 1),
        _ => true,
    });
}

impl Mouse {
    fn open(node: OsString) -> io::Result<Option<Self>> {
        let device = RawDevice::open(Path::new(INPUT_DIR).join(&node))?;
        if !is_mouse(&device) {
            return Ok(None);
        }
        let copy = copy_of(&device)?;
        Ok(Some(Self {
            node,
            device,
            copy,
            ready_at: Instant::now() + SETTLE,
            frame: Vec::with_capacity(16),
        }))
    }

    /// Prend ou rend la souris, seulement si aucun bouton n'est enfoncé : le bureau ne verrait pas
    /// son relâchement. `false` si la souris n'est plus là.
    fn set_grabbed(&mut self, wanted: bool) -> bool {
        if self.device.is_grabbed() == wanted || (wanted && Instant::now() < self.ready_at) {
            return true;
        }
        let Ok(keys) = self.device.get_key_state() else {
            return false;
        };
        if keys.iter().next().is_some() {
            return true;
        }
        let result = if wanted {
            self.device.grab()
        } else {
            self.device.ungrab()
        };
        match result {
            Ok(()) => true,
            // Déjà prise par un autre logiciel (EBUSY) : elle marche, mais sans filtre.
            Err(err) if err.raw_os_error() == Some(libc::EBUSY) => {
                FAILED.store(true, Ordering::Relaxed);
                true
            }
            Err(_) => false,
        }
    }

    /// Lit ce qui est arrivé et le rejoue. Souris non prise : le bureau l'a déjà reçu.
    fn forward(&mut self) -> io::Result<()> {
        let entry = clock::now_ticks();
        let grabbed = self.device.is_grabbed();
        let mut lost = false;
        for event in self.device.fetch_events()? {
            if event.event_type() != EventType::SYNCHRONIZATION {
                self.frame.push(event);
                continue;
            }
            lost |= event.code() == SynchronizationCode::SYN_DROPPED.0;
            if grabbed {
                filter_frame(&mut self.frame, |button, press| {
                    // SAFETY: seul le thread des souris appelle `forward`.
                    unsafe { filter::decide(button, press, false, entry) }
                });
                if !self.frame.is_empty() {
                    self.copy.emit(&self.frame)?;
                }
            }
            self.frame.clear();
        }
        if lost && grabbed {
            self.release_lost_buttons()?;
        }
        Ok(())
    }

    /// Le noyau a perdu des événements : relâche sur la copie ce qui n'est plus enfoncé.
    fn release_lost_buttons(&mut self) -> io::Result<()> {
        let down = self.device.get_key_state()?;
        let up: Vec<InputEvent> = self
            .device
            .supported_keys()
            .into_iter()
            .flat_map(|keys| keys.iter())
            .filter(|key| !down.contains(*key))
            .map(|key| InputEvent::new(EventType::KEY.0, key.0, 0))
            .collect();
        self.copy.emit(&up)
    }
}

/// Toutes les souris de l'ordinateur.
pub(super) struct Mice {
    mice: Vec<Mouse>,
    /// Nœuds déjà examinés, souris ou non.
    known: Vec<OsString>,
    virtual_mice: bool,
}

impl Mice {
    /// Ouvre les souris branchées. Sans aucune souris lisible, ou sans uinput, l'autorisation manque.
    pub(super) fn open(virtual_mice: bool) -> Result<Self, StartError> {
        let mut mice = Self {
            mice: Vec::new(),
            known: Vec::new(),
            virtual_mice,
        };
        VirtualDevice::builder().map_err(|_| StartError::Permission)?;
        let denied = mice.scan();
        if mice.mice.is_empty() && denied {
            return Err(StartError::Permission);
        }
        Ok(mice)
    }

    /// Ajoute les souris branchées depuis la dernière lecture. Vrai si un accès a été refusé.
    fn scan(&mut self) -> bool {
        let mut denied = false;
        let nodes: Vec<OsString> = std::fs::read_dir(INPUT_DIR)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        self.known.retain(|node| nodes.contains(node));
        for node in nodes {
            let name = node.to_string_lossy();
            if !name.starts_with("event")
                || self.known.contains(&node)
                || (is_virtual(&name) && !self.virtual_mice)
            {
                continue;
            }
            match Mouse::open(node.clone()) {
                Ok(mouse) => {
                    self.known.push(node);
                    if let Some(mut mouse) = mouse {
                        // Notre propre copie, vue pendant un test : ne pas la copier à son tour.
                        self.known.extend(copy_nodes(&mut mouse.copy));
                        self.mice.push(mouse);
                    }
                }
                // Nœud tout juste créé dont udev n'a pas encore posé les droits : relu plus tard.
                Err(err) => denied |= err.kind() == io::ErrorKind::PermissionDenied,
            }
        }
        denied
    }

    /// Boucle du thread, jusqu'à l'arrêt.
    pub(super) fn run(mut self, control: &Control) {
        let mut next_scan = Instant::now() + RESCAN;
        while !control.stop.load(Ordering::Relaxed) {
            if control.reset.swap(false, Ordering::Relaxed) {
                // SAFETY: ce thread est celui qui écoute la souris.
                unsafe { filter::reset() };
            }
            let wanted = foreground::in_scope();
            if !wanted {
                FAILED.store(false, Ordering::Relaxed);
            }
            self.mice.retain_mut(|mouse| mouse.set_grabbed(wanted));
            self.wait_and_forward();
            if Instant::now() >= next_scan {
                self.scan();
                next_scan = Instant::now() + RESCAN;
            }
        }
        // Laisse finir un clic en cours avant de rendre la souris, une seconde au plus.
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            self.mice.retain_mut(|mouse| mouse.set_grabbed(false));
            if !self.mice.iter().any(|mouse| mouse.device.is_grabbed()) {
                break;
            }
            self.wait_and_forward();
        }
    }

    fn wait_and_forward(&mut self) {
        let mut fds: Vec<libc::pollfd> = self
            .mice
            .iter()
            .map(|mouse| libc::pollfd {
                fd: mouse.device.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();
        // SAFETY: tableau local de la taille annoncée ; les descripteurs vivent dans `self.mice`.
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, POLL_MS) };
        if ready <= 0 {
            return;
        }
        let mut states = fds.iter();
        self.mice.retain_mut(|mouse| {
            // Une souris débranchée rend une erreur de lecture : elle est oubliée.
            let alive = states
                .next()
                .is_none_or(|fd| fd.revents == 0 || mouse.forward().is_ok());
            if !alive {
                self.known.retain(|node| *node != mouse.node);
            }
            alive
        });
    }
}

/// Nœuds `eventN` d'une copie.
fn copy_nodes(copy: &mut VirtualDevice) -> Vec<OsString> {
    copy.enumerate_dev_nodes_blocking()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|path| path.file_name().map(ToOwned::to_owned))
        .collect()
}

#[cfg(test)]
mod tests {
    use evdev::AttributeSet;

    use super::*;
    use crate::unix::Input;
    use crate::{Kind, Scope, Settings};

    fn key(code: KeyCode, value: i32) -> InputEvent {
        InputEvent::new(EventType::KEY.0, code.0, value)
    }

    #[test]
    fn only_refused_presses_leave_the_frame() {
        let moved = InputEvent::new(EventType::RELATIVE.0, RelativeAxisCode::REL_X.0, 4);
        let mut frame = vec![
            moved,
            key(KeyCode::BTN_LEFT, 1),
            key(KeyCode::BTN_SIDE, 1),
            key(KeyCode::BTN_RIGHT, 0),
        ];
        let mut seen = Vec::new();
        filter_frame(&mut frame, |button, press| {
            seen.push((button, press));
            press
        });
        assert_eq!(seen, [(Button::Left, true), (Button::Right, false)]);
        let codes: Vec<u16> = frame.iter().map(InputEvent::code).collect();
        assert_eq!(
            codes,
            [
                RelativeAxisCode::REL_X.0,
                KeyCode::BTN_SIDE.0,
                KeyCode::BTN_RIGHT.0
            ]
        );
    }

    /// Une souris virtuelle clique, la copie doit rejouer tout sauf les appuis refusés. Demande
    /// l'accès à `/dev/uinput` : sans lui, le test ne vérifie rien, sauf si `WCL_REQUIRE_UINPUT` est
    /// défini (CI), où il échoue.
    #[test]
    fn real_devices_lose_only_the_refused_presses() {
        let _guard = crate::test_lock();
        let mut mouse = match VirtualDevice::builder() {
            Ok(builder) => builder
                .name("wcl test mouse")
                .with_keys(&AttributeSet::from_iter([
                    KeyCode::BTN_LEFT,
                    KeyCode::BTN_RIGHT,
                ]))
                .and_then(|b| {
                    b.with_relative_axes(&AttributeSet::from_iter([
                        RelativeAxisCode::REL_X,
                        RelativeAxisCode::REL_Y,
                    ]))
                })
                .and_then(evdev::uinput::VirtualDeviceBuilder::build)
                .expect("souris virtuelle"),
            Err(err) => {
                assert!(std::env::var_os("WCL_REQUIRE_UINPUT").is_none(), "{err}");
                eprintln!("uinput inaccessible ({err}) : rien n'est vérifié");
                return;
            }
        };
        std::thread::sleep(Duration::from_millis(500));
        let settings = Settings {
            engine: cps_engine::Settings {
                mode: cps_engine::Mode::Debounce,
                debounce_ms: 20.0,
                ..cps_engine::Settings::default()
            },
            scope: Scope::Global,
            ..Settings::default()
        };
        let before: Vec<OsString> = nodes();
        let mut input = Input::start_with(&settings, true).expect("entrée");
        std::thread::sleep(SETTLE + Duration::from_millis(300));
        let mut copies: Vec<RawDevice> = nodes()
            .into_iter()
            .filter(|node| !before.contains(node))
            .filter_map(|node| RawDevice::open(Path::new(INPUT_DIR).join(node)).ok())
            .filter(|device| device.name() == Some("wcl test mouse"))
            .collect();
        assert_eq!(copies.len(), 1, "une seule copie");
        let copy = &mut copies[0];

        // Appui, rebond 5 ms plus tard (refusé), appui 45 ms plus tard (transmis).
        for (value, wait) in [(1, 3), (0, 2), (1, 10), (0, 30), (1, 10), (0, 100)] {
            mouse.emit(&[key(KeyCode::BTN_LEFT, value)]).expect("clic");
            std::thread::sleep(Duration::from_millis(wait));
        }
        let received: Vec<i32> = copy
            .fetch_events()
            .expect("lecture")
            .filter(|e| e.event_type() == EventType::KEY)
            .map(|e| e.value())
            .collect();
        assert_eq!(received, [1, 0, 1, 0]);

        let mut records = Vec::new();
        input.drain(&mut records);
        let blocked =
            |r: &crate::Record| matches!(r.kind, Kind::Decided(reason) if reason.is_blocked());
        assert_eq!(records.len(), 6);
        assert_eq!(records.iter().filter(|r| blocked(r)).count(), 1);

        // Réglage relu à chaud : 0 ms ne refuse plus rien.
        let off = cps_engine::Settings {
            debounce_ms: 0.0,
            ..settings.engine
        };
        input.set_settings(&Settings {
            engine: off,
            ..settings
        });
        for value in [1, 0, 1, 0] {
            mouse.emit(&[key(KeyCode::BTN_LEFT, value)]).expect("clic");
        }
        std::thread::sleep(Duration::from_millis(100));
        let count = copy
            .fetch_events()
            .expect("lecture")
            .filter(|e| e.event_type() == EventType::KEY)
            .count();
        assert_eq!(count, 4);

        input.stop();
        // Souris rendue : elle peut être prise par un autre.
        let own = mouse
            .enumerate_dev_nodes_blocking()
            .expect("nœuds")
            .flatten()
            .find(|path| path.to_string_lossy().contains("event"))
            .expect("nœud");
        RawDevice::open(own)
            .and_then(|mut device| device.grab())
            .expect("souris rendue");
    }

    fn nodes() -> Vec<OsString> {
        std::fs::read_dir(INPUT_DIR)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name())
            .collect()
    }
}
