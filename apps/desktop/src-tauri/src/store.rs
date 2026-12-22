//! Réglages enregistrés à chaque changement et repris au lancement : `config.json` pour le limiteur,
//! `preferences.json` pour l'application.
//!
//! Chargement champ par champ, avec la validation des commandes : une valeur invalide est
//! remplacée par sa valeur par défaut, les autres sont gardées. Un fichier illisible est mis de
//! côté (`config.corrupt.json`) et les réglages par défaut s'appliquent. L'écriture passe par un
//! fichier temporaire renommé : une coupure en pleine écriture ne laisse jamais un fichier à moitié
//! écrit.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::contract::{Config, ConfigError, ConfigPatch, MIN_LIMIT, Preferences, PreferencesPatch};

/// Version du format, écrite dans le fichier. 1 : avant la 1.0, avec lissage et « No Debounce ».
const VERSION: u64 = 2;

/// Valeur enregistrée dans un fichier, chargée champ par champ avec sa propre validation.
pub trait Stored: Default + Serialize + Sized {
    type Patch: DeserializeOwned;
    /// Nom du fichier ; la copie mise de côté et le fichier temporaire en dérivent.
    const NAME: &'static str;
    /// Traduit les champs d'un fichier de version 1.
    fn upgrade(fields: &mut Map<String, Value>);
    fn apply(&self, patch: &Self::Patch) -> Result<Self, ConfigError>;
}

impl Stored for Config {
    type Patch = ConfigPatch;
    const NAME: &'static str = "config";

    fn upgrade(fields: &mut Map<String, Value>) {
        fields.remove("smoothing");
        if fields.get("mode").and_then(Value::as_str) == Some("noDebounce") {
            // « Sans filtre » est maintenant un debounce de 0 ms.
            fields.insert("mode".to_owned(), Value::from("debounce"));
            fields.insert("debounceMs".to_owned(), Value::from(0));
        } else if fields.get("debounceMs").and_then(Value::as_u64) == Some(0) {
            // Le debounce s'ajoutait au mode Smart, coupé par défaut : il devient un mode à part,
            // qui a sa propre valeur de départ.
            fields.remove("debounceMs");
        }
        if fields
            .get("limit")
            .and_then(Value::as_u64)
            .is_some_and(|l| l < u64::from(MIN_LIMIT))
        {
            fields.insert("limit".to_owned(), Value::from(MIN_LIMIT));
        }
    }

    fn apply(&self, patch: &ConfigPatch) -> Result<Self, ConfigError> {
        Config::apply(self, patch)
    }
}

impl Stored for Preferences {
    type Patch = PreferencesPatch;
    const NAME: &'static str = "preferences";

    fn upgrade(fields: &mut Map<String, Value>) {
        for retired in [
            "filterOnLaunch",
            "defaultMode",
            "defaultLimit",
            "defaultScope",
        ] {
            fields.remove(retired);
        }
    }

    fn apply(&self, patch: &PreferencesPatch) -> Result<Self, ConfigError> {
        Ok(Preferences::apply(self, patch))
    }
}

/// Dossier des réglages. `None` si le système ne donne pas le dossier de l'utilisateur.
///
/// Windows : `%APPDATA%\Wildya\CPS Limiter`. Linux : `$XDG_CONFIG_HOME/wildya-cps-limiter`, par
/// défaut dans `~/.config`. macOS : `~/Library/Application Support/Wildya CPS Limiter`.
pub fn dir() -> Option<PathBuf> {
    if cfg!(windows) {
        Some(
            PathBuf::from(std::env::var_os("APPDATA")?)
                .join("Wildya")
                .join("CPS Limiter"),
        )
    } else if cfg!(target_os = "macos") {
        Some(home()?.join("Library/Application Support/Wildya CPS Limiter"))
    } else {
        Some(xdg_config()?.join("wildya-cps-limiter"))
    }
}

/// Dossier de l'utilisateur sous Linux et macOS.
pub(crate) fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// `$XDG_CONFIG_HOME`, ou `~/.config`.
pub(crate) fn xdg_config() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(home()?.join(".config")))
}

/// Résultat du chargement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded<T> {
    pub value: T,
    /// Champs invalides ou inconnus, remplacés par leur valeur par défaut ou ignorés.
    pub rejected: Vec<String>,
    /// Le fichier était illisible et a été mis de côté.
    pub corrupt: bool,
}

/// Lit une valeur du dossier. Fichier absent : valeur par défaut, sans rien signaler.
pub fn load<T: Stored>(dir: &Path) -> Loaded<T> {
    let defaults = Loaded {
        value: T::default(),
        rejected: Vec::new(),
        corrupt: false,
    };
    let path = dir.join(format!("{}.json", T::NAME));
    let Ok(text) = std::fs::read_to_string(&path) else {
        return defaults;
    };
    let Ok(Value::Object(mut fields)) = serde_json::from_str::<Value>(&text) else {
        let _ = std::fs::rename(&path, dir.join(format!("{}.corrupt.json", T::NAME)));
        return Loaded {
            corrupt: true,
            ..defaults
        };
    };
    if fields.get("version").and_then(Value::as_u64) < Some(VERSION) {
        T::upgrade(&mut fields);
    }
    let (value, rejected) = from_fields::<T>(fields);
    Loaded {
        value,
        rejected,
        corrupt: false,
    }
}

