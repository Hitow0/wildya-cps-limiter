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

/// Limite la plus basse réglable, en appuis par seconde.
pub const MIN_LIMIT: u8 = 1;
/// Limite la plus haute réglable : la limite du serveur.
pub const MAX_LIMIT: u8 = 20;
/// Limite proposée par défaut et recommandée dans l'interface.
pub const DEFAULT_LIMIT: u8 = 18;
/// Debounce le plus long réglable (D11).
pub const MAX_DEBOUNCE_MS: u8 = 10;
/// Fréquence maximale des instantanés envoyés à l'interface.
pub const SNAPSHOT_HZ: u32 = 30;

// La limite du contrat et celle du moteur doivent rester identiques.
const _: () = assert!(MAX_LIMIT as u32 == cps_engine::MAX_LIMIT);

/// Mode du limiteur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Mode {
    /// Smart CPS Limiter : fenêtre glissante, lissage et debounce.
    Smart,
    /// Aucun filtrage : les clics passent tous, l'interface prévient au-delà de 20 CPS.
    NoDebounce,
}

/// Niveau de lissage du mode Smart (D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Smoothing {
    /// Fenêtre seule.
    Off,
    /// Demi-tick et seau de 2 jetons.
    Standard,
    /// Demi-tick et seau de 1,5 jeton.
    Strong,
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
    /// Appuis transmis au plus par seconde glissante, de 1 à 20.
    pub limit: u8,
    pub smoothing: Smoothing,
    /// Écart minimal entre deux fronts du même bouton, de 0 à 10 ms (0 : désactivé).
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
            smoothing: Smoothing::Standard,
            debounce_ms: 0,
            scope: Scope::Minecraft,
            left_button: true,
            // Clic droit hors limitation par défaut (question Q4 ouverte).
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
    pub smoothing: Option<Smoothing>,
    #[ts(optional)]
    pub debounce_ms: Option<u8>,
    #[ts(optional)]
    pub scope: Option<Scope>,
    #[ts(optional)]
    pub left_button: Option<bool>,
    #[ts(optional)]
    pub right_button: Option<bool>,
}

/// Préférences de l'application : onglets Général et Comportement des paramètres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Preferences {
    /// Lancement à l'ouverture de la session Windows (clé Run), dans la zone de notification.
    /// Relu dans le registre à chaque lancement.
    pub autostart: bool,
    /// Fermer la fenêtre garde le limiteur actif dans la zone de notification ; sinon, il quitte.
    pub close_to_tray: bool,
    /// Lancement directement dans la zone de notification, sans fenêtre.
    pub start_minimized: bool,
    /// Le limiteur démarre activé ; sinon, désactivé.
    pub filter_on_launch: bool,
    /// Mode, limite et périmètre appliqués à chaque lancement et rétablis par « Réglages par
    /// défaut » ; le lissage, le debounce et les boutons gardent leur dernière valeur.
    pub default_mode: Mode,
    pub default_limit: u8,
    pub default_scope: Scope,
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
            filter_on_launch: true,
            default_mode: Mode::Smart,
            default_limit: DEFAULT_LIMIT,
            default_scope: Scope::Minecraft,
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
    pub filter_on_launch: Option<bool>,
    #[ts(optional)]
    pub default_mode: Option<Mode>,
    #[ts(optional)]
    pub default_limit: Option<u8>,
    #[ts(optional)]
    pub default_scope: Option<Scope>,
    #[ts(optional)]
    pub check_updates: Option<bool>,
}

