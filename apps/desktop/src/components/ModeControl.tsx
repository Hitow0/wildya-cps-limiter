import { useHostStore } from '../state/HostContext';
import type { HostView } from '../state/hostStore';
import { t } from '../text';
import type { Mode } from '../types/contract';
import { SERVER_LIMIT } from './Meter';
import { RangeSlider } from './ui/RangeSlider';
import { Segmented } from './ui/Segmented';

/** Bornes de contract.rs, qui les vérifie : l'hôte refuse toute autre valeur. */
const LIMIT = { min: 10, max: SERVER_LIMIT, recommended: 18 };
const DEBOUNCE = { min: 0, max: 20 };

const MODES: readonly { value: Mode; label: string }[] = [
  { value: 'smart', label: t.mode.smart },
  { value: 'debounce', label: t.mode.debounce },
];

/** L'un ou l'autre mode, et son seul réglage. */
export function ModeControl({ view }: { view: HostView }) {
  const store = useHostStore();
  const { mode, limit, debounceMs } = view.config;
  const smart = mode === 'smart';
  const text = smart ? t.limit : t.debounce;
  const value = smart ? limit : debounceMs;
  const tight = smart && limit > LIMIT.recommended;
  const over = !smart && view.cps.passed > SERVER_LIMIT;
  const help = smart
    ? tight
      ? t.limit.tight
      : t.limit.help
    : over
      ? t.debounce.over
      : debounceMs === 0
        ? t.debounce.none
        : t.debounce.help;
  return (
    <section className="flex flex-col gap-4 rounded-card border border-line bg-card p-4">
      <Segmented
        label={t.mode.label}
        options={MODES}
        value={mode}
        onChange={(next) => void store.setConfig({ mode: next })}
      />
      <div className="flex flex-col gap-2">
        <span className="flex items-baseline justify-between">
          <span className="text-[13px] text-tx2">{text.label}</span>
          <span className="font-mono text-[17px] font-bold text-tx tabular-nums">
            {text.value(value)}
          </span>
        </span>
        <RangeSlider
          key={mode}
          label={text.label}
          value={value}
          {...(smart ? { ...LIMIT, marker: LIMIT.recommended } : DEBOUNCE)}
          valueText={text.value(value)}
          onChange={(next) => void store.setConfig(smart ? { limit: next } : { debounceMs: next })}
        />
      </div>
      <p
        className={`m-0 min-h-9 text-[12.5px] leading-snug ${tight || over ? 'text-warnt' : 'text-mut'}`}
      >
        {help}
      </p>
    </section>
  );
}
