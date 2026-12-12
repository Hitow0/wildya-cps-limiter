import type { Click } from '../types/contract';

/** Durée d'un tick de Minecraft, en millisecondes. */
export const TICK_MS = 50;

/**
 * Fluidité sur les 10 dernières secondes : part des ticks où le joueur a cliqué et où au moins
 * un clic est passé. Les ticks sont découpés depuis l'instant présent : c'est une estimation, le
 * limiteur ne connaît pas l'horloge du jeu. `null` sans appui physique sur la période.
 */
export function fluidity(clicks: readonly Click[], now: number, spanMs = 10_000): number | null {
  const ticks = new Map<number, boolean>();
  for (let i = clicks.length - 1; i >= 0; i -= 1) {
    const c = clicks[i];
    if (!c || c.tMs > now) {
      continue;
    }
    if (c.tMs < now - spanMs) {
      break;
    }
    if (c.reason === 'injected') {
      continue;
    }
    const k = Math.floor((now - c.tMs) / TICK_MS);
    const passed = c.reason === 'passed' || c.reason === 'unfiltered';
    ticks.set(k, (ticks.get(k) ?? false) || passed);
  }
  if (ticks.size === 0) {
    return null;
  }
  let ok = 0;
  for (const passed of ticks.values()) {
    if (passed) {
      ok += 1;
    }
  }
  return Math.round((ok / ticks.size) * 100);
}
