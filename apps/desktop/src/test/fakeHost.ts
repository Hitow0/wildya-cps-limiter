import type { HostApi } from '../state/hostStore';
import type {
  AppState,
  Click,
  Config,
  ConfigPatch,
  HostMessage,
  SessionTotals,
  Status,
} from '../types/contract';

export const DEFAULT_CONFIG: Config = {
  mode: 'smart',
  limit: 18,
  smoothing: 'standard',
  debounceMs: 0,
  scope: 'minecraft',
  leftButton: true,
  rightButton: false,
};

export const NO_TOTALS: SessionTotals = {
  detected: 0,
  passed: 0,
  blocked: 0,
  ignored: 0,
  peakCps: 0,
  droppedRecords: 0,
};

export function status(engine: Status['engine'], extra: Partial<Status> = {}): Status {
  return { engine, minecraft: 'notDetected', elevated: false, injectedClicksSeen: false, ...extra };
}

export function click(
  tMs: number,
  reason: Click['reason'] = 'passed',
  gapMs: number | null = null,
): Click {
  return { tMs, button: 'left', reason, gapMs };
}

/** Hôte factice : répond aux commandes et laisse le test pousser des messages. */
export class FakeHost implements HostApi {
  config: Config = { ...DEFAULT_CONFIG };
  status: Status = status('idle');
  totals: SessionTotals = { ...NO_TOTALS };
  calls: string[] = [];
  private listener: ((message: HostMessage) => void) | null = null;

  getState = (): Promise<AppState> =>
    Promise.resolve({
      config: this.config,
      status: this.status,
      totals: this.totals,
      version: '1.0.0',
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
