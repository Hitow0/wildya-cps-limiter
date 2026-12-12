import { Monitor } from 'lucide-react';
import { CardLabel } from '../../components/ui/Card';
import { Segmented } from '../../components/ui/Segmented';
import { Switch } from '../../components/ui/Switch';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { useActions } from '../../state/useActions';
import type { Config, Scope, Status } from '../../types/contract';

function Foreground({ status }: { status: Status }) {
  const s = useT().pages.limiter.scope;
  const process = status.process ?? 'javaw.exe';
  const [title, sub, tone] =
    status.minecraft === 'detected'
      ? [s.detected(process, status.minecraftVersion), s.detectedSub, 'text-mint']
      : status.minecraft === 'unsupported'
        ? [s.unsupported(process), s.unsupportedSub, 'text-warnt']
        : [s.absent, s.absentSub, 'text-mut'];
  return (
    <div className="flex items-center gap-3 rounded-[12px] border border-line bg-hollow px-3 py-2.5">
      <Monitor size={18} strokeWidth={2} className="flex-none text-tx2" aria-hidden />
      <span className="flex min-w-0 flex-col gap-1">
        <span className="truncate text-[13px] leading-tight font-semibold">{title}</span>
        <span className={`text-[12px] leading-snug ${tone}`}>{sub}</span>
      </span>
    </div>
  );
}

/** Périmètre (Minecraft ou global), jeu au premier plan, boutons limités. */
export function ScopeCard() {
  const s = useT().pages.limiter.scope;
  const config = useHostSelect<Config | null>((v) => v.config, null);
  const status = useHostSelect<Status | null>((v) => v.status, null);
  const actions = useActions();
  if (!config || !status) {
    return null;
  }
  const rows = [
    { key: 'left' as const, label: s.left, desc: s.leftDesc, on: config.leftButton },
    { key: 'right' as const, label: s.right, desc: s.rightDesc, on: config.rightButton },
  ];
  return (
    <section
      aria-label={s.title}
      className="flex flex-col gap-3 rounded-card border border-line bg-card px-5 pt-[18px] pb-2.5"
    >
      <CardLabel>{s.title}</CardLabel>
      <Segmented<Scope>
        label={s.group}
        value={config.scope}
        size="lg"
        stretch
        onChange={(v) => void actions.setScope(v)}
        options={[
          { value: 'minecraft', label: s.minecraft },
          { value: 'global', label: s.global },
        ]}
      />
      {config.scope === 'global' && (
        <p className="m-0 text-[12.5px] leading-normal text-tx2">{s.globalDesc}</p>
      )}
      <Foreground status={status} />
      <div className="flex flex-col">
        {rows.map((r) => (
          <div
            key={r.key}
            className="flex items-center justify-between gap-3 border-t border-line py-2.5"
          >
            <span className="flex flex-col gap-1">
              <span className="text-[14px] leading-none font-semibold">{r.label}</span>
              <span className="text-[12.5px] text-tx2">{r.desc}</span>
            </span>
            <Switch
              on={r.on}
              label={r.label}
              onToggle={() => void actions.setButton(r.key, !r.on)}
            />
          </div>
        ))}
      </div>
    </section>
  );
}
