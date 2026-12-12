import type { PillTone } from '../components/ui/Pill';
import type { Messages } from '../i18n';
import type { Config, Cps, Preferences, Status } from '../types/contract';

/** Limite du serveur Wildya, en CPS. */
export const SERVER_LIMIT = 20;

/** Limite recommandée : 2 CPS de marge sous le serveur. */
export const RECOMMENDED_LIMIT = 18;

/** Réglages par défaut du limiteur, identiques à `Config::default()` côté Rust (contract.rs). */
export const DEFAULT_CONFIG: Config = {
  mode: 'smart',
  limit: RECOMMENDED_LIMIT,
  smoothing: 'standard',
  debounceMs: 0,
  scope: 'minecraft',
  leftButton: true,
  rightButton: false,
};

/**
 * Réglages rétablis par « Réglages par défaut » : mode, limite et périmètre des préférences
 * (ceux de chaque lancement), le reste comme `Config::default()`.
 */
export function defaultConfig(preferences: Preferences): Config {
  return {
    ...DEFAULT_CONFIG,
    mode: preferences.defaultMode,
    limit: preferences.defaultLimit,
    scope: preferences.defaultScope,
  };
}

/** Vrai si les réglages sont ceux que « Réglages par défaut » rétablirait. */
export function isDefaultConfig(config: Config, preferences: Preferences): boolean {
  const d = defaultConfig(preferences);
  return (Object.keys(d) as (keyof Config)[]).every((k) => config[k] === d[k]);
}

/** Ce qui décide de l'affichage d'un état : limiteur coupé, en veille, sans filtre, en limitation… */
export type Phase =
  'off' | 'starting' | 'error' | 'idle' | 'degraded' | 'noFilter' | 'limiting' | 'active';

/** Phase affichée, d'après le statut, le mode et les CPS de la dernière seconde. */
export function phaseOf(status: Status, config: Config, cps: Cps): Phase {
  switch (status.engine) {
    case 'stopped':
      return 'off';
    case 'starting':
      return 'starting';
    case 'error':
      return 'error';
    case 'idle':
      return 'idle';
    case 'degraded':
      return 'degraded';
    case 'active':
      if (config.mode === 'noDebounce') {
        return 'noFilter';
      }
      return cps.blocked > 0 ? 'limiting' : 'active';
  }
}

/** Le limiteur observe les clics : actif ou en réinstallation. */
export function isWatching(status: Status): boolean {
  return status.engine === 'active' || status.engine === 'degraded';
}

/** No Debounce et plus de 20 appuis transmis dans la dernière seconde. */
export function isOverServer(config: Config, cps: Cps): boolean {
  return config.mode === 'noDebounce' && cps.passed > SERVER_LIMIT;
}

/** Pastille du CPS actuel : libellé et ton, d'après la phase et la dernière seconde. */
export function pillOf(
  phase: Phase,
  config: Config,
  cps: Cps,
  t: Messages,
): { tone: PillTone; label: string } {
  const p = t.dashboard.pill;
  switch (phase) {
    case 'off':
      return { tone: 'neutral', label: p.off };
    case 'starting':
      return { tone: 'muted', label: p.starting };
    case 'error':
      return { tone: 'danger', label: p.error };
    case 'idle':
      return { tone: 'warn', label: p.idle };
    case 'degraded':
      return { tone: 'warn', label: p.degraded };
    case 'noFilter':
      return isOverServer(config, cps)
        ? { tone: 'danger', label: p.over }
        : { tone: 'warn', label: p.noFilter };
    case 'limiting':
      return { tone: 'danger', label: p.limiting };
    case 'active':
      return cps.detected > 0
        ? { tone: 'info', label: p.under }
        : { tone: 'muted', label: p.waiting };
  }
}

/** Ligne d'état sous le titre. */
export function headLine(status: Status, config: Config, t: Messages): string {
  const h = t.dashboard.head;
  const version = status.minecraftVersion ?? '';
  switch (status.engine) {
    case 'stopped':
      return h.off;
    case 'starting':
      return h.starting;
    case 'error':
      return h.error;
    case 'idle':
      return status.minecraft === 'unsupported' ? h.unsupported(version) : h.idle;
    case 'degraded':
      return h.degraded;
    case 'active': {
      const where = config.scope === 'global' ? h.global : h.minecraft(version);
      return `${where} · ${config.mode === 'noDebounce' ? h.noFilter : h.smart(config.limit)}`;
    }
  }
}
