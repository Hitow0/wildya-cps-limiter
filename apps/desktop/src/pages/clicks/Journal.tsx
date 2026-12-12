import { useState } from 'react';
import { CardLabel } from '../../components/ui/Card';
import { Segmented } from '../../components/ui/Segmented';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { fmtClock, fmtMs } from '../../state/format';
import { useDisplay } from '../../state/display';
import { useHostNow } from '../../state/useHostNow';
import { outcomeOf, shortWhyOf } from '../../state/why';
import type { Click, Outcome } from '../../types/contract';

const ROWS = 8;
const NO_CLICKS: readonly Click[] = [];
const BADGE: Record<Outcome, string> = {
  passed: 'bg-btint text-bt',
  blocked: 'bg-blktint text-blkt',
  ignored: 'bg-raise text-tx2',
};

/** Les huit derniers appuis, tous ou bloqués seulement. */
export function Journal({ paused }: { paused: boolean }) {
  const t = useT();
  const j = t.pages.clicks.journal;
  const [chosen, setFilter] = useState<'all' | 'blocked'>('all');
  const { showBlocked } = useDisplay();
  // Clics bloqués masqués dans les préférences : ni filtre, ni ligne bloquée.
  const filter = showBlocked ? chosen : 'all';
  const clicks = useHostSelect((v) => v.clicks, NO_CLICKS);
  const origin = useHostSelect((v) => v.originEpochMs, 0);
  const now = useHostNow(250, paused);
  const rows: Click[] = [];
  for (let i = clicks.length - 1; i >= 0 && rows.length < ROWS; i -= 1) {
    const c = clicks[i];
    if (!c || c.tMs > now) {
      continue;
    }
    const blocked = outcomeOf(c) === 'blocked';
    if ((filter === 'blocked' && !blocked) || (!showBlocked && blocked)) {
      continue;
    }
    rows.push(c);
  }
  const label: Record<Outcome, string> = {
    passed: t.timeline.passed,
    blocked: t.timeline.blocked,
    ignored: t.timeline.ignored,
  };
  return (
    <section
      aria-label={j.title}
      className="flex min-w-0 flex-col gap-2.5 rounded-card border border-line bg-card px-5 pt-4 pb-3"
    >
      <div className="flex items-center justify-between gap-3">
        <CardLabel>{j.title}</CardLabel>
        {showBlocked && (
          <Segmented
            label={j.filter}
            size="sm"
            value={filter}
            onChange={setFilter}
            options={[
              { value: 'all', label: j.all },
              { value: 'blocked', label: j.blocked },
            ]}
          />
        )}
      </div>
      <table className="w-full table-fixed border-collapse">
        <colgroup>
          <col className="w-[84px]" />
          <col className="w-[106px]" />
          <col className="w-[66px]" />
          <col />
        </colgroup>
        <thead>
          <tr className="border-b border-line text-left text-[11px] leading-none text-mut">
            <th className="pb-2 font-medium">{j.state}</th>
            <th className="pb-2 font-medium">{j.time}</th>
            <th className="pr-2.5 pb-2 text-right font-medium">{j.gap}</th>
            <th className="pb-2 font-medium">{j.reason}</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((c) => {
            const o = outcomeOf(c);
            return (
              <tr key={c.id} className="h-[26px] border-b border-line">
                <td>
                  <span
                    className={`inline-flex h-5 items-center rounded-[6px] px-[7px] text-[11px] leading-none font-semibold ${BADGE[o]}`}
                  >
                    {label[o]}
                  </span>
                </td>
                <td className="font-mono text-[11.5px] leading-none font-medium text-tx2">
                  {fmtClock(origin + c.tMs)}
                </td>
                <td className="pr-2.5 text-right font-mono text-[11.5px] leading-none font-medium text-tx2">
                  {c.gapMs === null ? '—' : `${fmtMs(c.gapMs)} ms`}
                </td>
                <td className="truncate text-[12.5px] text-tx2">{shortWhyOf(c, t)}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
      {rows.length === 0 && (
        <span className="py-3.5 text-center text-[13px] text-mut">{j.empty}</span>
      )}
    </section>
  );
}
