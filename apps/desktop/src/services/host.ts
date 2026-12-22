import { Channel, invoke } from '@tauri-apps/api/core';
import type {
  About,
  AppState,
  Config,
  ConfigError,
  ConfigPatch,
  HostMessage,
  Preferences,
  PreferencesPatch,
  Reason,
  Status,
  TrialPress,
  UpdateInfo,
} from '../types/contract';

/**
 * Seul point de contact avec l'hôte Tauri. Les noms et les arguments suivent le contrat
 * d'OVERVIEW.md ; les types viennent de Rust.
 */
export const host = {
  /** Réglages et statut, à l'ouverture de la fenêtre. */
  getState: () => invoke<AppState>('get_state'),

  /** Valide côté Rust ; en cas de refus, la promesse est rejetée avec un {@link ConfigError}. */
  setConfig: (patch: ConfigPatch) => invoke<Config>('set_config', { patch }),

  setEnabled: (enabled: boolean) => invoke<Status>('set_enabled', { enabled }),

  /** Valide côté Rust ; un refus (démarrage automatique) rejette un {@link ConfigError}. */
  setPreferences: (patch: PreferencesPatch) => invoke<Preferences>('set_preferences', { patch }),

  /** Version, build et, sous Windows, signature de l'exécutable. */
  getAbout: () => invoke<About>('get_about'),

  /** Ouvre le site officiel dans le navigateur par défaut. */
  openWebsite: () => invoke<undefined>('open_website'),

  /**
   * Cherche une version plus récente et, pour une installation, la télécharge ; `null` : à jour.
   * Rejetée avec un message si GitHub ne répond pas ou si la signature est refusée.
   */
  checkUpdate: () => invoke<UpdateInfo | null>('check_update'),

  /** Installe la mise à jour prête ; le limiteur se ferme puis se relance. */
  installUpdate: () => invoke<undefined>('install_update'),

  /** Page de la version installée, ou de la version trouvée si `next`. */
  openReleaseNotes: (next: boolean) => invoke<undefined>('open_release_notes', { next }),

  /** Zone d'essai : raison de l'appui selon les réglages en vigueur, `null` pour un relâchement. */
  trialPress: (press: TrialPress) => invoke<Reason | null>('trial_press', { press }),

  /**
   * Ouvre le canal de l'hôte : le statut arrive tout de suite, puis les instantanés à 30 Hz au
   * plus. Le canal se ferme avec la fenêtre.
   */
  subscribe: async (onMessage: (message: HostMessage) => void): Promise<void> => {
    const channel = new Channel<HostMessage>();
    channel.onmessage = onMessage;
    await invoke('subscribe_snapshots', { channel });
  },

  /** Linux et macOS : demande au système le droit de filtrer la souris. */
  requestPermission: () => invoke<undefined>('request_permission'),

  /** Windows : relance en administrateur ; rejetée avec un message si le joueur refuse dans Windows. */
  relaunchElevated: () => invoke<undefined>('relaunch_elevated'),
};

/** Vrai si une erreur rejetée par `setConfig` est un refus de validation. */
export function isConfigError(error: unknown): error is ConfigError {
  return (
    typeof error === 'object' &&
    error !== null &&
    typeof (error as Record<string, unknown>).field === 'string' &&
    typeof (error as Record<string, unknown>).message === 'string'
  );
}
