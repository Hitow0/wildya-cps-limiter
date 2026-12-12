import { useEffect, useRef, useState, type MouseEvent } from 'react';
import { CardLabel } from '../../components/ui/Card';
import { useT } from '../../i18n';
import { useHostSelect, useHostStore } from '../../state/HostContext';
import { useToast } from '../../state/toast';
import type { Button, Reason } from '../../types/contract';

const SPAN_MS = 3000;

interface Press {
  id: number;
  /** Instant d'affichage (`performance.now()`), pas celui envoyé au moteur. */
  shownAt: number;
  blocked: boolean;
}

const BLOCKED: readonly Reason[] = ['limit', 'sameTick', 'burst', 'bounce'];

/** Instant courant, image par image jusqu'à `until`, puis figé : rien ne tourne au repos. */
function useFrameNow(until: number): number {
  const [now, setNow] = useState(() => performance.now());
  useEffect(() => {
    let frame = requestAnimationFrame(function loop() {
      const t = performance.now();
      setNow(t);
      if (t < until) {
        frame = requestAnimationFrame(loop);
      }
    });
    return () => {
      cancelAnimationFrame(frame);
    };
  }, [until]);
  return now;
}

function buttonOf(e: MouseEvent): Button | null {
  return e.button === 0 ? 'left' : e.button === 2 ? 'right' : null;
}

/**
 * Zone d'essai : chaque front de la souris dans le cadre part au moteur d'essai de l'hôte, une
 * instance à part qui applique les réglages en vigueur. Rien n'entre dans la session.
 */
export function TrialZone() {
  const t = useT().pages.limiter.trial;
  const store = useHostStore();
  const toast = useToast();
  const config = useHostSelect((v) => v.config, null);
  const [presses, setPresses] = useState<Press[]>([]);
  const next = useRef(0);
  const failed = useRef(false);
  const now = useFrameNow((presses.at(-1)?.shownAt ?? -Infinity) + SPAN_MS);

  const send = (e: MouseEvent, down: boolean) => {
    const button = buttonOf(e);
    if (!button) {
      return;
    }
    const shownAt = performance.now();
    const tMs = e.timeStamp > 0 ? e.timeStamp : shownAt;
    store
      .trialPress({ button, down, tMs })
      .then((reason) => {
        if (!reason) {
          return;
        }
        next.current += 1;
        const press = { id: next.current, shownAt, blocked: BLOCKED.includes(reason) };
        setPresses((list) => [...list.filter((p) => shownAt - p.shownAt < SPAN_MS), press]);
      })
      .catch(() => {
        if (!failed.current) {
          failed.current = true;
          toast(t.failed, '', 'warn');
        }
      });
  };

  const recent = presses.filter((p) => now - p.shownAt < SPAN_MS);
  const lastSecond = recent.filter((p) => now - p.shownAt < 1000);
  const cps = lastSecond.filter((p) => !p.blocked).length;
  const passed = recent.filter((p) => !p.blocked).length;
  const limit = !config || config.mode === 'noDebounce' ? t.unfiltered : t.limit(config.limit);

  return (
    <section
      aria-label={t.title}
      className="flex flex-col gap-2.5 rounded-card border border-line bg-card px-5 py-[18px]"
    >
      <div className="flex items-center justify-between gap-2.5">
        <CardLabel>{t.title}</CardLabel>
        <span className="text-[12px] text-mut">{t.aside}</span>
      </div>
      <div
        onMouseDown={(e) => {
          e.preventDefault();
          send(e, true);
        }}
        onMouseUp={(e) => {
          send(e, false);
        }}
        onContextMenu={(e) => {
          e.preventDefault();
        }}
        className="relative h-[214px] cursor-crosshair overflow-hidden rounded-[14px] border border-dashed border-line2 bg-hollow select-none"
      >
        <span className="absolute top-3.5 right-[92px] left-4 flex flex-col gap-[5px]">
          <span className="text-[14px] leading-tight font-semibold">{t.cta}</span>
          <span className="text-[12px] text-mut">{t.sub}</span>
        </span>
        <span className="absolute top-3 right-4 flex items-baseline gap-[5px]">
          <span
            className={`font-mono text-[28px] leading-none font-bold tabular-nums ${cps > 0 ? 'text-bt' : 'text-tx'}`}
          >
            {cps}
          </span>
          <span className="text-[12px] text-mut">CPS</span>
        </span>
        <span className="absolute inset-x-0 bottom-0 h-[86px]" aria-hidden="true">
          {recent.map((p) => (
            <span
              key={p.id}
              className={`absolute bottom-2.5 -ml-0.5 w-1 rounded-[2px] ${p.blocked ? 'wy-hatch h-9 bg-blk' : 'h-[58px] bg-ok'}`}
              style={{ left: `${String((1 - (now - p.shownAt) / SPAN_MS) * 100)}%` }}
            />
          ))}
        </span>
      </div>
      <span className="font-mono text-[12px] leading-none font-medium text-tx2">
        {t.summary(passed, recent.length - passed, limit)}
      </span>
      <p className="m-0 text-[12.5px] leading-normal text-mut">{t.note}</p>
    </section>
  );
}