/// Applique chaque champ seul sur les valeurs par défaut, avec la validation des commandes.
fn from_fields<T: Stored>(fields: Map<String, Value>) -> (T, Vec<String>) {
    let mut value = T::default();
    let mut rejected = Vec::new();
    for (name, field) in fields {
        if name == "version" {
            continue;
        }
        let one = Value::Object(Map::from_iter([(name.clone(), field)]));
        let applied = serde_json::from_value::<T::Patch>(one)
            .ok()
            .and_then(|patch| value.apply(&patch).ok());
        match applied {
            Some(next) => value = next,
            None => rejected.push(name),
        }
    }
    rejected.sort();
    (value, rejected)
}

/// Enregistre une valeur, en créant le dossier au besoin.
pub fn save<T: Stored>(dir: &Path, value: &T) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut json = serde_json::to_value(value)?;
    if let Value::Object(fields) = &mut json {
        fields.insert("version".to_owned(), Value::from(VERSION));
    }
    let text = serde_json::to_string_pretty(&json)?;
    let temp = dir.join(format!("{}.json.tmp", T::NAME));
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, dir.join(format!("{}.json", T::NAME)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{Mode, Scope};

    const FILE: &str = "config.json";
    const CORRUPT: &str = "config.corrupt.json";

    /// Dossier temporaire propre à un test, effacé à la fin.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("wcl-store-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = TempDir::new("missing");
        let loaded = load::<Config>(&dir.0);
        assert_eq!(loaded.value, Config::default());
        assert!(loaded.rejected.is_empty() && !loaded.corrupt);
    }

    #[test]
    fn saved_config_loads_back() {
        let dir = TempDir::new("roundtrip");
        let config = Config {
            mode: Mode::Debounce,
            limit: 12,
            debounce_ms: 4,
            scope: Scope::Global,
            left_button: false,
            right_button: true,
        };
        save(&dir.0, &config).unwrap();
        assert!(!dir.0.join("config.json.tmp").exists());
        let text = std::fs::read_to_string(dir.0.join(FILE)).unwrap();
        assert!(text.contains("\"version\": 2"), "{text}");
        let loaded = load::<Config>(&dir.0);
        assert_eq!(loaded.value, config);
        assert!(loaded.rejected.is_empty());
        // Une seconde sauvegarde remplace la première.
        save(&dir.0, &Config::default()).unwrap();
        assert_eq!(load::<Config>(&dir.0).value, Config::default());
    }

    #[test]
    fn invalid_fields_fall_back_to_defaults_one_by_one() {
        let dir = TempDir::new("invalid");
        std::fs::create_dir_all(&dir.0).unwrap();
        std::fs::write(
            dir.0.join(FILE),
            r#"{ "version": 2, "limit": 50, "debounceMs": 4, "mode": "turbo",
                "scope": 3, "leftButton": false, "colour": "red" }"#,
        )
        .unwrap();
        let loaded = load::<Config>(&dir.0);
        let expected = Config {
            debounce_ms: 4,
            left_button: false,
            ..Config::default()
        };
        assert_eq!(loaded.value, expected);
        assert_eq!(loaded.rejected, ["colour", "limit", "mode", "scope"]);
        assert!(!loaded.corrupt);
    }

    #[test]
    fn preferences_are_stored_apart() {
        let dir = TempDir::new("preferences");
        let prefs = Preferences {
            close_to_tray: false,
            ..Preferences::default()
        };
        save(&dir.0, &prefs).unwrap();
        save(&dir.0, &Config::default()).unwrap();
        assert_eq!(load::<Preferences>(&dir.0).value, prefs);
        assert_eq!(load::<Config>(&dir.0).value, Config::default());
    }

    /// Fichiers écrits par la 1.0.0-rc.1 et avant : repris sans rien signaler.
    #[test]
    fn older_files_are_upgraded() {
        let dir = TempDir::new("older");
        std::fs::create_dir_all(&dir.0).unwrap();
        let config = |text: &str| {
            std::fs::write(dir.0.join(FILE), text).unwrap();
            let loaded = load::<Config>(&dir.0);
            assert!(loaded.rejected.is_empty(), "{:?}", loaded.rejected);
            (
                loaded.value.mode,
                loaded.value.limit,
                loaded.value.debounce_ms,
            )
        };
        assert_eq!(
            config(
                r#"{ "version": 1, "mode": "smart", "limit": 6, "smoothing": "strong", "debounceMs": 0 }"#
            ),
            (Mode::Smart, 10, 10)
        );
        assert_eq!(
            config(r#"{ "version": 1, "mode": "noDebounce", "limit": 17, "debounceMs": 4 }"#),
            (Mode::Debounce, 17, 0)
        );
        std::fs::write(
            dir.0.join("preferences.json"),
            r#"{ "version": 1, "startMinimized": true, "defaultLimit": 17, "defaultMode": "smart",
                "defaultScope": "global", "filterOnLaunch": false }"#,
        )
        .unwrap();
        let loaded = load::<Preferences>(&dir.0);
        assert!(loaded.rejected.is_empty());
        assert!(loaded.value.start_minimized && loaded.value.check_updates);
    }

    #[test]
    fn unreadable_file_is_set_aside() {
        let dir = TempDir::new("corrupt");
        std::fs::create_dir_all(&dir.0).unwrap();
        for text in ["{ pas du json", "[1, 2]", ""] {
            std::fs::write(dir.0.join(FILE), text).unwrap();
            let loaded = load::<Config>(&dir.0);
            assert!(loaded.corrupt, "{text:?}");
            assert_eq!(loaded.value, Config::default());
            assert!(!dir.0.join(FILE).exists());
            assert_eq!(std::fs::read_to_string(dir.0.join(CORRUPT)).unwrap(), text);
        }
    }
}
