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
