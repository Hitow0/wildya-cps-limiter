export type PillTone = 'neutral' | 'warn' | 'danger' | 'info' | 'muted';

const TONE: Record<PillTone, { box: string; dot: string }> = {
  neutral: { box: 'bg-raise text-tx2', dot: 'bg-off' },
  muted: { box: 'bg-raise text-tx2', dot: 'bg-mut' },
  warn: { box: 'bg-warntint text-warnt', dot: 'bg-warn' },
  danger: { box: 'bg-blktint text-blkt', dot: 'bg-blk' },
  info: { box: 'bg-btint text-bt', dot: 'bg-ok' },
};

/** Pastille de statut : point coloré et libellé, 26 px. */
export function Pill({ tone, label }: { tone: PillTone; label: string }) {
  const c = TONE[tone];
  return (
    <span
      className={`inline-flex h-[26px] flex-none items-center gap-[7px] rounded-full px-[11px] text-[12px] leading-none font-semibold ${c.box}`}
    >
      <span className={`size-[7px] rounded-full ${c.dot}`} aria-hidden="true" />
      {label}
    </span>
  );
}
