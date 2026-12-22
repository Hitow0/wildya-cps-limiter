import type { HostApi } from '../state/hostStore';
import type {
  About,
  AppState,
  Click,
  Config,
  ConfigPatch,
  Cps,
  HostMessage,
  Platform,
  Preferences,
  PreferencesPatch,
  Reason,
  Status,
  TrialPress,
  UpdateInfo,
} from '../types/contract';

export function status(engine: Status['engine'], extra: Partial<Status> = {}): Status {
  return {
    engine,
    minecraft: 'notDetected',
    minecraftVersion: null,
    gameOutOfReach: false,
    update: null,
    ...extra,
  };
}

let nextId = 0;

export function click(tMs: number, reason: Click['reason'] = 'passed'): Click {
  nextId += 1;
  return { id: nextId, tMs, reason };
}

export function snapshot(tMs: number, clicks: Click[], cps: Partial<Cps> = {}): HostMessage {
  return {
    kind: 'snapshot',
    data: { tMs, clicks, cps: { detected: 0, passed: 0, blocked: 0, ...cps } },
  };
}

/** Hôte factice : répond aux commandes et laisse le test pousser des messages. */
export class FakeHost implements HostApi {
  config: Config = {
    mode: 'smart',
    limit: 18,
    debounceMs: 10,
    scope: 'minecraft',
    leftButton: true,
    rightButton: false,
  };
  preferences: Preferences = {
    autostart: false,
    startMinimized: false,
    closeToTray: true,
    checkUpdates: true,
  };
  about: About = {
    version: '1.0.0',
    build: '1.0.0+3f2a9c1 · Windows x64',
    signature: 'unsigned',
    signer: null,
  };
  status: Status = status('idle');
  platform: Platform = 'windows';
  /** Instant hôte renvoyé par `getState`. */
  tMs = 0;
  calls: string[] = [];
  private listener: ((message: HostMessage) => void) | null = null;

  getState = (): Promise<AppState> =>
    Promise.resolve({
      config: this.config,
      preferences: this.preferences,
      status: this.status,
      version: '1.0.0',
      platform: this.platform,
      tMs: this.tMs,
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

  requestPermission = (): Promise<undefined> => {
    this.calls.push('requestPermission');
    return Promise.resolve(undefined);
  };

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

  subscribe = (onMessage: (message: HostMessage) => void): Promise<void> => {
    this.listener = onMessage;
    return Promise.resolve();
  };

  emit(message: HostMessage): void {
    this.listener?.(message);
  }
}
