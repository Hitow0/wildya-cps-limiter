import { isConfigError } from '../services/host';
import type {
  About,
  AppState,
  Button,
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

/** Ce que l'interface sait de l'hôte, remplacé en bloc à chaque message. */
export interface HostView {
  config: Config;
  preferences: Preferences;
  status: Status;
  version: string;
  platform: Platform;
  cps: Cps;
  /** Instant hôte du dernier instantané, en millisecondes de session. */
  hostT: number;
  /** Instant local (`performance.now()`) de sa réception. */
  receivedAt: number;
  /** Appuis récents, en jeu puis dans la zone d'essai. */
  clicks: readonly Click[];
  trial: readonly Click[];
  /** Dernière commande refusée, à montrer au joueur. */
  problem: string | null;
}

/** Les appels à l'hôte dont le magasin a besoin (le service `host`, ou un double en test). */
export interface HostApi {
  getState: () => Promise<AppState>;
  setConfig: (patch: ConfigPatch) => Promise<Config>;
  setEnabled: (enabled: boolean) => Promise<Status>;
  setPreferences: (patch: PreferencesPatch) => Promise<Preferences>;
  trialPress: (press: TrialPress) => Promise<Reason | null>;
  requestPermission: () => Promise<undefined>;
  relaunchElevated: () => Promise<undefined>;
  getAbout: () => Promise<About>;
  openWebsite: () => Promise<undefined>;
  checkUpdate: () => Promise<UpdateInfo | null>;
  installUpdate: () => Promise<undefined>;
  openReleaseNotes: (next: boolean) => Promise<undefined>;
  subscribe: (onMessage: (message: HostMessage) => void) => Promise<void>;
}

const NO_CPS: Cps = { detected: 0, passed: 0, blocked: 0 };

/** Durée affichée par le graphe, et un peu plus pour les barres qui sortent. */
export const GRAPH_MS = 4000;
const KEEP_MS = GRAPH_MS + 1000;

const REMOVED: readonly Reason[] = ['limit', 'sameTick', 'spread', 'bounce'];

/** Le limiteur a retiré cet appui. */
export function isRemoved(click: Click): boolean {
  return REMOVED.includes(click.reason);
}

/** CPS de la dernière seconde : ceux de la zone d'essai si elle vient de servir. */
export function shownCps(view: HostView, now: number): Cps {
  const last = view.trial.filter((c) => c.tMs > now - 1000);
  if (last.length === 0) {
    return view.cps;
  }
  const blocked = last.filter(isRemoved).length;
  return { detected: last.length, passed: last.length - blocked, blocked };
}

/**
 * Magasin de l'état de l'hôte, lu par `useSyncExternalStore`. Un seul magasin par fenêtre : il
 * s'abonne au canal de l'hôte une fois, puis remplace sa vue à chaque message.
 */
export class HostStore {
  private view: HostView | null = null;
  private readonly listeners = new Set<() => void>();
  private starting: Promise<void> | null = null;
  private trialQueue: Promise<unknown> = Promise.resolve();
  private trialId = 0;

  constructor(readonly api: HostApi) {}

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
    const { tMs, ...state } = await this.api.getState();
    this.view = {
      ...state,
      cps: NO_CPS,
      hostT: tMs,
      receivedAt: performance.now(),
      clicks: [],
      trial: [],
      problem: null,
    };
    this.update({});
    await this.api.subscribe(this.onMessage);
  }

  /** Instant hôte estimé, en millisecondes de session, pour un instant local. */
  hostNow(now = performance.now()): number {
    return this.view ? this.view.hostT + (now - this.view.receivedAt) : 0;
  }

  readonly onMessage = (message: HostMessage): void => {
    switch (message.kind) {
      case 'status':
        this.update({ status: message.data });
        break;
      case 'config':
        this.update({ config: message.data });
        break;
      case 'snapshot': {
        const { tMs, cps, clicks } = message.data;
        const kept = (this.view?.clicks ?? []).filter((c) => c.tMs >= tMs - KEEP_MS);
        this.update({
          cps,
          hostT: tMs,
          receivedAt: performance.now(),
          clicks: kept.concat(clicks),
        });
      }
    }
  };

  /** Attend une commande ; un refus devient le problème affiché. Vrai si elle a réussi. */
  private async run<T>(command: Promise<T>, done?: (value: T) => Partial<HostView>) {
    try {
      const value = await command;
      this.update({ problem: null, ...done?.(value) });
      return true;
    } catch (error) {
      this.update({ problem: isConfigError(error) ? error.message : String(error) });
      return false;
    }
  }

  setConfig(patch: ConfigPatch) {
    return this.run(this.api.setConfig(patch), (config) => ({ config }));
  }

  setEnabled(enabled: boolean) {
    return this.run(this.api.setEnabled(enabled), (status) => ({ status }));
  }

  setPreferences(patch: PreferencesPatch) {
    return this.run(this.api.setPreferences(patch), (preferences) => ({ preferences }));
  }

  requestPermission() {
    return this.run(this.api.requestPermission());
  }

  relaunchElevated() {
    return this.run(this.api.relaunchElevated());
  }

  installUpdate() {
    return this.run(this.api.installUpdate());
  }

  openReleaseNotes(next: boolean) {
    return this.run(this.api.openReleaseNotes(next));
  }

  openWebsite() {
    return this.run(this.api.openWebsite());
  }

  hideProblem(): void {
    this.update({ problem: null });
  }

  /**
   * Zone d'essai : les fronts partent un par un, dans l'ordre, pour que le moteur d'essai les voie
   * comme il verrait les vrais. `at` : instant de l'événement (`event.timeStamp`), pour le moteur ;
   * la barre, elle, est placée à l'instant de l'appel.
   */
  trialPress(button: Button, down: boolean, at: number): Promise<void> {
    const tMs = this.hostNow();
    const next = this.trialQueue.then(async () => {
      const reason = await this.api.trialPress({ button, down, tMs: at });
      if (reason) {
        this.trialId -= 1;
        const kept = (this.view?.trial ?? []).filter((c) => c.tMs >= tMs - KEEP_MS);
        this.update({ trial: [...kept, { id: this.trialId, tMs, reason }] });
      }
    });
    this.trialQueue = next.catch((error: unknown) => {
      this.update({ problem: String(error) });
    });
    return next.catch(() => undefined);
  }

  private update(change: Partial<HostView>): void {
    if (!this.view) {
      return;
    }
    this.view = { ...this.view, ...change };
    for (const listener of this.listeners) {
      listener();
    }
  }
}