impl Preferences {
    /// Applique une modification, ou renvoie le premier champ refusé sans rien changer.
    pub fn apply(&self, patch: &PreferencesPatch) -> Result<Preferences, ConfigError> {
        let next = Preferences {
            autostart: patch.autostart.unwrap_or(self.autostart),
            close_to_tray: patch.close_to_tray.unwrap_or(self.close_to_tray),
            start_minimized: patch.start_minimized.unwrap_or(self.start_minimized),
            filter_on_launch: patch.filter_on_launch.unwrap_or(self.filter_on_launch),
            default_mode: patch.default_mode.unwrap_or(self.default_mode),
            default_limit: patch.default_limit.unwrap_or(self.default_limit),
            default_scope: patch.default_scope.unwrap_or(self.default_scope),
            check_updates: patch.check_updates.unwrap_or(self.check_updates),
        };
        if !(MIN_LIMIT..=MAX_LIMIT).contains(&next.default_limit) {
            return Err(ConfigError::new(
                "defaultLimit",
                format!("La limite doit être comprise entre {MIN_LIMIT} et {MAX_LIMIT} CPS."),
            ));
        }
        Ok(next)
    }

    /// Réglages d'un lancement : ceux enregistrés, avec le mode, la limite et le périmètre par
    /// défaut.
    pub fn launch_config(&self, saved: &Config) -> Config {
        Config {
            mode: self.default_mode,
            limit: self.default_limit,
            scope: self.default_scope,
            ..*saved
        }
    }
}

/// État de la signature de l'exécutable, vérifiée par Windows.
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

/// Onglet À propos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct About {
    pub version: String,
    /// Version, commit et plateforme.
    pub build: String,
    pub signature: SignatureState,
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
            smoothing: patch.smoothing.unwrap_or(self.smoothing),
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
    /// Hook en cours d'installation.
    Starting,
    /// Filtrage actif.
    Active,
    /// Périmètre Minecraft et jeu absent du premier plan : rien n'est filtré ni enregistré.
    Idle,
    /// Hook muet alors que Raw Input voit des appuis : réinstallation en cours.
    Degraded,
    /// Installation ou réinstallation impossible.
    Error,
}

/// Ce que l'hôte sait de la fenêtre au premier plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MinecraftState {
    /// Aucune fenêtre Minecraft au premier plan.
    NotDetected,
    /// Fenêtre LWJGL 2 (1.7.10, 1.8.9) au premier plan : filtrée.
    Detected,
    /// Fenêtre GLFW (1.13 et plus) au premier plan : signalée, jamais filtrée (R2).
    Unsupported,
}

/// Statut de l'application, poussé à l'interface à chaque changement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Status {
    pub engine: EngineState,
    pub minecraft: MinecraftState,
    /// Exécutable du jeu au premier plan (« javaw.exe »), si Minecraft est détecté ou signalé.
    pub process: Option<String>,
    /// Version lue dans le titre de la fenêtre du jeu (« 1.8.9 »), si elle y figure.
    pub minecraft_version: Option<String>,
    /// L'application tourne en administrateur.
    pub elevated: bool,
    /// Un autre logiciel injecte des clics (D4).
    pub injected_clicks_seen: bool,
    /// Le jeu au premier plan tourne en administrateur et pas le limiteur : Windows lui cache
    /// ses clics (UIPI), rien n'est filtré.
    pub game_out_of_reach: bool,
    /// Réinstallations du hook depuis l'activation : chacune a pu laisser passer quelques clics
    /// sans filtre.
    pub hook_restores: u32,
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
    /// Transmis par le limiteur.
    Passed,
    /// Transmis sans filtre (No Debounce).
    Unfiltered,
    /// Bloqué : la limite est atteinte sur la seconde glissante.
    Limit,
    /// Bloqué par le lissage : même tick probable (moins de 25 ms).
    SameTick,
    /// Bloqué par le lissage : rafale trop serrée (seau vide).
    Burst,
    /// Bloqué par le debounce : rebond probable.
    Bounce,
    /// Ignoré : clic injecté par un logiciel.
    Injected,
}

/// Classe d'affichage d'une décision (les trois états du design system).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Outcome {
    Passed,
    Blocked,
    Ignored,
}

