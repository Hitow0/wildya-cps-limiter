import { DEFAULT_CONFIG } from '../state/derive';
import type { HostApi } from '../state/hostStore';
import type {
  About,
  AppState,
  Click,
  Config,
  ConfigPatch,
  HostMessage,
  Preferences,
  PreferencesPatch,
  Reason,
  SessionTotals,
  Status,
  TrialPress,
  UpdateInfo,
} from '../types/contract';

export { DEFAULT_CONFIG };

export const DEFAULT_PREFERENCES: Preferences = {
  autostart: false,
  closeToTray: true,
  startMinimized: false,
  filterOnLaunch: true,
  defaultMode: 'smart',
  defaultLimit: 18,
  defaultScope: 'minecraft',
  checkUpdates: true,
};

export const NO_TOTALS: SessionTotals = {
  detected: 0,
  passed: 0,
  blocked: 0,
  ignored: 0,
  peakCps: 0,
  droppedRecords: 0,
  startedMs: 0,
  hook: { calls: 0, p50Ns: 0, p99Ns: 0, maxNs: 0, over1ms: 0, slowCallbacks: 0 },
};

export function status(engine: Status['engine'], extra: Partial<Status> = {}): Status {
  return {
    engine,
    minecraft: 'notDetected',
    process: null,
    minecraftVersion: null,
    elevated: false,
    injectedClicksSeen: false,
    gameOutOfReach: false,
    hookRestores: 0,
    update: null,
    ...extra,
  };
}

let nextId = 0;

/** Un appui du bouton gauche ; les détails de décision par défaut sont ceux d'un appui transmis. */
export function click(
  tMs: number,
  reason: Click['reason'] = 'passed',
  extra: Partial<Click> = {},
): Click {
  nextId += 1;
  return {
    id: nextId,
    tMs,
    button: 'left',
    reason,
    gapMs: null,
    transmitted: 1,
    limit: 18,
    debounceMs: 0,
    causeMs: null,
    ...extra,
  };
}

/** Hôte factice : répond aux commandes et laisse le test pousser des messages. */
export class FakeHost implements HostApi {
  config: Config = { ...DEFAULT_CONFIG };
  preferences: Preferences = { ...DEFAULT_PREFERENCES };
  about: About = {
    version: '1.0.0',
    build: '1.0.0+3f2a9c1 · Windows x64',
    signature: 'unsigned',
    signer: null,
  };
  status: Status = status('idle');
  totals: SessionTotals = { ...NO_TOTALS };
  /** Instant hôte renvoyé par `getState`. */
  tMs = 0;
  calls: string[] = [];
  private listener: ((message: HostMessage) => void) | null = null;

  getState = (): Promise<AppState> =>
    Promise.resolve({
      config: this.config,
      preferences: this.preferences,
      status: this.status,
      totals: this.totals,
      version: '1.0.0',
      tMs: this.tMs,
      originEpochMs: Date.UTC(2026, 11, 12, 13, 0, 0),
    });

  setConfig = (patch: ConfigPatch): Promise<Config> => {
    this.calls.push(`setConfig ${JSON.stringify(patch)}`);
    this.config = { ...this.config, ...patch };
    return Promise.resolve(this.config);
  };

  setEnabled = (enabled: boolean): Promise<Status> => {
    this.calls.push(`setEnabled ${String(enabled)}`);
    this.status = status(enabled ? 'idle' : 'stopped');
    return Promise.resolve(this.status);
  };

  setPreferences = (patch: PreferencesPatch): Promise<Preferences> => {
    this.calls.push(`setPreferences ${JSON.stringify(patch)}`);
    this.preferences = { ...this.preferences, ...patch };
    return Promise.resolve(this.preferences);
  };

  getAbout = (): Promise<About> => Promise.resolve(this.about);

  relaunchElevated = (): Promise<undefined> => {
    this.calls.push('relaunchElevated');
    return Promise.resolve(undefined);
  };

  openWebsite = (): Promise<undefined> => {
    this.calls.push('openWebsite');
    return Promise.resolve(undefined);
  };

  /** Réponse de « Vérifier les mises à jour ». */
  updateFound: UpdateInfo | null = null;

  checkUpdate = (): Promise<UpdateInfo | null> => {
    this.calls.push('checkUpdate');
    return Promise.resolve(this.updateFound);
  };

  installUpdate = (): Promise<undefined> => {
    this.calls.push('installUpdate');
    return Promise.resolve(undefined);
  };

  openReleaseNotes = (next: boolean): Promise<undefined> => {
    this.calls.push(`openReleaseNotes ${String(next)}`);
    return Promise.resolve(undefined);
  };

  /** Fronts reçus par la zone d'essai, et la raison qu'elle rend pour un appui. */
  trials: TrialPress[] = [];
  trialReason: (press: TrialPress) => Reason = () => 'passed';

  trialPress = (press: TrialPress): Promise<Reason | null> => {
    this.trials.push(press);
    return Promise.resolve(press.down ? this.trialReason(press) : null);
  };

  resetStats = (): Promise<SessionTotals> => {
    this.calls.push('resetStats');
    this.totals = { ...NO_TOTALS };
    return Promise.resolve(this.totals);
  };

  subscribe = (onMessage: (message: HostMessage) => void): Promise<void> => {
    this.listener = onMessage;
    return Promise.resolve();
  };

  emit(message: HostMessage): void {
    this.listener?.(message);
  }
}
