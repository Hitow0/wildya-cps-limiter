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

/**
 * Régularité sur les 10 dernières secondes : écart type, en millisecondes, des intervalles entre
 * appuis transmis consécutifs d'un même bouton, en ne gardant que les intervalles de moins de
 * 300 ms (une pause n'est pas une irrégularité). `null` sous 5 intervalles.
 */
export function regularity(clicks: readonly Click[], now: number, spanMs = 10_000): number | null {
  const gaps: number[] = [];
  const last: Partial<Record<Click['button'], number>> = {};
  for (const c of clicks) {
    if (c.tMs < now - spanMs || c.tMs > now) {
      continue;
    }
    if (c.reason !== 'passed' && c.reason !== 'unfiltered') {
      continue;
    }
    const prev = last[c.button];
    if (prev !== undefined && c.tMs - prev < 300) {
      gaps.push(c.tMs - prev);
    }
    last[c.button] = c.tMs;
  }
  if (gaps.length < 5) {
    return null;
  }
  const mean = gaps.reduce((a, b) => a + b, 0) / gaps.length;
  const variance = gaps.reduce((a, g) => a + (g - mean) * (g - mean), 0) / gaps.length;
  return Math.round(Math.sqrt(variance));
}

/** Appuis transmis et bloqués par seconde, sur `seconds` secondes finissant à la seconde de `now`. */
export function perSecond(
  clicks: readonly Click[],
  now: number,
  seconds = 30,
): { passed: number; blocked: number }[] {
  const end = Math.floor(now / 1000) * 1000 + 1000;
  const bins = Array.from({ length: seconds }, () => ({ passed: 0, blocked: 0 }));
  for (let i = clicks.length - 1; i >= 0; i -= 1) {
    const c = clicks[i];
    if (!c || c.tMs > now) {
      continue;
    }
    const k = Math.floor((end - c.tMs) / 1000);
    if (k >= seconds) {
      break;
    }
    const bin = bins[seconds - 1 - k];
    if (!bin || c.reason === 'injected') {
      continue;
    }
    if (c.reason === 'passed' || c.reason === 'unfiltered') {
      bin.passed += 1;
    } else {
      bin.blocked += 1;
    }
  }
  return bins;
}
