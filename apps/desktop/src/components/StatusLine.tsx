import { useHostStore } from '../state/HostContext';
import type { HostView } from '../state/hostStore';
import { t } from '../text';
import { Switch } from './ui/Switch';

const DOT = {
  active: 'bg-ok',
  degraded: 'bg-warn',
  needsPermission: 'bg-warn',
  error: 'bg-blk',
  idle: 'bg-mut',
  starting: 'bg-mut',
  stopped: 'bg-off',
} as const;

function sentence({ status, config }: HostView): string {
  if (status.engine === 'active') {
    return config.scope === 'global' && status.minecraft !== 'detected'
      ? t.activeEverywhere
      : t.activeOn(status.minecraftVersion);
  }
  return status.engine === 'idle' && status.minecraft === 'unsupported'
    ? t.unsupported(status.minecraftVersion)
    : t.engine[status.engine];
}

/** Ce que fait le limiteur, et son interrupteur. */
export function StatusLine({ view }: { view: HostView }) {
  const store = useHostStore();
  const on = view.status.engine !== 'stopped';
  return (
    <div className="flex items-center gap-2.5">
      <span
        className={`size-2 flex-none rounded-full ${DOT[view.status.engine]}`}
        aria-hidden="true"
      />
      <span role="status" className="min-w-0 flex-auto truncate text-[13.5px] font-medium text-tx1">
        {sentence(view)}
      </span>
      <Switch on={on} label={t.power} onToggle={() => void store.setEnabled(!on)} />
    </div>
  );
}
