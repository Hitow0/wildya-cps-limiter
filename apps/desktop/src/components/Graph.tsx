import { useState, type MouseEvent } from 'react';
import { useHostStore } from '../state/HostContext';
import { GRAPH_MS, isRemoved, type HostView } from '../state/hostStore';
import { useHostNow } from '../state/useHostNow';
import { t } from '../text';
import type { Click } from '../types/contract';

/** Distance maximale entre le curseur et la barre survolée. */
const REACH_MS = 60;

function buttonOf(e: MouseEvent) {
  return e.button === 0 ? 'left' : e.button === 2 ? 'right' : null;
}

/**
 * Une barre par clic des quatre dernières secondes : haute et bleue si le jeu l'a reçu, courte et
 * hachurée s'il a été retiré. Survolé, le graphe se fige et dit pourquoi sous le cadre. C'est aussi
 * la zone d'essai : un clic dans le cadre passe par un moteur à part, avec les réglages en vigueur.
 */
export function Graph({ view }: { view: HostView }) {
  const store = useHostStore();
  const [hover, setHover] = useState<{ at: number; click: Click | null } | null>(null);
  const live = useHostNow(33, hover !== null);
  const now = hover?.at ?? live;

  // Les barres sont placées dans un repère qui ne change qu'une fois par fenêtre ; seul le ruban
  // glisse, par une transformation, sans recalculer la mise en page 30 fois par seconde.
  const anchor = Math.floor(now / GRAPH_MS) * GRAPH_MS;
  const percent = (ms: number) => `${((ms / GRAPH_MS) * 100).toFixed(3)}%`;
  const clicks = view.clicks
    .concat(view.trial)
    .filter((c) => c.tMs <= now && c.tMs >= now - GRAPH_MS);
  const removed = clicks.filter(isRemoved).length;

  const send = (e: MouseEvent, down: boolean) => {
    const button = buttonOf(e);
    if (button) {
      setHover(null);
      void store.trialPress(button, down, e.timeStamp);
    }
  };
  const point = (e: MouseEvent<HTMLDivElement>) => {
    const at = hover?.at ?? store.hostNow();
    // Pendant un essai, la souris bouge un peu à chaque clic : le graphe ne doit pas se figer.
    if (at - (view.trial.at(-1)?.tMs ?? -Infinity) < 1000) {
      return;
    }
    const box = e.currentTarget.getBoundingClientRect();
    const target = at - (1 - (e.clientX - box.left) / box.width) * GRAPH_MS;
    let click: Click | null = null;
    let gap = REACH_MS;
    for (const c of clicks) {
      if (Math.abs(c.tMs - target) < gap) {
        gap = Math.abs(c.tMs - target);
        click = c;
      }
    }
    setHover(click ? { at, click } : null);
  };

  return (
    <div className="flex flex-col gap-2">
      <div
        role="img"
        aria-label={t.graph.summary(GRAPH_MS / 1000, clicks.length - removed, removed)}
        onMouseMove={point}
        onMouseLeave={() => {
          setHover(null);
        }}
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
        className="relative h-16 cursor-pointer overflow-hidden rounded-ctl border border-line bg-hollow hover:border-line2"
      >
        <div
          className="absolute inset-0 will-change-transform"
          style={{ transform: `translateX(${percent(GRAPH_MS + anchor - now)})` }}
        >
          {clicks.map((c) => (
            <span
              key={c.id}
              data-removed={isRemoved(c)}
              className={`absolute bottom-2 -ml-px rounded-[1px] ${isRemoved(c) ? 'wy-hatch h-5 w-[3px] bg-blk' : c.reason === 'injected' ? 'h-3 w-0.5 bg-ign' : 'h-11 w-0.5 bg-ok'}`}
              style={{
                left: percent(c.tMs - anchor),
                opacity: hover?.click && hover.click.id !== c.id ? 0.35 : 1,
              }}
            />
          ))}
        </div>
        {clicks.length === 0 && (
          <span className="absolute inset-0 flex items-center justify-center text-[12.5px] text-mut">
            {t.graph.hint}
          </span>
        )}
      </div>
      <span className="flex h-4 items-center gap-4 text-[12px] leading-none text-mut">
        {hover?.click ? (
          <span className="text-tx1">{t.reason[hover.click.reason]}</span>
        ) : (
          <>
            <span className="inline-flex items-center gap-1.5">
              <span className="h-2.5 w-0.5 rounded-[1px] bg-ok" aria-hidden="true" />
              {t.graph.passed}
            </span>
            <span className="inline-flex items-center gap-1.5">
              <span className="wy-hatch h-2.5 w-[3px] rounded-[2px] bg-blk" aria-hidden="true" />
              {t.graph.removed}
            </span>
          </>
        )}
      </span>
    </div>
  );
}
