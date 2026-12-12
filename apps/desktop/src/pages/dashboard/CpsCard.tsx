import { memo } from 'react';
import { Pill } from '../../components/ui/Pill';
import { CardLabel } from '../../components/ui/Card';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { isOverServer, isWatching, phaseOf, pillOf, SERVER_LIMIT } from '../../state/derive';
import { useActions } from '../../state/useActions';
import type { Cps } from '../../types/contract';

/** Graduation de la jauge : 25 CPS, la limite du serveur tombe à 80 %. */
const GAUGE_MAX = 25;
const pct = (n: number) => `${String(Math.min(100, (n / GAUGE_MAX) * 100))}%`;

/** Jauge des CPS : transmis en plein, bloqués hachurés, repères de ta limite et du serveur. */
function Gauge({
  cps,
  limit,
  showLimit,
  over,
}: {
  cps: Cps;
  limit: number;
  showLimit: boolean;
  over: boolean;
}) {
  const t = useT().dashboard.cps;
  const ok = Math.min(100, (cps.passed / GAUGE_MAX) * 100);
  const blk = Math.min(100 - ok, (cps.blocked / GAUGE_MAX) * 100);
  return (
    <div className="relative py-[18px]" aria-hidden="true">
      {showLimit && (
        <span
          className="absolute top-0 -translate-x-1/2 text-[11px] leading-none font-semibold whitespace-nowrap text-bt"
          style={{ left: pct(limit) }}
        >
          {t.yourLimit(limit)}
        </span>
      )}
      <div className="relative h-3 overflow-hidden rounded-full border border-line bg-hollow">
        <div
          className={`absolute inset-y-0 left-0 transition-[width] duration-[120ms] ease-linear ${over ? 'bg-blk' : 'bg-ok'}`}
          style={{ width: `${String(ok)}%` }}
        />
        <div
          className="wy-hatch absolute inset-y-0 bg-blk transition-[width,left] duration-[120ms] ease-linear"
          style={{ left: `${String(ok)}%`, width: `${String(blk)}%` }}
        />
      </div>
      {showLimit && (
        <span
          className="absolute top-3.5 -ml-px h-5 w-0.5 rounded-[2px] bg-bt"
          style={{ left: pct(limit) }}
        />
      )}
      <span
        className="absolute top-3.5 -ml-px h-5 w-0.5 rounded-[2px] bg-blk"
        style={{ left: pct(SERVER_LIMIT) }}
      />
      <span className="absolute bottom-0 left-0 font-mono text-[11px] leading-none font-medium text-mut">
        0
      </span>
      <span
        className="absolute bottom-0 -translate-x-1/2 text-[11px] leading-none font-semibold whitespace-nowrap text-blkt"
        style={{ left: pct(SERVER_LIMIT) }}
      >
        {t.server}
      </span>
      <span className="absolute right-0 bottom-0 font-mono text-[11px] leading-none font-medium text-mut">
        {GAUGE_MAX}
      </span>
    </div>
  );
}

/**
 * CPS de la dernière seconde, rafraîchis par les instantanés (30 Hz au plus). Ne rend que si
 * les CPS, le statut ou les réglages changent.
 */
export const CpsCard = memo(function CpsCard({ onScope }: { onScope: () => void }) {
  const t = useT();
  const d = t.dashboard.cps;
  const cps = useHostSelect((v) => v.cps, null);
  const status = useHostSelect((v) => v.status, null);
  const config = useHostSelect((v) => v.config, null);
  const actions = useActions();
  if (!cps || !status || !config) {
    return null;
  }
  const phase = phaseOf(status, config, cps);
  const watching = isWatching(status);
  const on = status.engine !== 'stopped';
  const nd = config.mode === 'noDebounce';
  const over = isOverServer(config, cps);
  const pill = pillOf(phase, config, cps, t);
  const alarm = watching && ((!nd && cps.blocked > 0) || over);
  const unsupported = status.minecraft === 'unsupported';
  const note =
    phase === 'off'
      ? { text: d.note.off, action: d.enable, run: () => void actions.setEnabled(true) }
      : phase === 'error'
        ? { text: d.note.error, action: d.retry, run: () => void actions.retry() }
        : phase === 'starting'
          ? { text: d.note.starting }
          : unsupported
            ? { text: d.note.unsupported }
            : { text: d.note.idle, action: d.scope, run: onScope };
  const big = on ? String(watching ? cps.detected : 0) : '—';
  return (
    <section
      aria-label={d.title}
      className={`col-span-2 flex flex-col gap-3.5 rounded-card border bg-card px-[22px] py-[18px] ${alarm ? 'border-[rgba(255,77,94,.35)]' : 'border-line'}`}
    >
      <div className="flex items-center justify-between gap-3">
        <CardLabel>{d.title}</CardLabel>
        <Pill tone={pill.tone} label={pill.label} />
      </div>
      <p className="sr-only">
        {d.summary(watching ? cps.detected : 0, cps.passed, cps.blocked, pill.label)}
      </p>
      <div className="flex min-h-[58px] items-end gap-[30px]">
        <span className="flex items-baseline gap-2.5" aria-hidden="true">
          <span
            className={`font-display text-[60px] leading-[.9] font-extrabold tracking-[-0.03em] tabular-nums ${!on ? 'text-off' : over ? 'text-blkt' : 'text-tx'}`}
          >
            {big}
          </span>
          <span className="text-[14px] text-tx2">{d.detected}</span>
        </span>
        {watching ? (
          <span className="flex gap-[26px] pb-[3px]" aria-hidden="true">
            <span className="flex flex-col gap-1.5">
              <span
                className={`font-mono text-[26px] leading-none font-bold tabular-nums ${over ? 'text-blkt' : 'text-bt'}`}
              >
                {cps.passed}
              </span>
              <span className="text-[12.5px] text-tx2">{d.passed}</span>
            </span>
            <span className="flex flex-col gap-1.5">
              <span
                className={`font-mono text-[26px] leading-none font-bold tabular-nums ${cps.blocked ? 'text-blkt' : 'text-tx'}`}
              >
                {cps.blocked}
              </span>
              <span className="text-[12.5px] text-tx2">{d.blocked}</span>
            </span>
          </span>
        ) : (
          <span className="flex items-center gap-3.5 pb-0.5">
            <span className="max-w-[300px] text-[13px] leading-normal text-tx2">{note.text}</span>
            {note.action && (
              <button
                type="button"
                onClick={note.run}
                className="h-9 flex-none cursor-pointer rounded-ctl border-0 bg-blue px-3.5 text-[13px] leading-none font-semibold text-white hover:bg-blueh"
              >
                {note.action}
              </button>
            )}
          </span>
        )}
      </div>
      <Gauge
        cps={watching ? cps : { detected: 0, passed: 0, blocked: 0 }}
        limit={config.limit}
        showLimit={!nd}
        over={over}
      />
    </section>
  );
});