impl Reason {
    /// Classe d'affichage de la raison.
    pub fn outcome(self) -> Outcome {
        match self {
            Reason::Passed | Reason::Unfiltered => Outcome::Passed,
            Reason::Limit | Reason::SameTick | Reason::Burst | Reason::Bounce => Outcome::Blocked,
            Reason::Injected => Outcome::Ignored,
        }
    }
}

/// Un appui, tel que l'interface le dessine.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Click {
    /// Numéro de l'appui dans la session, à partir de 1 ; repart de 1 à la remise à zéro.
    pub id: u32,
    /// Instant de l'appui, en millisecondes depuis le début de la session.
    pub t_ms: f64,
    pub button: Button,
    pub reason: Reason,
    /// Écart avec l'appui précédent du même bouton, en millisecondes (absent pour le premier).
    pub gap_ms: Option<f64>,
    /// Appuis transmis par ce bouton sur la seconde glissante, celui-ci compris s'il est passé.
    /// 0 pour un clic injecté.
    pub transmitted: u8,
    /// Limite en vigueur au moment de la décision (0 pour un clic injecté).
    pub limit: u8,
    /// Debounce en vigueur au moment de la décision, en millisecondes.
    pub debounce_ms: f64,
    /// Rebond : écart avec le front précédent. Même tick : écart avec le dernier appui transmis.
    /// En millisecondes ; absent pour les autres raisons.
    pub cause_ms: Option<f64>,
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

/// Totaux de la session, remis à zéro par `reset_stats`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SessionTotals {
    pub detected: u32,
    pub passed: u32,
    pub blocked: u32,
    pub ignored: u32,
    /// Plus haut CPS détecté de la session.
    pub peak_cps: u32,
    /// Enregistrements perdus parce que la file du hook était pleine (décisions appliquées quand même).
    pub dropped_records: u32,
    /// Début de la session (lancement ou dernière remise à zéro), en millisecondes de session.
    pub started_ms: f64,
    /// Temps passé dans le hook, pour le diagnostic et les mesures de performance. Non affiché.
    pub hook: HookTiming,
}

/// Temps passé dans le callback du hook depuis la dernière activation, de l'entrée à la décision.
/// Seuls les appuis et relâchements examinés sont mesurés.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HookTiming {
    /// Appels mesurés.
    pub calls: u32,
    /// Borne haute de la case du 50e centile, en nanosecondes.
    pub p50_ns: u32,
    /// Borne haute de la case du 99e centile, en nanosecondes.
    pub p99_ns: u32,
    pub max_ns: u32,
    /// Appels de plus d'une milliseconde.
    pub over_1ms: u32,
    /// Appels de plus de 200 ms : décision possiblement ignorée par Windows.
    pub slow_callbacks: u32,
}

/// Instantané envoyé à 30 Hz au plus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Snapshot {
    /// Instant de l'instantané, en millisecondes depuis le début de la session.
    pub t_ms: f64,
    pub cps: Cps,
    /// Appuis arrivés depuis l'instantané précédent, du plus ancien au plus récent.
    pub clicks: Vec<Click>,
    pub totals: SessionTotals,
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

