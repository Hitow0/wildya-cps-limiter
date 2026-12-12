import { CardLabel } from '../../components/ui/Card';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { SERVER_LIMIT } from '../../state/derive';
import { perSecond } from '../../state/metrics';
import { useDisplay } from '../../state/display';
import { useHostNow } from '../../state/useHostNow';
import type { Click } from '../../types/contract';

const MAX = 25;
const NO_CLICKS: readonly Click[] = [];

/** Clics transmis (plein) et bloqués (hachuré) par seconde, sur 30 s ; rafraîchi 4 fois par seconde. */
export function Histogram({ paused }: { paused: boolean }) {
  const t = useT().pages.clicks.histogram;
  const { showBlocked } = useDisplay();
  const clicks = useHostSelect((v) => v.clicks, NO_CLICKS);
  const limit = useHostSelect((v) => v.config.limit, 18);
  const nd = useHostSelect((v) => v.config.mode === 'noDebounce', false);
  const now = useHostNow(250, paused);
  const bins = perSecond(clicks, now);
  const peak = Math.max(0, ...bins.map((b) => b.passed));
  const blockedSeconds = bins.filter((b) => b.blocked > 0).length;
  return (
    <section
      aria-label={t.title}
      className="flex flex-col gap-2.5 rounded-card border border-line bg-card px-5 pt-4 pb-3.5"
    >
      <div className="flex items-center justify-between gap-3">
        <CardLabel>{t.title}</CardLabel>
        <span className="inline-flex items-center gap-3 text-[11.5px] text-tx2">
          <span className="inline-flex items-center gap-1.5">
            <span className="h-0 w-3.5 border-t-2 border-dashed border-bt" aria-hidden="true" />
            {t.yourLimit}
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="h-0 w-3.5 border-t-2 border-blk" aria-hidden="true" />
            {t.server}
          </span>
        </span>
      </div>
      <div role="img" aria-label={t.summary(peak, blockedSeconds)} className="flex h-[196px] gap-2">
        <div
          className="flex w-[18px] flex-none flex-col justify-between pb-0.5 text-right font-mono text-[10.5px] leading-none font-medium text-mut"
          aria-hidden="true"
        >
          {[25, 20, 15, 10, 5, 0].map((n) => (
            <span key={n}>{n}</span>
          ))}
        </div>
        <div className="relative flex flex-auto items-end gap-1 border-b border-line2">
          {bins.map((b, i) => {
            const ok = Math.min(100, (b.passed / MAX) * 100);
            const blk = showBlocked ? Math.min(100 - ok, (b.blocked / MAX) * 100) : 0;
            return (
              <div
                // L'ordre des secondes ne change pas : l'index est une clé stable ici.
                key={i}
                className={`flex h-full flex-1 flex-col justify-end ${i === bins.length - 1 ? 'opacity-55' : ''}`}
              >
                <div
                  className="wy-hatch rounded-t-[3px] bg-blk"
                  style={{ height: `${blk.toFixed(1)}%` }}
                />
                <div
                  className={`${nd && b.passed > SERVER_LIMIT ? 'bg-blk' : 'bg-ok'} ${blk ? '' : 'rounded-t-[3px]'}`}
                  style={{ height: `${ok.toFixed(1)}%` }}
                />
              </div>
            );
          })}
          {!nd && (
            <span
              className="pointer-events-none absolute inset-x-0 h-0 border-t-2 border-dashed border-bt"
              style={{ bottom: `${String((limit / MAX) * 100)}%` }}
            />
          )}
          <span
            className="pointer-events-none absolute inset-x-0 h-0 border-t-2 border-blk opacity-80"
            style={{ bottom: `${String((SERVER_LIMIT / MAX) * 100)}%` }}
          />
        </div>
      </div>
      <div
        className="flex justify-between pl-[26px] font-mono text-[11px] leading-none font-medium text-mut"
        aria-hidden="true"
      >
        {t.axis.map((a) => (
          <span key={a}>{a}</span>
        ))}
      </div>
    </section>
  );
}
