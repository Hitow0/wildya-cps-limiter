//! Contrat entre l'interface et l'hôte (WCL-012).
//!
//! Chaque type ici est sérialisé en JSON (serde) et exporté en TypeScript (ts-rs) dans
//! `apps/desktop/src/types/generated/` par `cargo test -p wcl-desktop`. L'interface n'écrit jamais
//! ces types à la main : un changement ici casse la compilation TypeScript, pas l'exécution.
//!
//! La logique de limitation reste dans `cps-engine`, sans serde ni ts-rs ; ce module ne fait que
//! la traduire pour l'interface.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Limites réglables, en appuis par seconde : la plus haute est celle du serveur.
pub const MIN_LIMIT: u8 = 10;
pub const MAX_LIMIT: u8 = 20;
/// Limite proposée par défaut et recommandée dans l'interface.
pub const DEFAULT_LIMIT: u8 = 18;
/// Debounce le plus long réglable.
pub const MAX_DEBOUNCE_MS: u8 = 20;
/// Debounce proposé la première fois que le joueur choisit ce mode.
pub const DEFAULT_DEBOUNCE_MS: u8 = 10;
/// Fréquence maximale des instantanés envoyés à l'interface.
pub const SNAPSHOT_HZ: u32 = 30;

// Les bornes du contrat et celles du moteur doivent rester identiques.
const _: () = assert!(
    MIN_LIMIT as u32 == cps_engine::MIN_LIMIT
        && MAX_LIMIT as u32 == cps_engine::MAX_LIMIT
        && DEFAULT_LIMIT as u32 == cps_engine::DEFAULT_LIMIT
        && MAX_DEBOUNCE_MS as f64 == cps_engine::MAX_DEBOUNCE_MS
);

/// Mode du limiteur : l'un ou l'autre, jamais les deux.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Mode {
    /// Retire les clics en trop au-delà de la limite, sans jamais arrêter l'épée.
    Smart,
    /// Écart minimal entre deux clics ; ne plafonne pas les CPS.
    Debounce,
}

/// Où le limiteur agit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Scope {
    /// Seulement quand une fenêtre Minecraft prise en charge est au premier plan.
    Minecraft,
    /// Partout, bureau compris.
    Global,
}

/// Réglages du limiteur, toujours valides une fois sortis de [`Config::apply`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Config {
    pub mode: Mode,
    /// Appuis transmis au plus par seconde glissante, de 10 à 20 (Smart CPS).
    pub limit: u8,
    /// Écart minimal entre deux fronts du même bouton, de 0 à 20 ms (mode Debounce).
    pub debounce_ms: u8,
    pub scope: Scope,
    pub left_button: bool,
    pub right_button: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::Smart,
            limit: DEFAULT_LIMIT,
            debounce_ms: DEFAULT_DEBOUNCE_MS,
            scope: Scope::Minecraft,
            left_button: true,
            right_button: false,
        }
    }
}

/// Modification partielle des réglages : seuls les champs présents changent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct ConfigPatch {
    #[ts(optional)]
    pub mode: Option<Mode>,
    #[ts(optional)]
    pub limit: Option<u8>,
    #[ts(optional)]
    pub debounce_ms: Option<u8>,
    #[ts(optional)]
    pub scope: Option<Scope>,
    #[ts(optional)]
    pub left_button: Option<bool>,
    #[ts(optional)]
    pub right_button: Option<bool>,
}

/// Préférences de l'application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Preferences {
    /// Lancement à l'ouverture de la session, dans la zone de notification. Relu auprès du
    /// système à chaque lancement.
    pub autostart: bool,
    /// Fermer la fenêtre garde le limiteur actif dans la zone de notification ; sinon, il quitte.
    pub close_to_tray: bool,
    /// Lancement directement dans la zone de notification, sans fenêtre.
    pub start_minimized: bool,
    /// Vérification des mises à jour en arrière-plan, seul appel réseau (ADR D10). Le bouton
    /// « Vérifier les mises à jour » reste disponible quand elle est coupée.
    pub check_updates: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            autostart: false,
            close_to_tray: true,
            start_minimized: false,
            check_updates: true,
        }
    }
}

/// Modification partielle des préférences : seuls les champs présents changent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct PreferencesPatch {
    #[ts(optional)]
    pub autostart: Option<bool>,
    #[ts(optional)]
    pub close_to_tray: Option<bool>,
    #[ts(optional)]
    pub start_minimized: Option<bool>,
    #[ts(optional)]
    pub check_updates: Option<bool>,
}

impl Preferences {
    /// Applique une modification.
    pub fn apply(&self, patch: &PreferencesPatch) -> Preferences {
        Preferences {
            autostart: patch.autostart.unwrap_or(self.autostart),
            close_to_tray: patch.close_to_tray.unwrap_or(self.close_to_tray),
            start_minimized: patch.start_minimized.unwrap_or(self.start_minimized),
            check_updates: patch.check_updates.unwrap_or(self.check_updates),
        }
    }
}

