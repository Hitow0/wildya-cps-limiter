import { Minus, Plus } from 'lucide-react';
import { useT } from '../i18n';
import { RECOMMENDED_LIMIT } from '../state/derive';
import { useActions } from '../state/useActions';
import { RangeSlider } from './ui/RangeSlider';

const MIN = 1;
const MAX = 20;

const STEP =
  'inline-flex size-9 cursor-pointer items-center justify-center rounded-ctl border border-line2 bg-transparent text-tx hover:bg-raise disabled:cursor-not-allowed';

/** Limite CPS : valeur, boutons −/+ et curseur 1–20 avec le repère recommandé. */
export function LimitControl({ limit, disabled }: { limit: number; disabled: boolean }) {
  const t = useT().dashboard.limit;
  const actions = useActions();
  return (
    <>
      <div className="flex items-center justify-between gap-3">
        <span className="flex items-baseline gap-2">
          <span className="font-display text-[40px] leading-none font-extrabold tabular-nums">
            {limit}
          </span>
          <span className="text-[13px] text-tx2">{t.max}</span>
        </span>
        <span className="inline-flex gap-1.5">
          <button
            type="button"
            aria-label={t.decrease}
            disabled={disabled || limit <= MIN}
            onClick={() => void actions.setLimit(limit - 1)}
            className={STEP}
          >
            <Minus size={16} strokeWidth={2.2} aria-hidden />
          </button>
          <button
            type="button"
            aria-label={t.increase}
            disabled={disabled || limit >= MAX}
            onClick={() => void actions.setLimit(limit + 1)}
            className={STEP}
          >
            <Plus size={16} strokeWidth={2.2} aria-hidden />
          </button>
        </span>
      </div>
      <RangeSlider
        value={limit}
        min={MIN}
        max={MAX}
        marker={RECOMMENDED_LIMIT}
        label={t.range}
        disabled={disabled}
        onChange={(v) => void actions.setLimit(v)}
      />
      <div className="flex justify-between font-mono text-[11px] leading-none font-medium text-mut">
        <span>{MIN}</span>
        <span>{t.recommended}</span>
        <span>{MAX}</span>
      </div>
    </>
  );
}
