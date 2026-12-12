import { Minus, Plus } from 'lucide-react';
import { CardLabel } from '../../components/ui/Card';
import { RangeSlider, RangeTicks } from '../../components/ui/RangeSlider';
import { Segmented } from '../../components/ui/Segmented';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { RECOMMENDED_LIMIT, SERVER_LIMIT } from '../../state/derive';
import { useHostNow } from '../../state/useHostNow';
import { useActions } from '../../state/useActions';
import type { Click, Smoothing } from '../../types/contract';

const NO_CLICKS: readonly Click[] = [];
const STEP =
  'inline-flex size-10 cursor-pointer items-center justify-center rounded-ctl border border-line2 bg-transparent text-tx hover:bg-raise disabled:cursor-not-allowed disabled:opacity-50';

/** Rebonds ignorés par le debounce sur les 30 dernières secondes, recomptés chaque seconde. */
function useBounces(): number {
  const clicks = useHostSelect((v) => v.clicks, NO_CLICKS);
  const now = useHostNow(1000);
  let n = 0;
  for (let i = clicks.length - 1; i >= 0; i -= 1) {
    const c = clicks[i];
    if (!c || c.tMs <= now - 30_000) {
      break;
    }
    if (c.reason === 'bounce') {
      n += 1;
    }
  }
  return n;
}

/** Limite, lissage et debounce : atténués et désactivés en No Debounce, où rien n'est filtré. */
export function LimitCard() {
  const t = useT();
  const l = t.pages.limiter;
  const config = useHostSelect((v) => v.config, null);
  const bounces = useBounces();
  const actions = useActions();
  if (!config) {
    return null;
  }
  const nd = config.mode === 'noDebounce';
  const smoothing: Smoothing[] = ['off', 'standard', 'strong'];
  return (
    <section
      aria-label={t.dashboard.limit.title}
      className="flex flex-col gap-3 rounded-card border border-line bg-card px-5 py-[18px]"
    >
      <div className="flex items-center justify-between gap-3">
        <CardLabel>{t.dashboard.limit.title}</CardLabel>
        {nd ? (
          <span className="text-[12px] text-warnt">{l.limit.inactive}</span>
        ) : (
          <button
            type="button"
            disabled={config.limit === RECOMMENDED_LIMIT}
            onClick={() => void actions.setLimit(RECOMMENDED_LIMIT)}
            className="h-7 cursor-pointer rounded-[8px] border border-bt/45 bg-transparent px-2.5 text-[12.5px] leading-none font-semibold text-bt hover:bg-btint disabled:cursor-default disabled:opacity-60 disabled:hover:bg-transparent"
          >
            {l.limit.recommended(RECOMMENDED_LIMIT)}
          </button>
        )}
      </div>
      <fieldset
        disabled={nd}
        className={`m-0 flex min-w-0 flex-col gap-3 border-0 p-0 ${nd ? 'opacity-55' : ''}`}
      >
        <div className="flex items-center justify-between gap-3">
          <span className="flex items-baseline gap-2.5">
            <span className="font-display text-[44px] leading-none font-extrabold tabular-nums">
              {config.limit}
            </span>
            <span className="text-[13.5px] text-tx2">
              {l.limit.margin(SERVER_LIMIT - config.limit)}
            </span>
          </span>
          <span className="inline-flex gap-2">
            <button
              type="button"
              aria-label={t.dashboard.limit.decrease}
              disabled={config.limit <= 1}
              onClick={() => void actions.setLimit(config.limit - 1)}
              className={STEP}
            >
              <Minus size={17} strokeWidth={2.2} aria-hidden />
            </button>
            <button
              type="button"
              aria-label={t.dashboard.limit.increase}
              disabled={config.limit >= 20}
              onClick={() => void actions.setLimit(config.limit + 1)}
              className={STEP}
            >
              <Plus size={17} strokeWidth={2.2} aria-hidden />
            </button>
          </span>
        </div>
        <div className="flex flex-col gap-2.5">
          <RangeSlider
            value={config.limit}
            min={1}
            max={20}
            label={t.dashboard.limit.range}
            disabled={nd}
            onChange={(v) => void actions.setLimit(v)}
          />
          <RangeTicks min={1} max={20} values={[1, 5, 10, 15, 18, 20]} />
        </div>
        <div className="h-px bg-line" />
        <div className="flex items-center justify-between gap-3">
          <span className="text-[14px] leading-none font-semibold">{l.smoothing.title}</span>
          <Segmented<Smoothing>
            label={l.smoothing.group}
            value={config.smoothing}
            disabled={nd}
            onChange={(v) => void actions.setSmoothing(v)}
            options={smoothing.map((v) => ({ value: v, label: l.smoothing[v] }))}
          />
        </div>
        <p className="m-0 text-[12.5px] leading-normal text-tx2">
          {l.smoothing[`${config.smoothing}Desc`]}
        </p>
        <div className="h-px bg-line" />
        <div className="flex items-baseline justify-between gap-3">
          <span className="flex items-baseline gap-2.5">
            <span className="text-[14px] leading-none font-semibold">{l.debounce.title}</span>
            <span className="text-[12.5px] text-mut">{l.debounce.bounces(bounces)}</span>
          </span>
          <span className="font-mono text-[15px] leading-none font-bold tabular-nums">
            {l.debounce.value(config.debounceMs)}
          </span>
        </div>
        <div className="flex flex-col gap-2.5">
          <RangeSlider
            value={config.debounceMs}
            min={0}
            max={10}
            label={l.debounce.range}
            valueText={l.debounce.value(config.debounceMs)}
            disabled={nd}
            onChange={(v) => void actions.setDebounce(v)}
          />
          <RangeTicks
            min={0}
            max={10}
            values={[0, 2, 4, 6, 8, 10]}
            format={(v) => (v === 0 || v === 10 ? l.debounce.value(v) : String(v))}
          />
        </div>
        <p className="m-0 text-[12.5px] leading-normal text-tx2">
          {l.debounce.help(config.debounceMs)}
        </p>
      </fieldset>
    </section>
  );
}
