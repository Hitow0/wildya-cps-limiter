import { useMemo } from 'react';
import { useT } from '../i18n';
import { isConfigError } from '../services/host';
import type {
  Config,
  ConfigPatch,
  Mode,
  PreferencesPatch,
  Scope,
  Smoothing,
} from '../types/contract';
import { defaultConfig } from './derive';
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
    /** Applique, puis confirme avec le réglage accepté par le Rust. */
    const apply = (
      patch: ConfigPatch,
      confirm: (config: Config) => { title: string; sub: string },
    ) =>
      store
        .setConfig(patch)
        .then((config) => {
          const m = confirm(config);
          toast(m.title, m.sub);
        })
        .catch(fail);
    const a = t.toast.applied;
    const p = t.pages.limiter;
    return {
      setConfig,
      setLimit: (limit: number) =>
        apply({ limit: Math.max(1, Math.min(20, limit)) }, (c) => a.limit(c.limit)),
      setSmoothing: (smoothing: Smoothing) =>
        apply({ smoothing }, (c) => a.smoothing(p.smoothing[c.smoothing])),
      setDebounce: (debounceMs: number) =>
        apply({ debounceMs: Math.max(0, Math.min(10, debounceMs)) }, (c) =>
          a.debounce(c.debounceMs),
        ),
      setScope: (scope: Scope) => apply({ scope }, (c) => a.scope(p.scope[c.scope])),
      setButton: (button: 'left' | 'right', on: boolean) =>
        apply(button === 'left' ? { leftButton: on } : { rightButton: on }, (c) =>
          button === 'left'
            ? a.button(p.scope.left, c.leftButton)
            : a.button(p.scope.right, c.rightButton),
        ),
      restoreDefaults: () => {
        const view = store.getView();
        return view
          ? apply(defaultConfig(view.preferences), (c) => a.defaults(c))
          : Promise.resolve();
      },
      /** Préférences : chaque changement est confirmé, un refus de Windows est expliqué. */
      setPreferences: (patch: PreferencesPatch, message: { title: string; sub: string }) =>
        store
          .setPreferences(patch)
          .then(() => {
            toast(message.title, message.sub);
          })
          .catch(fail),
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
            toast(msg.title, msg.sub, enabled ? 'ok' : 'neutral');
          })
          .catch(fail),
      /** Relance l'application en administrateur ; Windows demande l'accord du joueur. */
      relaunchElevated: () => store.relaunchElevated().catch(fail),
      /** « Vérifier les mises à jour » : le résultat en notification ; le bandeau suit le statut. */
      checkUpdate: () =>
        store
          .checkUpdate()
          .then((found) => {
            const u = t.toast.update;
            if (found) {
              toast(u.found(found.version), found.installable ? u.ready : u.portable, 'info');
            } else {
              toast(u.none.title, u.none.sub, 'ok');
            }
          })
          .catch(fail),
      /** « Redémarrer maintenant » : installe la mise à jour prête. */
      installUpdate: () => store.installUpdate().catch(fail),
      /** Page de la version installée, ou de la version trouvée si `next`. */
      openReleaseNotes: (next: boolean) => store.openReleaseNotes(next).catch(fail),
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
