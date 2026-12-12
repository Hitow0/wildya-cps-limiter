import { ChevronRight } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';
import { Timeline, TimelineAxis, TimelineLegend } from '../components/Timeline';
import { CardLabel } from '../components/ui/Card';
import { useT } from '../i18n';
import { useHostSelect } from '../state/HostContext';
import { headLine, isWatching } from '../state/derive';
import { fmtDuration } from '../state/format';
import { useHostNow } from '../state/useHostNow';
import { CpsCard } from './dashboard/CpsCard';
import { LimitCard } from './dashboard/LimitCard';
import { ModeCard } from './dashboard/ModeCard';
import { SessionCard } from './dashboard/SessionCard';
import { StateCard } from './dashboard/StateCard';

const LIVE_MS = 6000;

/** Durée de la session, rafraîchie chaque seconde sans faire rendre le reste de la page. */
function SessionClock() {
  const t = useT();
  const started = useHostSelect((v) => v.totals.startedMs, 0);
  const now = useHostNow(1000);
  return (
    <span className="flex-none font-mono text-[12px] leading-none font-medium text-mut">
      {t.dashboard.sessionClock(fmtDuration(now - started))}
    </span>
  );
}

function Head() {
  const t = useT();
  const status = useHostSelect((v) => v.status, null);
  const config = useHostSelect((v) => v.config, null);
  return (
    <PageHeader
      title={t.pages.dashboard.title}
      subtitle={status && config ? headLine(status, config, t) : ''}
    >
      <SessionClock />
    </PageHeader>
  );
}

/** Tableau de bord : CPS en direct, état, mode, limite, session et clics des 6 dernières secondes. */
export function Dashboard({ onNavigate }: { onNavigate: (screen: 'clicks' | 'limiter') => void }) {
  const t = useT();
  const watching = useHostSelect((v) => isWatching(v.status), false);
  const l = t.dashboard.live;
  return (
    <div className="flex max-w-[1240px] flex-col gap-3.5">
      <Head />
      <div className="grid grid-cols-3 gap-3.5">
        <CpsCard
          onScope={() => {
            onNavigate('limiter');
          }}
        />
        <StateCard />
        <ModeCard />
        <LimitCard />
        <SessionCard />
        <section
          aria-label={l.title}
          className="@container col-span-3 flex flex-col gap-2.5 rounded-card border border-line bg-card px-5 pt-4 pb-3.5"
        >
          <div className="flex flex-wrap items-center gap-[18px]">
            <CardLabel>{l.title}</CardLabel>
            <TimelineLegend />
            <span className="flex-auto" />
            {watching && <span className="text-[12px] text-mut @max-[900px]:hidden">{l.hint}</span>}
            <button
              type="button"
              onClick={() => {
                onNavigate('clicks');
              }}
              className="inline-flex h-[30px] cursor-pointer items-center gap-1.5 rounded-[9px] border-0 bg-transparent px-2.5 text-[12.5px] leading-none font-semibold text-bt hover:bg-raise"
            >
              {l.detail}
              <ChevronRight size={14} strokeWidth={2} aria-hidden />
            </button>
          </div>
          <Timeline windowMs={LIVE_MS} />
          <TimelineAxis windowMs={LIVE_MS} />
        </section>
      </div>
    </div>
  );
}
