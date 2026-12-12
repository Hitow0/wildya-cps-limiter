import type { Config, Cps, Status } from '../types/contract';

/** Limite du serveur Wildya, en CPS. */
export const SERVER_LIMIT = 20;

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
