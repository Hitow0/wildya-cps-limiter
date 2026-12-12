import { useMemo } from 'react';
import { useT } from '../i18n';
import { isConfigError } from '../services/host';
import type { ConfigPatch, Mode } from '../types/contract';
import { useHostStore } from './HostContext';
import { useToast } from './toast';

/** Commandes de l'interface, avec leurs notifications et le message d'un refus. */
export function useActions() {
  const store = useHostStore();
  const t = useT();
  const toast = useToast();
  return useMemo(() => {
    const fail = (error: unknown) => {
      if (isConfigError(error)) {
        toast(t.toast.refused, error.message, 'warn');
      } else {
        toast(t.toast.failed, String(error), 'warn');
      }
    };
    const setConfig = (patch: ConfigPatch) => store.setConfig(patch).catch(fail);
    return {
      setConfig,
      setLimit: (limit: number) => setConfig({ limit: Math.max(1, Math.min(20, limit)) }),
      setMode: (mode: Mode) =>
        store
          .setConfig({ mode })
          .then((config) => {
            if (mode === 'noDebounce') {
              toast(t.toast.noDebounce.title, t.toast.noDebounce.sub, 'warn');
            } else {
              toast(t.toast.smart.title, t.toast.smart.sub(config.limit));
            }
          })
          .catch(fail),
      setEnabled: (enabled: boolean) =>
        store
          .setEnabled(enabled)
          .then(() => {
            const msg = enabled ? t.toast.enabled : t.toast.disabled;
            toast(msg.title, msg.sub, enabled ? 'info' : 'neutral');
          })
          .catch(fail),
      /** Retire puis réinstalle le hook, après une erreur d'installation. */
      retry: () =>
        store
          .setEnabled(false)
          .then(() => store.setEnabled(true))
          .catch(fail),
      resetStats: () =>
        store
          .resetStats()
          .then(() => {
            toast(t.toast.reset.title, t.toast.reset.sub);
          })
          .catch(fail),
    };
  }, [store, t, toast]);
}
