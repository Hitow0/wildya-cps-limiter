import { useT } from '../../i18n';
import { CardLabel } from '../../components/ui/Card';
import { useHostStore, useHostView } from '../../state/HostContext';
import { isWatching } from '../../state/derive';
import { fmtInt, fmtPercent } from '../../state/format';
import { fluidity } from '../../state/metrics';
import { useActions } from '../../state/useActions';

/** Totaux de la session et fluidité des 10 dernières secondes. */
export function SessionCard() {
  const t = useT().dashboard.session;
  const view = useHostView();
  const store = useHostStore();
  const actions = useActions();
  if (!view) {
    return null;
  }
  const { totals } = view;
  const fl = isWatching(view.status) ? fluidity(view.clicks, store.hostNow()) : null;
  const rows = [
    { k: t.detected, v: fmtInt(totals.detected), c: 'text-tx' },
    { k: t.passed, v: fmtInt(totals.passed), c: 'text-bt' },
    { k: t.blocked, v: fmtInt(totals.blocked), c: totals.blocked ? 'text-blkt' : 'text-tx' },
    { k: t.share, v: fmtPercent(totals.blocked, totals.detected), c: 'text-tx' },
    {
      k: t.fluidity,
      v: fl === null ? '—' : `${String(fl)} %`,
      c: fl === null ? 'text-mut' : fl >= 90 ? 'text-mint' : 'text-warnt',
      help: t.fluidityHelp,
    },
  ];
  return (
    <section
      aria-label={t.title}
      className="flex flex-col gap-1.5 rounded-card border border-line bg-card px-5 pt-[18px] pb-3"
    >
      <div className="mb-1 flex items-center justify-between gap-2.5">
        <CardLabel>{t.title}</CardLabel>
        <button
          type="button"
          onClick={() => void actions.resetStats()}
          className="h-[26px] cursor-pointer rounded-[8px] border-0 bg-transparent px-[9px] text-[12px] leading-none font-semibold text-bt hover:bg-raise"
        >
          {t.reset}
        </button>
      </div>
      <dl className="m-0 flex flex-col">
        {rows.map((r, i) => (
          <div
            key={r.k}
            title={r.help}
            className={`flex h-[30px] items-center justify-between gap-2.5 ${i ? 'border-t border-line' : ''}`}
          >
            <dt className="text-[13px] text-tx2">{r.k}</dt>
            <dd className={`m-0 font-mono text-[14px] leading-none font-bold tabular-nums ${r.c}`}>
              {r.v}
            </dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
