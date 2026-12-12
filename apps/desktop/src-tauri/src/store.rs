//! Réglages enregistrés dans `%APPDATA%\Wildya\CPS Limiter\config.json`.
//!
//! Chargement champ par champ, avec la validation des commandes : une valeur invalide est
//! remplacée par sa valeur par défaut, les autres sont gardées. Un fichier illisible est mis de
//! côté (`config.corrupt.json`) et les réglages par défaut s'appliquent. L'écriture passe par un
//! fichier temporaire renommé : une coupure en pleine écriture ne laisse jamais un fichier à moitié
//! écrit.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::contract::{Config, ConfigPatch};

const FILE: &str = "config.json";
const CORRUPT: &str = "config.corrupt.json";
const TEMP: &str = "config.json.tmp";
/// Version du format, écrite dans le fichier.
const VERSION: u64 = 1;

/// Dossier des réglages : `%APPDATA%\Wildya\CPS Limiter`. `None` sans `APPDATA`.
pub fn dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(|appdata| PathBuf::from(appdata).join("Wildya").join("CPS Limiter"))
}

/// Résultat du chargement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub config: Config,
    /// Champs invalides ou inconnus, remplacés par leur valeur par défaut ou ignorés.
    pub rejected: Vec<String>,
    /// Le fichier était illisible et a été mis de côté.
    pub corrupt: bool,
}

/// Lit les réglages du dossier. Fichier absent : réglages par défaut, sans rien signaler.
pub fn load(dir: &Path) -> Loaded {
    let defaults = Loaded {
        config: Config::default(),
        rejected: Vec::new(),
        corrupt: false,
    };
    let path = dir.join(FILE);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return defaults;
    };
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(&text) else {
        let _ = std::fs::rename(&path, dir.join(CORRUPT));
        return Loaded {
            corrupt: true,
            ..defaults
        };
    };
    let (config, rejected) = from_fields(fields);
    Loaded {
        config,
        rejected,
        corrupt: false,
    }
}

/// Applique chaque champ seul sur les valeurs par défaut, avec la validation des commandes.
fn from_fields(fields: Map<String, Value>) -> (Config, Vec<String>) {
    let mut config = Config::default();
    let mut rejected = Vec::new();
    for (name, value) in fields {
        if name == "version" {
            continue;
        }
        let one = Value::Object(Map::from_iter([(name.clone(), value)]));
        let applied = serde_json::from_value::<ConfigPatch>(one)
            .ok()
            .and_then(|patch| config.apply(&patch).ok());
        match applied {
            Some(next) => config = next,
            None => rejected.push(name),
        }
    }
    rejected.sort();
    (config, rejected)
}

/// Enregistre les réglages, en créant le dossier au besoin.
pub fn save(dir: &Path, config: &Config) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut value = serde_json::to_value(config)?;
    if let Value::Object(fields) = &mut value {
        fields.insert("version".to_owned(), Value::from(VERSION));
    }
    let text = serde_json::to_string_pretty(&value)?;
    let temp = dir.join(TEMP);
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{Mode, Scope, Smoothing};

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
        let loaded = load(&dir.0);
        assert_eq!(loaded.config, Config::default());
        assert!(loaded.rejected.is_empty() && !loaded.corrupt);
    }

    #[test]
    fn saved_config_loads_back() {
        let dir = TempDir::new("roundtrip");
        let config = Config {
            mode: Mode::NoDebounce,
            limit: 12,
            smoothing: Smoothing::Strong,
            debounce_ms: 4,
            scope: Scope::Global,
            left_button: false,
            right_button: true,
        };
        save(&dir.0, &config).unwrap();
        assert!(!dir.0.join(TEMP).exists());
        let text = std::fs::read_to_string(dir.0.join(FILE)).unwrap();
        assert!(text.contains("\"version\": 1"), "{text}");
        let loaded = load(&dir.0);
        assert_eq!(loaded.config, config);
        assert!(loaded.rejected.is_empty());
        // Une seconde sauvegarde remplace la première.
        save(&dir.0, &Config::default()).unwrap();
        assert_eq!(load(&dir.0).config, Config::default());
    }

    #[test]
    fn invalid_fields_fall_back_to_defaults_one_by_one() {
        let dir = TempDir::new("invalid");
        std::fs::create_dir_all(&dir.0).unwrap();
        std::fs::write(
            dir.0.join(FILE),
            r#"{ "version": 1, "limit": 50, "debounceMs": 4, "mode": "turbo",
                "smoothing": "off", "scope": 3, "leftButton": false, "colour": "red" }"#,
        )
        .unwrap();
        let loaded = load(&dir.0);
        let expected = Config {
            debounce_ms: 4,
            smoothing: Smoothing::Off,
            left_button: false,
            ..Config::default()
        };
        assert_eq!(loaded.config, expected);
        assert_eq!(loaded.rejected, ["colour", "limit", "mode", "scope"]);
        assert!(!loaded.corrupt);
    }

    #[test]
    fn unreadable_file_is_set_aside() {
        let dir = TempDir::new("corrupt");
        std::fs::create_dir_all(&dir.0).unwrap();
        for text in ["{ pas du json", "[1, 2]", ""] {
            std::fs::write(dir.0.join(FILE), text).unwrap();
            let loaded = load(&dir.0);
            assert!(loaded.corrupt, "{text:?}");
            assert_eq!(loaded.config, Config::default());
            assert!(!dir.0.join(FILE).exists());
            assert_eq!(std::fs::read_to_string(dir.0.join(CORRUPT)).unwrap(), text);
        }
    }
}
