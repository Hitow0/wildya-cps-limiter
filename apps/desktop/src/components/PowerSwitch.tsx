import { useT } from '../i18n';
import { useHostSelect } from '../state/HostContext';
import { useActions } from '../state/useActions';
import { SwitchTrack } from './ui/Switch';

/** Interrupteur général du limiteur, avec son état écrit à côté. */
export function PowerSwitch() {
  const t = useT().dashboard.mode;
  const engine = useHostSelect((v) => v.status.engine, 'stopped');
  const actions = useActions();
  const on = engine !== 'stopped';
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={t.power}
      onClick={() => void actions.setEnabled(!on)}
      className="inline-flex cursor-pointer items-center gap-[9px] border-0 bg-transparent p-0"
    >
      <span className={`text-[12.5px] leading-none font-semibold ${on ? 'text-tx' : 'text-mut'}`}>
        {on ? t.on : t.off}
      </span>
      <SwitchTrack on={on} />
    </button>
  );
}
