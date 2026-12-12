import { useT } from '../../i18n';
import { useHostStore, useHostView } from '../../state/HostContext';
import { isOverServer, isWatching } from '../../state/derive';
import { fluidity, regularity } from '../../state/metrics';

/** Six chiffres de la dernière seconde et de la session. */
export function Kpis() {
  const t = useT().pages.clicks.kpi;
  const view = useHostView();
  const store = useHostStore();
  if (!view) {
    return null;
  }
  const { cps, config, totals } = view;
  const watching = isWatching(view.status);
  const now = store.hostNow();
  const fl = watching ? fluidity(view.clicks, now) : null;
  const rg = watching ? regularity(view.clicks, now) : null;
  const over = isOverServer(config, cps);
  const items = [
    { k: t.detected, v: t.cps(cps.detected), c: 'text-tx' },
    { k: t.passed, v: t.cps(cps.passed), c: over ? 'text-blkt' : 'text-bt' },
    { k: t.blocked, v: t.cps(cps.blocked), c: cps.blocked ? 'text-blkt' : 'text-tx' },
    {
      k: t.fluidity,
      v: fl === null ? '—' : `${String(fl)} %`,
      c: fl === null ? 'text-mut' : fl >= 90 ? 'text-mint' : 'text-warnt',
    },
    {
      k: t.regularity,
      v: rg === null ? '—' : t.jitter(rg),
      c: rg === null ? 'text-mut' : 'text-tx',
      help: t.regularityHelp,
    },
    { k: t.peak, v: t.cps(totals.peakCps), c: 'text-tx' },
  ];
  return (
    // Fenêtre étroite : deux lignes de trois plutôt qu'une ligne qui déborde.
    <div className="@container">
      <dl className="m-0 grid grid-cols-6 gap-2.5 @max-[900px]:grid-cols-3">
        {items.map((i) => (
          <div
            key={i.k}
            title={i.help}
            className="flex h-[46px] items-center justify-between gap-2 rounded-[13px] border border-line bg-card px-3.5"
          >
            <dt className="text-[12.5px] whitespace-nowrap text-tx2">{i.k}</dt>
            <dd
              className={`m-0 font-mono text-[15px] leading-none font-bold whitespace-nowrap tabular-nums ${i.c}`}
            >
              {i.v}
            </dd>
          </div>
        ))}
      </dl>
    </div>
  );
}
