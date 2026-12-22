import { useHostNow } from '../state/useHostNow';
import { shownCps, type HostView } from '../state/hostStore';
import { t } from '../text';

/** Au-delà, le serveur sanctionne. */
export const SERVER_LIMIT = 20;

/** CPS que le jeu reçoit, en grand ; dessous, ce qui a été cliqué et retiré. */
export function Meter({ view }: { view: HostView }) {
  const cps = shownCps(view, useHostNow(100));
  const over = view.config.mode === 'debounce' && cps.passed > SERVER_LIMIT;
  return (
    <div className="flex flex-col items-center gap-2 py-1">
      <span className="flex items-baseline gap-2">
        <span
          data-testid="cps"
          className={`font-display text-[76px] leading-none font-extrabold tabular-nums ${over ? 'text-blkt' : 'text-tx'}`}
        >
          {cps.passed}
        </span>
        <span className="text-[15px] font-semibold text-mut">{t.cps}</span>
      </span>
      <span className="text-[13px] text-tx2 tabular-nums">
        {t.clicked(cps.detected)}
        <span className="text-mut"> · </span>
        <span className={cps.blocked > 0 ? 'font-semibold text-blkt' : ''}>
          {t.removed(cps.blocked)}
        </span>
      </span>
    </div>
  );
}