/// État de la signature de l'exécutable, vérifiée par Windows ; absente ailleurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SignatureState {
    /// Signature Authenticode valide.
    Signed,
    /// Aucune signature : build de développement.
    Unsigned,
    /// Signature présente mais refusée : fichier modifié ou certificat non reconnu.
    Invalid,
}

/// Version plus récente trouvée par la vérification des mises à jour (WCL-040).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UpdateInfo {
    pub version: String,
    /// Vrai pour une installation : la mise à jour est téléchargée, signature vérifiée, prête.
    /// Faux pour une copie portable : elle se remplace à la main, depuis la page de la version.
    pub installable: bool,
}

/// À propos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct About {
    pub version: String,
    /// Version, commit et plateforme.
    pub build: String,
    pub signature: Option<SignatureState>,
    /// Nom du signataire, lu dans le certificat.
    pub signer: Option<String>,
}

/// Réglage refusé : le champ fautif (nom côté TypeScript) et un message pour le joueur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConfigError {
    pub field: String,
    pub message: String,
}

impl ConfigError {
    pub(crate) fn new(field: &str, message: String) -> Self {
        Self {
            field: field.to_owned(),
            message,
        }
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} : {}", self.field, self.message)
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Applique une modification et renvoie les nouveaux réglages, ou le premier champ refusé.
    /// Les réglages actuels ne changent pas en cas de refus.
    pub fn apply(&self, patch: &ConfigPatch) -> Result<Config, ConfigError> {
        let next = Config {
            mode: patch.mode.unwrap_or(self.mode),
            limit: patch.limit.unwrap_or(self.limit),
            debounce_ms: patch.debounce_ms.unwrap_or(self.debounce_ms),
            scope: patch.scope.unwrap_or(self.scope),
            left_button: patch.left_button.unwrap_or(self.left_button),
            right_button: patch.right_button.unwrap_or(self.right_button),
        };
        next.validate()?;
        Ok(next)
    }

    /// Vérifie chaque borne. Les énumérations sont déjà vérifiées par la désérialisation.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if !(MIN_LIMIT..=MAX_LIMIT).contains(&self.limit) {
            return Err(ConfigError::new(
                "limit",
                format!("La limite doit être comprise entre {MIN_LIMIT} et {MAX_LIMIT} CPS."),
            ));
        }
        if self.debounce_ms > MAX_DEBOUNCE_MS {
            return Err(ConfigError::new(
                "debounceMs",
                format!("Le debounce doit être compris entre 0 et {MAX_DEBOUNCE_MS} ms."),
            ));
        }
        Ok(())
    }
}

/// État du moteur, selon le cycle de vie d'OVERVIEW.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum EngineState {
    /// Limiteur coupé : la souris n'est pas filtrée.
    Stopped,
    /// Démarrage en cours.
    Starting,
    /// Linux et macOS : le système n'autorise pas encore le limiteur à filtrer la souris.
    NeedsPermission,
    /// Filtrage actif.
    Active,
    /// Périmètre Minecraft et jeu absent du premier plan : rien n'est filtré ni enregistré.
    Idle,
    /// L'écoute de la souris vient d'être coupée par le système et rétablie.
    Degraded,
    /// Écoute de la souris impossible.
    Error,
}

/// Ce que l'hôte sait de la fenêtre au premier plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MinecraftState {
    /// Aucune fenêtre Minecraft au premier plan.
    NotDetected,
    /// Minecraft au premier plan : filtré.
    Detected,
    /// Windows, 1.13 et plus au premier plan : signalé, jamais filtré (R2).
    Unsupported,
}

/// Statut de l'application, poussé à l'interface à chaque changement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Status {
    pub engine: EngineState,
    pub minecraft: MinecraftState,
    /// Version du jeu au premier plan (« 1.8.9 »), si elle est connue.
    pub minecraft_version: Option<String>,
    /// Le jeu au premier plan tourne en administrateur et pas le limiteur : Windows lui cache
    /// ses clics (UIPI), rien n'est filtré.
    pub game_out_of_reach: bool,
    /// Version plus récente trouvée, s'il y en a une.
    pub update: Option<UpdateInfo>,
}

/// Bouton de la souris.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Button {
    Left,
    Right,
}

/// Front d'un bouton dans la zone d'essai, horodaté par la fenêtre (`event.timeStamp`, en ms).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct TrialPress {
    pub button: Button,
    /// Vrai pour un appui, faux pour un relâchement.
    pub down: bool,
    pub t_ms: f64,
}

