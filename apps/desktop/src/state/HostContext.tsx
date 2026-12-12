import { createContext, useContext, useSyncExternalStore } from 'react';
import type { HostStore, HostView } from './hostStore';

export const HostContext = createContext<HostStore | null>(null);

/** Le magasin de l'hôte de cette fenêtre. */
export function useHostStore(): HostStore {
  const store = useContext(HostContext);
  if (!store) {
    throw new Error('useHostStore hors de HostContext');
  }
  return store;
}

/** Vue de l'hôte, ou `null` avant l'état initial. Rend à chaque message de l'hôte. */
export function useHostView(): HostView | null {
  const store = useHostStore();
  return useSyncExternalStore(store.subscribe, store.getView);
}

/**
 * Une valeur tirée de la vue : le composant ne rend que si elle change (comparaison stricte, donc
 * réservée aux valeurs simples ou aux objets gardés tels quels par le magasin).
 */
export function useHostSelect<T>(select: (view: HostView) => T, fallback: T): T {
  const store = useHostStore();
  return useSyncExternalStore(store.subscribe, () => {
    const view = store.getView();
    return view ? select(view) : fallback;
  });
}