/// Tout ce que l'interface doit savoir à l'ouverture (`get_state`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppState {
    pub config: Config,
    pub preferences: Preferences,
    pub status: Status,
    pub totals: SessionTotals,
    pub version: String,
    /// Instant de la lecture, en millisecondes de session.
    pub t_ms: f64,
    /// Heure Unix (ms) de l'instant 0 de la session : pour afficher l'heure d'un appui.
    pub origin_epoch_ms: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_the_adr() {
        let c = Config::default();
        assert_eq!(c.mode, Mode::Smart);
        assert_eq!(c.limit, 18);
        assert_eq!(c.smoothing, Smoothing::Standard);
        assert_eq!(c.debounce_ms, 0);
        assert_eq!(c.scope, Scope::Minecraft);
        assert!(c.left_button);
        assert!(!c.right_button);
        assert!(c.validate().is_ok());
    }

    #[test]
    fn empty_patch_changes_nothing() {
        let c = Config::default();
        assert_eq!(c.apply(&ConfigPatch::default()), Ok(c));
    }

    #[test]
    fn patch_changes_only_given_fields() {
        let c = Config::default();
        let next = c
            .apply(&ConfigPatch {
                limit: Some(17),
                right_button: Some(true),
                ..ConfigPatch::default()
            })
            .unwrap();
        assert_eq!(next.limit, 17);
        assert!(next.right_button);
        assert_eq!(
            Config {
                limit: c.limit,
                right_button: c.right_button,
                ..next
            },
            c
        );
    }

    #[test]
    fn limit_bounds() {
        let c = Config::default();
        for ok in [1, 10, 20] {
            assert!(
                c.apply(&ConfigPatch {
                    limit: Some(ok),
                    ..ConfigPatch::default()
                })
                .is_ok()
            );
        }
        for bad in [0, 21, 255] {
            let err = c
                .apply(&ConfigPatch {
                    limit: Some(bad),
                    ..ConfigPatch::default()
                })
                .unwrap_err();
            assert_eq!(err.field, "limit");
        }
    }

    #[test]
    fn debounce_bounds() {
        let c = Config::default();
        for ok in [0, 5, 10] {
            assert!(
                c.apply(&ConfigPatch {
                    debounce_ms: Some(ok),
                    ..ConfigPatch::default()
                })
                .is_ok()
            );
        }
        for bad in [11, 200] {
            let err = c
                .apply(&ConfigPatch {
                    debounce_ms: Some(bad),
                    ..ConfigPatch::default()
                })
                .unwrap_err();
            assert_eq!(err.field, "debounceMs");
        }
    }

    #[test]
    fn json_from_the_interface() {
        let patch: ConfigPatch =
            serde_json::from_str(r#"{"limit":17,"mode":"noDebounce"}"#).unwrap();
        assert_eq!(patch.limit, Some(17));
        assert_eq!(patch.mode, Some(Mode::NoDebounce));
        // Champ inconnu, valeur hors type ou énumération inconnue : refusés avant toute validation.
        assert!(serde_json::from_str::<ConfigPatch>(r#"{"limt":17}"#).is_err());
        assert!(serde_json::from_str::<ConfigPatch>(r#"{"limit":-1}"#).is_err());
        assert!(serde_json::from_str::<ConfigPatch>(r#"{"limit":300}"#).is_err());
        assert!(serde_json::from_str::<ConfigPatch>(r#"{"smoothing":"max"}"#).is_err());
    }

    #[test]
    fn reasons_map_to_three_outcomes() {
        assert_eq!(Reason::Passed.outcome(), Outcome::Passed);
        assert_eq!(Reason::Unfiltered.outcome(), Outcome::Passed);
        for r in [
            Reason::Limit,
            Reason::SameTick,
            Reason::Burst,
            Reason::Bounce,
        ] {
            assert_eq!(r.outcome(), Outcome::Blocked);
        }
        assert_eq!(Reason::Injected.outcome(), Outcome::Ignored);
    }

    #[test]
    fn host_message_is_tagged() {
        let msg = HostMessage::Status(Status {
            engine: EngineState::Idle,
            minecraft: MinecraftState::Detected,
            process: Some("javaw.exe".to_owned()),
            minecraft_version: None,
            elevated: false,
            injected_clicks_seen: false,
            game_out_of_reach: false,
            hook_restores: 0,
            update: None,
        });
        let json = serde_json::to_string(&msg).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"status","data":{"engine":"idle","minecraft":"detected","process":"javaw.exe","minecraftVersion":null,"elevated":false,"injectedClicksSeen":false,"gameOutOfReach":false,"hookRestores":0,"update":null}}"#
        );
    }
}
