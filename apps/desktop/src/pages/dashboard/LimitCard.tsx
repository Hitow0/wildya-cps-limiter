import { LimitControl } from '../../components/LimitControl';
import { CardLabel } from '../../components/ui/Card';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';

/** Limite CPS, inactive (atténuée) en No Debounce. */
export function LimitCard() {
  const t = useT().dashboard.limit;
  const limit = useHostSelect((v) => v.config.limit, 18);
  const nd = useHostSelect((v) => v.config.mode === 'noDebounce', false);
  return (
    <section
      aria-label={t.title}
      className={`flex flex-col gap-3 rounded-card border border-line bg-card px-5 py-[18px] ${nd ? 'opacity-50' : ''}`}
    >
      <div className="flex items-center justify-between gap-2.5">
        <CardLabel>{t.title}</CardLabel>
        <span className="text-[12px] text-mut">{nd ? t.inactive : t.now}</span>
      </div>
      <LimitControl limit={limit} disabled={nd} />
    </section>
  );
}
