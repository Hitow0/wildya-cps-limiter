import { Pause, Play, RotateCcw } from 'lucide-react';
import { useState } from 'react';
import { PageHeader } from '../components/PageHeader';
import { Timeline, TimelineAxis, TimelineLegend } from '../components/Timeline';
import { CardLabel } from '../components/ui/Card';
import { Pill } from '../components/ui/Pill';
import { Segmented } from '../components/ui/Segmented';
import { useT } from '../i18n';
import { useActions } from '../state/useActions';
import { Histogram } from './clicks/Histogram';
import { Journal } from './clicks/Journal';
import { Kpis } from './clicks/Kpis';

type Span = '5000' | '10000' | '20000';

const BUTTON =
  'inline-flex h-[38px] cursor-pointer items-center gap-[7px] rounded-[11px] border border-line2 bg-transparent px-3.5 text-[13px] leading-none font-semibold text-tx hover:bg-raise';

/** Clics : chiffres, timeline détaillée, histogramme sur 30 s, journal. La pause fige l'affichage. */
export function Clicks() {
  const t = useT();
  const c = t.pages.clicks;
  const actions = useActions();
  const [span, setSpan] = useState<Span>('10000');
  const [paused, setPaused] = useState(false);
  const windowMs = Number(span);
  const spanLabel = c.seconds(windowMs / 1000);
  return (
    <div className="flex max-w-[1240px] flex-col gap-3.5">
      <PageHeader title={c.title} subtitle={c.subtitle}>
        <div className="flex items-center gap-2">
          <Segmented<Span>
            label={c.span}
            value={span}
            onChange={setSpan}
            options={[
              { value: '5000', label: c.seconds(5) },
              { value: '10000', label: c.seconds(10) },
              { value: '20000', label: c.seconds(20) },
            ]}
          />
          <button
            type="button"
            aria-pressed={paused}
            onClick={() => {
              setPaused((p) => !p);
            }}
            className={BUTTON}
          >
            {paused ? (
              <Play size={14} fill="currentColor" aria-hidden />
            ) : (
              <Pause size={14} fill="currentColor" aria-hidden />
            )}
            {paused ? c.resume : c.pause}
          </button>
          <button type="button" onClick={() => void actions.resetStats()} className={BUTTON}>
            <RotateCcw size={14} strokeWidth={2.2} aria-hidden />
            {c.reset}
          </button>
        </div>
      </PageHeader>
      <Kpis />
      <section
        aria-label={c.timeline(spanLabel)}
        className="flex flex-col gap-2.5 rounded-card border border-line bg-card px-5 pt-4 pb-3.5"
      >
        <div className="flex flex-wrap items-center gap-[18px]">
          <CardLabel>{c.timeline(spanLabel)}</CardLabel>
          <TimelineLegend />
          <span className="flex-auto" />
          {paused && <Pill tone="warn" label={c.paused} />}
        </div>
        <Timeline windowMs={windowMs} size="big" paused={paused} />
        <TimelineAxis windowMs={windowMs} marks={5} />
      </section>
      <div className="grid grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)] gap-3.5">
        <Histogram paused={paused} />
        <Journal paused={paused} />
      </div>
    </div>
  );
}