/// Raison d'une décision, telle que l'interface l'affiche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Reason {
    /// Transmis.
    Passed,
    /// Transmis au-dessus de la limite : le retirer aurait arrêté l'épée.
    KeptSwinging,
    /// Retiré : la limite est atteinte.
    Limit,
    /// Retiré : trop près du clic précédent (moins de 25 ms), en étant au-dessus de la limite.
    SameTick,
    /// Retiré : en trop dans une rafale au-dessus de la limite.
    Spread,
    /// Retiré par le debounce : trop près du clic précédent.
    Bounce,
    /// Transmis sans être compté : clic d'un logiciel.
    Injected,
}

/// Un appui, tel que l'interface le dessine.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Click {
    /// Numéro de l'appui, croissant.
    pub id: u32,
    /// Instant de l'appui, en millisecondes de session.
    pub t_ms: f64,
    pub reason: Reason,
}

/// CPS sur la dernière seconde glissante.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Cps {
    pub detected: u32,
    pub passed: u32,
    pub blocked: u32,
}

/// Instantané envoyé à 30 Hz au plus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Snapshot {
    /// Instant de l'instantané, en millisecondes depuis le lancement.
    pub t_ms: f64,
    pub cps: Cps,
    /// Appuis arrivés depuis l'instantané précédent, du plus ancien au plus récent.
    pub clicks: Vec<Click>,
}

/// Message poussé par l'hôte sur le canal ouvert par `subscribe_snapshots`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum HostMessage {
    Snapshot(Snapshot),
    Status(Status),
    /// Réglages changés hors de la fenêtre (menu de la zone de notification).
    Config(Config),
}

/// Système, pour les textes qui en dépendent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Platform {
    Windows,
    Linux,
    MacOs,
}

impl Platform {
    pub const CURRENT: Platform = if cfg!(windows) {
        Platform::Windows
    } else if cfg!(target_os = "macos") {
        Platform::MacOs
    } else {
        Platform::Linux
    };
}

/// Tout ce que l'interface doit savoir à l'ouverture (`get_state`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppState {
    pub config: Config,
    pub preferences: Preferences,
    pub status: Status,
    pub version: String,
    pub platform: Platform,
    /// Instant de la lecture, en millisecondes de session.
    pub t_ms: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limit(limit: u8) -> ConfigPatch {
        ConfigPatch {
            limit: Some(limit),
            ..ConfigPatch::default()
        }
    }

    fn debounce(ms: u8) -> ConfigPatch {
        ConfigPatch {
            debounce_ms: Some(ms),
            ..ConfigPatch::default()
        }
    }

    #[test]
    fn default_config_is_valid() {
        let c = Config::default();
        assert_eq!((c.mode, c.limit, c.debounce_ms), (Mode::Smart, 18, 10));
        assert_eq!(c.scope, Scope::Minecraft);
        assert!(c.left_button && !c.right_button);
        assert!(c.validate().is_ok());
    }

    #[test]
    fn patch_changes_only_given_fields() {
        let c = Config::default();
        assert_eq!(c.apply(&ConfigPatch::default()), Ok(c));
        assert_eq!(c.apply(&limit(17)), Ok(Config { limit: 17, ..c }));
    }

    #[test]
    fn bounds_are_checked() {
        let c = Config::default();
        for ok in [10, 15, 20] {
            assert!(c.apply(&limit(ok)).is_ok());
        }
        for bad in [0, 1, 9, 21, 255] {
            assert_eq!(c.apply(&limit(bad)).unwrap_err().field, "limit");
        }
        for ok in [0, 10, 20] {
            assert!(c.apply(&debounce(ok)).is_ok());
        }
        for bad in [21, 200] {
            assert_eq!(c.apply(&debounce(bad)).unwrap_err().field, "debounceMs");
        }
    }

    #[test]
    fn json_from_the_interface() {
        let patch: ConfigPatch = serde_json::from_str(r#"{"limit":17,"mode":"debounce"}"#).unwrap();
        assert_eq!((patch.limit, patch.mode), (Some(17), Some(Mode::Debounce)));
        // Champ inconnu, valeur hors type ou énumération inconnue : refusés avant toute validation.
        for bad in [
            r#"{"limt":17}"#,
            r#"{"limit":-1}"#,
            r#"{"limit":300}"#,
            r#"{"mode":"max"}"#,
        ] {
            assert!(serde_json::from_str::<ConfigPatch>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn host_message_is_tagged() {
        let msg = HostMessage::Status(Status {
            engine: EngineState::NeedsPermission,
            minecraft: MinecraftState::Detected,
            minecraft_version: None,
            game_out_of_reach: false,
            update: None,
        });
        assert_eq!(
            serde_json::to_string(&msg).unwrap(),
            r#"{"kind":"status","data":{"engine":"needsPermission","minecraft":"detected","minecraftVersion":null,"gameOutOfReach":false,"update":null}}"#
        );
    }
}
