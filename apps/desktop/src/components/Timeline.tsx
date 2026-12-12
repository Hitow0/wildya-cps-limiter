import { useMemo, useState, type MouseEvent } from 'react';
import { useT } from '../i18n';
import { useHostSelect, useHostStore } from '../state/HostContext';
import { isWatching } from '../state/derive';
import { fmtClock, fmtInt, fmtMs } from '../state/format';
import { useDisplay } from '../state/display';
import { useHostNow } from '../state/useHostNow';
import { outcomeOf, whyOf } from '../state/why';
import type { Click, Outcome } from '../types/contract';

const COLOR: Record<Outcome, string> = {
  passed: 'bg-ok',
  blocked: 'bg-blk wy-hatch',
  ignored: 'bg-ign',
};
const HEIGHT: Record<'dash' | 'big', Record<Outcome, number>> = {
  dash: { passed: 70, blocked: 44, ignored: 26 },
  big: { passed: 126, blocked: 78, ignored: 46 },
};
const NO_CLICKS: readonly Click[] = [];

/** Légende des trois états d'un clic. */
export function TimelineLegend() {
  const t = useT().timeline;
  const item = (cls: string, label: string) => (
    <span className="inline-flex items-center gap-1.5">
      <span className={`size-2.5 rounded-[2px] ${cls}`} aria-hidden="true" />
      {label}
    </span>
  );
  return (
    <span className="inline-flex items-center gap-4 text-[12px] text-tx2">
      {item('bg-ok', t.passed)}
      {item('bg-blk wy-hatch', t.blocked)}
      {item('bg-ign', t.ignoredLegend)}
    </span>
  );
}

/**
 * Une barre par appui physique sur les `windowMs` dernières millisecondes, qui défile à 30 images
 * par seconde. Survolée, elle se fige et montre la raison de l'appui le plus proche.
 *
 * Les barres et les graduations sont placées par rapport à un repère qui ne change qu'une fois par
 * fenêtre ; seul le ruban qui les porte se déplace, par une transformation. À 25 CPS, une page de
 * 10 s porte 250 barres : les replacer une à une à chaque image coûtait une mise en page complète
 * 30 fois par seconde.
 */
