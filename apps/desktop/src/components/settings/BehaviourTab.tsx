import { Minus, Plus } from 'lucide-react';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { useActions } from '../../state/useActions';
import type { Mode, PreferencesPatch, Scope } from '../../types/contract';
import { Segmented } from '../ui/Segmented';
import { Switch } from '../ui/Switch';
import { Row } from './Row';

const MIN = 1;
const MAX = 20;

const STEP =
  'inline-flex size-[34px] cursor-pointer items-center justify-center rounded-ctl border border-line2 bg-transparent text-tx hover:bg-raise disabled:cursor-not-allowed disabled:opacity-50';

/** Comportement : filtrage, mode, limite et périmètre appliqués à chaque lancement. */
export function BehaviourTab() {
  const t = useT();
  const b = t.settings.behaviour;
  const a = t.toast.applied;
  const actions = useActions();
  const prefs = useHostSelect((v) => v.preferences, null);
  if (!prefs) {
    return null;
  }
  const launch = (patch: PreferencesPatch, title: string) =>
    void actions.setPreferences(patch, a.launchDefault(title));
  const modeLabel = (m: Mode) => (m === 'smart' ? b.smart : b.noDebounce);
  const scopeLabel = (s: Scope) => (s === 'global' ? b.global : b.minecraft);
  const setLimit = (n: number) => {
    launch({ defaultLimit: n }, `${b.limit} : ${String(n)}`);
  };
  return (
    <>
      <Row label={b.filterOnLaunch} desc={b.filterOnLaunchDesc}>
        <Switch
          on={prefs.filterOnLaunch}
          label={b.filterOnLaunch}
          onToggle={() => {
            const on = !prefs.filterOnLaunch;
            launch({ filterOnLaunch: on }, a.onOff(b.filterOnLaunch, on));
          }}
        />
      </Row>
      <Row label={b.mode} desc={b.modeDesc}>
        <Segmented<Mode>
          label={b.mode}
          value={prefs.defaultMode}
          onChange={(m) => {
            launch({ defaultMode: m }, `${b.mode} : ${modeLabel(m)}`);
          }}
          options={[
            { value: 'smart', label: b.smart },
            { value: 'noDebounce', label: b.noDebounce },
          ]}
        />
      </Row>
      <Row label={b.limit} desc={b.limitDesc}>
        <span className="inline-flex flex-none items-center gap-1.5">
          <button
            type="button"
            aria-label={b.decrease}
            disabled={prefs.defaultLimit <= MIN}
            onClick={() => {
              setLimit(prefs.defaultLimit - 1);
            }}
            className={STEP}
          >
            <Minus size={14} strokeWidth={2.2} aria-hidden />
          </button>
          <output
            aria-label={b.limit}
            className="w-10 text-center font-mono text-[16px] leading-none font-bold text-tx tabular-nums"
          >
            {prefs.defaultLimit}
          </output>
          <button
            type="button"
            aria-label={b.increase}
            disabled={prefs.defaultLimit >= MAX}
            onClick={() => {
              setLimit(prefs.defaultLimit + 1);
            }}
            className={STEP}
          >
            <Plus size={14} strokeWidth={2.2} aria-hidden />
          </button>
        </span>
      </Row>
      <Row label={b.scope} desc={b.scopeDesc}>
        <Segmented<Scope>
          label={b.scopeGroup}
          value={prefs.defaultScope}
          onChange={(s) => {
            launch({ defaultScope: s }, `${b.scopeGroup} : ${scopeLabel(s)}`);
          }}
          options={[
            { value: 'minecraft', label: b.minecraft },
            { value: 'global', label: b.global },
          ]}
        />
      </Row>
    </>
  );
}
