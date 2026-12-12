import { CardLabel } from '../../components/ui/Card';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { isWatching } from '../../state/derive';

interface Row {
  key: string;
  value: string;
  sub: string;
  dot: string;
}

/** État : Minecraft, limiteur, moteur, périmètre. */
export function StateCard() {
  const t = useT().dashboard.state;
  const status = useHostSelect((v) => v.status, null);
  const config = useHostSelect((v) => v.config, null);
  if (!status || !config) {
    return null;
  }
  const on = status.engine !== 'stopped';
  const watching = isWatching(status);
  const nd = config.mode === 'noDebounce';
  const version = status.minecraftVersion ?? '';
  const minecraft: Row = !on
    ? { key: t.minecraft, value: t.notWatched, sub: '', dot: 'bg-off' }
    : status.minecraft === 'detected'
      ? { key: t.minecraft, value: t.detected(version), sub: status.process ?? '', dot: 'bg-mint' }
      : status.minecraft === 'unsupported'
        ? {
            key: t.minecraft,
            value: t.unsupported(version),
            sub: status.process ?? '',
            dot: 'bg-blk',
          }
        : { key: t.minecraft, value: t.notDetected, sub: '', dot: 'bg-warn' };
  const limiter: Row = {
    key: t.limiter,
    value: !on ? t.off : !watching ? t.idle : nd ? t.noFilter : t.active,
    sub: on && !nd ? t.smart(config.limit) : '',
    dot: !on ? 'bg-off' : !watching || nd ? 'bg-warn' : 'bg-ok',
  };
  const engineValue: Record<typeof status.engine, [string, string]> = {
    stopped: [t.stopped, 'bg-off'],
    starting: [t.starting, 'bg-mut'],
    error: [t.error, 'bg-blk'],
    degraded: [t.degraded, 'bg-warn'],
    idle: [t.running, 'bg-mint'],
    active: [t.running, 'bg-mint'],
  };
  const [engineText, engineDot] = engineValue[status.engine];
  const engine: Row = {
    key: t.engine,
    value: engineText,
    sub: status.elevated ? t.admin : '',
    dot: engineDot,
  };
  const buttons =
    config.leftButton && config.rightButton
      ? t.both
      : config.leftButton
        ? t.left
        : config.rightButton
          ? t.right
          : t.noButton;
  const scope: Row = {
    key: t.scope,
    value: config.scope === 'minecraft' ? t.minecraftOnly : t.global,
    sub: buttons,
    dot: 'bg-bt',
  };
  return (
    <section
      aria-label={t.title}
      className="flex flex-col gap-1.5 rounded-card border border-line bg-card px-5 pt-[18px] pb-2.5"
    >
      <CardLabel className="mb-1">{t.title}</CardLabel>
      <dl className="m-0 flex flex-col">
        {[minecraft, limiter, engine, scope].map((r, i) => (
          <div
            key={r.key}
            className={`flex h-9 items-center gap-2.5 ${i ? 'border-t border-line' : ''}`}
          >
            <span className={`size-2 flex-none rounded-full ${r.dot}`} aria-hidden="true" />
            <dt className="w-[78px] flex-none text-[12.5px] text-mut">{r.key}</dt>
            <dd className="m-0 flex min-w-0 flex-auto items-center gap-2.5">
              <span className="min-w-0 flex-auto truncate text-[13.5px] font-semibold text-tx">
                {r.value}
              </span>
              {r.sub && (
                <span className="flex-none font-mono text-[11px] leading-none font-medium text-mut">
                  {r.sub}
                </span>
              )}
            </dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
