import { useSyncExternalStore } from 'react';

/** Durées d'historique proposées, en millisecondes. */
export const KEEP_CHOICES = [60_000, 120_000, 300_000] as const;
export type KeepMs = (typeof KEEP_CHOICES)[number];

/** Préférences d'affichage, gardées dans la WebView comme le thème : rien ne part à l'hôte. */
export interface Display {
  /** Clics bloqués dans la timeline, l'histogramme et le journal. */
  showBlocked: boolean;
  /** Durée d'historique gardée pour la timeline et le journal. */
  keepMs: KeepMs;
}

const KEY_BLOCKED = 'wcl.showBlocked';
const KEY_KEEP = 'wcl.keepMs';

function read(): Display {
  const keep = Number(localStorage.getItem(KEY_KEEP));
  return {
    showBlocked: localStorage.getItem(KEY_BLOCKED) !== 'false',
    keepMs: KEEP_CHOICES.find((k) => k === keep) ?? 120_000,
  };
}

let current: Display = read();
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** Préférences d'affichage courantes ; le composant rend quand elles changent. */
export function useDisplay(): Display {
  return useSyncExternalStore(subscribe, () => current);
}

export function setDisplay(patch: Partial<Display>): void {
  current = { ...current, ...patch };
  localStorage.setItem(KEY_BLOCKED, String(current.showBlocked));
  localStorage.setItem(KEY_KEEP, String(current.keepMs));
  for (const listener of listeners) {
    listener();
  }
}

/** Relit le stockage (tests : après l'avoir vidé). */
export function reloadDisplay(): void {
  current = read();
}
