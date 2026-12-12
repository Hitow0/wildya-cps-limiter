import { Minus, Plus } from 'lucide-react';
import { useT } from '../i18n';
import { useActions } from '../state/useActions';

const MIN = 1;
const MAX = 20;
const RECOMMENDED = 18;
const at = (v: number) => `${String(((v - MIN) / (MAX - MIN)) * 100)}%`;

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
      <div className="relative flex h-[22px] items-center">
        <input
          type="range"
          min={MIN}
          max={MAX}
          step={1}
          value={limit}
          disabled={disabled}
          aria-label={t.range}
          onChange={(e) => void actions.setLimit(Number(e.target.value))}
          className="wy-rng"
        />
        <div className="relative h-1.5 flex-auto rounded-full bg-raise" aria-hidden="true">
          <div
            className="absolute inset-y-0 left-0 rounded-full bg-blue"
            style={{ width: at(limit) }}
          />
          <span
            className="absolute -top-[5px] -ml-px h-4 w-0.5 rounded-[2px] bg-mut"
            style={{ left: at(RECOMMENDED) }}
          />
          <span
            className="wy-knob absolute top-1/2 -mt-2.5 -ml-2.5 size-5 rounded-full border-4 border-blue bg-white"
            style={{ left: at(limit) }}
          />
        </div>
      </div>
      <div className="flex justify-between font-mono text-[11px] leading-none font-medium text-mut">
        <span>{MIN}</span>
        <span>{t.recommended}</span>
        <span>{MAX}</span>
      </div>
    </>
  );
}