export function Timeline({
  windowMs,
  size = 'dash',
  showBlocked: showBlockedProp,
  paused = false,
}: {
  windowMs: number;
  size?: 'dash' | 'big';
  showBlocked?: boolean;
  /** Fige l'affichage (bouton Pause de la page Clics) ; le moteur continue. */
  paused?: boolean;
}) {
  const t = useT();
  const store = useHostStore();
  const display = useDisplay();
  const showBlocked = showBlockedProp ?? display.showBlocked;
  const clicks = useHostSelect((v) => v.clicks, NO_CLICKS);
  const status = useHostSelect((v) => v.status, null);
  const origin = useHostSelect((v) => v.originEpochMs, 0);
  const [hover, setHover] = useState<{ frozenAt: number; id: number | null } | null>(null);
  const live = useHostNow(33, paused || hover !== null);
  const now = hover?.frozenAt ?? live;
  const heights = HEIGHT[size];
  const barWidth = windowMs <= 10_000 ? 3 : 2;

  // Repère des barres : début de la fenêtre en cours. Le ruban est décalé de `shift` % de sa
  // largeur ; une barre à `at` % du repère s'affiche à `100 + shift + at` % de la timeline.
  const anchor = Math.floor(now / windowMs) * windowMs;
  const shift = ((anchor - now) / windowMs) * 100;
  const at = (tMs: number) => ((tMs - anchor) / windowMs) * 100;

  const visible = useMemo(() => {
    const out: { click: Click; x: number; outcome: Outcome }[] = [];
    for (let i = clicks.length - 1; i >= 0; i -= 1) {
      const c = clicks[i];
      if (!c || c.tMs > now) {
        continue;
      }
      if (c.tMs < now - windowMs) {
        break;
      }
      const outcome = outcomeOf(c);
      if (outcome === 'blocked' && !showBlocked) {
        continue;
      }
      out.push({ click: c, x: (1 - (now - c.tMs) / windowMs) * 100, outcome });
    }
    return out;
  }, [clicks, now, windowMs, showBlocked]);

  const ticks: number[] = [];
  for (let sec = Math.ceil((now - windowMs) / 1000); sec * 1000 <= now; sec += 1) {
    ticks.push(sec * 1000);
  }

  const counts = { passed: 0, blocked: 0, ignored: 0 };
  for (const v of visible) {
    counts[v.outcome] += 1;
  }

  const onMove = (e: MouseEvent<HTMLDivElement>) => {
    const frozenAt = hover?.frozenAt ?? store.hostNow();
    const r = e.currentTarget.getBoundingClientRect();
    const at = frozenAt - (1 - (e.clientX - r.left) / r.width) * windowMs;
    let best: number | null = null;
    let bestGap = windowMs * 0.02;
    for (const v of visible) {
      const gap = Math.abs(v.click.tMs - at);
      if (gap < bestGap) {
        bestGap = gap;
        best = v.click.id;
      }
    }
    if (!hover || hover.id !== best) {
      setHover({ frozenAt, id: best });
    }
  };

  const hovered = hover?.id == null ? undefined : visible.find((v) => v.click.id === hover.id);
  const empty = !status
    ? ''
    : status.engine === 'stopped'
      ? t.timeline.emptyOff
      : !isWatching(status)
        ? t.timeline.emptyIdle
        : t.timeline.empty;
  const label: Record<Outcome, string> = {
    passed: t.timeline.passed,
    blocked: t.timeline.blocked,
    ignored: t.timeline.ignored,
  };

  return (
    <div
      role="img"
      aria-label={t.timeline.summary(
        Math.round(windowMs / 1000),
        counts.passed,
        counts.blocked,
        counts.ignored,
      )}
      onMouseEnter={() => {
        setHover({ frozenAt: store.hostNow(), id: null });
      }}
      onMouseMove={onMove}
      onMouseLeave={() => {
        setHover(null);
      }}
      className={`relative overflow-hidden rounded-[12px] border border-line bg-hollow ${size === 'big' ? 'h-[170px]' : 'h-24'}`}
    >
      <div
        className="absolute inset-0 will-change-transform"
        style={{ transform: `translateX(${(100 + shift).toFixed(3)}%)` }}
      >
        {ticks.map((tMs) => (
          <span
            key={tMs}
            className="absolute inset-y-0 w-px bg-line"
            style={{ left: `${at(tMs).toFixed(3)}%` }}
          />
        ))}
        {visible.map(({ click, outcome }) => {
          const on = hovered?.click.id === click.id;
          return (
            <span
              key={click.id}
              className={`absolute -ml-px rounded-[2px] ${size === 'big' ? 'bottom-2.5' : 'bottom-2'} ${COLOR[outcome]}`}
              style={{
                left: `${at(click.tMs).toFixed(3)}%`,
                width: on ? barWidth + 2 : barWidth,
                height: heights[outcome],
                opacity: hovered && !on ? 0.35 : 1,
              }}
            />
          );
        })}
      </div>
      {visible.length === 0 && (
        <span className="absolute inset-0 flex items-center justify-center text-[13px] text-mut">
          {empty}
        </span>
      )}
      {hovered && size === 'dash' && (
        <span
          className="pointer-events-none absolute top-1.5 z-[3] flex w-[270px] -translate-x-1/2 flex-col gap-[5px] rounded-tip bg-tipbg px-3 py-[9px] text-tiptx shadow-[0_12px_30px_-12px_rgba(0,0,0,.6)]"
          style={{ left: `${Math.min(84, Math.max(16, hovered.x)).toFixed(2)}%` }}
        >
          <span className="flex items-center gap-[7px] text-[13px] leading-none font-bold">
            <span className={`size-2 rounded-[2px] ${COLOR[hovered.outcome]}`} />
            {label[hovered.outcome]}
            <span className="ml-auto font-mono text-[11px] leading-none font-medium text-tipmut">
              {fmtClock(origin + hovered.click.tMs)}
            </span>
          </span>
          <span className="text-[12px] leading-[1.4]">{whyOf(hovered.click, t)}</span>
        </span>
      )}
      {hovered && size === 'big' && (
        <span
          className="pointer-events-none absolute top-2.5 z-[3] flex w-[290px] -translate-x-1/2 flex-col gap-1.5 rounded-tip bg-tipbg px-3 py-2.5 text-tiptx shadow-[0_12px_30px_-12px_rgba(0,0,0,.6)]"
          style={{ left: `${Math.min(84, Math.max(16, hovered.x)).toFixed(2)}%` }}
        >
          <span className="flex justify-between font-mono text-[11px] leading-none font-medium text-tipmut">
            <span>{t.tip.click(fmtInt(hovered.click.id))}</span>
            <span>{fmtClock(origin + hovered.click.tMs)}</span>
          </span>
          <span className="flex items-center gap-[7px] text-[13px] leading-none font-bold">
            <span className={`size-2 rounded-[2px] ${COLOR[hovered.outcome]}`} />
            {label[hovered.outcome]}
            {hovered.click.gapMs !== null && (
              <span className="ml-auto font-mono text-[11px] leading-none font-medium text-tipmut">
                {t.tip.gap(fmtMs(hovered.click.gapMs))}
              </span>
            )}
          </span>
          <span className="text-[12px] leading-[1.45]">{whyOf(hovered.click, t)}</span>
          <span className="text-[11.5px] text-tipmut">{t.tip.release}</span>
        </span>
      )}
    </div>
  );
}

/** Graduation sous une timeline : de −N s à « maintenant ». */
export function TimelineAxis({ windowMs, marks = 4 }: { windowMs: number; marks?: number }) {
  const t = useT().timeline;
  const labels: string[] = [];
  for (let i = 0; i < marks; i += 1) {
    const sec = Math.round((windowMs / 1000) * (1 - i / (marks - 1)));
    labels.push(i === marks - 1 ? t.now : t.ago(sec));
  }
  return (
    <div
      className="flex justify-between font-mono text-[11px] leading-none font-medium text-mut"
      aria-hidden="true"
    >
      {labels.map((l) => (
        <span key={l}>{l}</span>
      ))}
    </div>
  );
}
