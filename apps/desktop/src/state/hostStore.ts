import type {
  About,
  AppState,
  Click,
  Config,
  ConfigPatch,
  Cps,
  HostMessage,
  Preferences,
  PreferencesPatch,
  Reason,
  SessionTotals,
  Status,
  TrialPress,
  UpdateInfo,
} from '../types/contract';

/** Ce que l'interface sait de l'hôte, remplacé en bloc à chaque message. */
export interface HostView {
  config: Config;
  preferences: Preferences;
  status: Status;
  totals: SessionTotals;
  version: string;
  /** Heure Unix (ms) de l'instant 0 de la session. */
  originEpochMs: number;
  cps: Cps;
  /** Instant hôte du dernier instantané, en millisecondes de session. */
  hostT: number;
  /** Instant local (`performance.now()`) de sa réception. */
  receivedAt: number;
  /** Appuis récents, du plus ancien au plus récent, limités à la durée gardée. */
  clicks: readonly Click[];
}

/** Les appels à l'hôte dont le magasin a besoin (le service `host`, ou un double en test). */
export interface HostApi {
  getState: () => Promise<AppState>;
  setConfig: (patch: ConfigPatch) => Promise<Config>;
  setEnabled: (enabled: boolean) => Promise<Status>;
  resetStats: () => Promise<SessionTotals>;
  trialPress: (press: TrialPress) => Promise<Reason | null>;
  setPreferences: (patch: PreferencesPatch) => Promise<Preferences>;
  getAbout: () => Promise<About>;
  openWebsite: () => Promise<undefined>;
  checkUpdate: () => Promise<UpdateInfo | null>;
  installUpdate: () => Promise<undefined>;
  openReleaseNotes: (next: boolean) => Promise<undefined>;
  relaunchElevated: () => Promise<undefined>;
  subscribe: (onMessage: (message: HostMessage) => void) => Promise<void>;
}

const NO_CPS: Cps = { detected: 0, passed: 0, blocked: 0 };

function sameCps(a: Cps, b: Cps): boolean {
  return a.detected === b.detected && a.passed === b.passed && a.blocked === b.blocked;
}

/** Le temps passé dans le hook (`hook`) n'est pas affiché : il ne provoque pas de rendu. */
function sameTotals(a: SessionTotals, b: SessionTotals): boolean {
  return (
    a.detected === b.detected &&
    a.passed === b.passed &&
    a.blocked === b.blocked &&
    a.ignored === b.ignored &&
    a.peakCps === b.peakCps &&
    a.droppedRecords === b.droppedRecords &&
    a.startedMs === b.startedMs
  );
}

/** Durée d'historique gardée par défaut (réglage « Conservation de l'historique », WCL-028). */
export const DEFAULT_KEEP_MS = 120_000;

/**
 * Magasin de l'état de l'hôte, lu par `useSyncExternalStore`. Un seul magasin par fenêtre : il
 * s'abonne au canal de l'hôte une fois, puis remplace sa vue à chaque message.
 */
export class HostStore {
  private view: HostView | null = null;
  private readonly listeners = new Set<() => void>();
  private keepMs = DEFAULT_KEEP_MS;
  private starting: Promise<void> | null = null;

  constructor(private readonly api: HostApi) {}

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  /** Vue courante ; `null` tant que l'état initial n'est pas arrivé. */
  readonly getView = (): HostView | null => this.view;

  /**
   * Charge l'état initial puis s'abonne au canal, une seule fois : un second appel (effet rejoué
   * par le mode strict de React) renvoie le même démarrage au lieu d'ouvrir un second canal, qui
   * doublerait chaque appui.
   */
  start(): Promise<void> {
    this.starting ??= this.load();
    return this.starting;
  }

  private async load(): Promise<void> {
    const state = await this.api.getState();
    this.set({
      config: state.config,
      preferences: state.preferences,
      status: state.status,
      totals: state.totals,
      version: state.version,
      originEpochMs: state.originEpochMs,
      cps: NO_CPS,
      hostT: state.tMs,
      receivedAt: performance.now(),
      clicks: [],
    });
    await this.api.subscribe(this.onMessage);
  }

  /** Instant hôte estimé maintenant, en millisecondes de session. */
  hostNow(now = performance.now()): number {
    const view = this.view;
    return view ? view.hostT + (now - view.receivedAt) : 0;
  }

  readonly onMessage = (message: HostMessage): void => {
    const view = this.view;
    if (!view) {
      return;
    }
    if (message.kind === 'status') {
      this.set({ ...view, status: message.data });
      return;
    }
    if (message.kind === 'config') {
      this.set({ ...view, config: message.data });
      return;
    }
    const snap = message.data;
    const horizon = snap.tMs - this.keepMs;
    let clicks = view.clicks;
    if (snap.clicks.length > 0 || (clicks.length > 0 && (clicks[0]?.tMs ?? 0) < horizon)) {
      const kept = clicks.filter((c) => c.tMs >= horizon);
      clicks = snap.clicks.length > 0 ? kept.concat(snap.clicks) : kept;
    }
    // Mêmes valeurs, même objet : un composant qui ne lit que les CPS ne rend pas pour rien.
    this.set({
      ...view,
      cps: sameCps(view.cps, snap.cps) ? view.cps : snap.cps,
      totals: sameTotals(view.totals, snap.totals) ? view.totals : snap.totals,
      hostT: snap.tMs,
      receivedAt: performance.now(),
      clicks,
    });
  };

  async setConfig(patch: ConfigPatch): Promise<Config> {
    const config = await this.api.setConfig(patch);
    if (this.view) {
      this.set({ ...this.view, config });
    }
    return config;
  }

  async setEnabled(enabled: boolean): Promise<Status> {
    const status = await this.api.setEnabled(enabled);
    if (this.view) {
      this.set({ ...this.view, status });
    }
    return status;
  }

  /** Remet les totaux à zéro et vide l'historique affiché. */
  async resetStats(): Promise<SessionTotals> {
    const totals = await this.api.resetStats();
    if (this.view) {
      this.set({ ...this.view, totals, cps: NO_CPS, clicks: [] });
    }
    return totals;
  }

  async setPreferences(patch: PreferencesPatch): Promise<Preferences> {
    const preferences = await this.api.setPreferences(patch);
    if (this.view) {
      this.set({ ...this.view, preferences });
    }
    return preferences;
  }

  relaunchElevated(): Promise<undefined> {
    return this.api.relaunchElevated();
  }

  getAbout(): Promise<About> {
    return this.api.getAbout();
  }

  openWebsite(): Promise<undefined> {
    return this.api.openWebsite();
  }

  checkUpdate(): Promise<UpdateInfo | null> {
    return this.api.checkUpdate();
  }

  installUpdate(): Promise<undefined> {
    return this.api.installUpdate();
  }

  openReleaseNotes(next: boolean): Promise<undefined> {
    return this.api.openReleaseNotes(next);
  }

  /** Durée d'historique gardée ; l'excédent part au prochain instantané. */
  setKeepMs(ms: number): void {
    this.keepMs = ms;
  }

  private trialQueue: Promise<unknown> = Promise.resolve();

  /**
   * Zone d'essai : les fronts partent un par un, dans l'ordre, pour que le moteur d'essai les
   * voie comme le hook verrait les vrais. Un échec ne bloque pas les suivants.
   */
  trialPress(press: TrialPress): Promise<Reason | null> {
    const next = this.trialQueue.then(() => this.api.trialPress(press));
    this.trialQueue = next.catch(() => undefined);
    return next;
  }

  private set(view: HostView): void {
    this.view = view;
    for (const listener of this.listeners) {
      listener();
    }
  }
}
