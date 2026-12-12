import { TriangleAlert } from 'lucide-react';
import { PowerSwitch } from '../../components/PowerSwitch';
import { CardLabel } from '../../components/ui/Card';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { useActions } from '../../state/useActions';
import type { Mode } from '../../types/contract';

/** Activation et mode : interrupteur général, Smart ou No Debounce, avertissement en No Debounce. */
export function ActivationCard() {
  const t = useT();
  const a = t.pages.limiter.activation;
  const mode = useHostSelect((v) => v.config.mode, 'smart');
  const actions = useActions();
  const rows: { mode: Mode; label: string; desc: string; tag?: string }[] = [
    { mode: 'smart', label: t.dashboard.mode.smart, desc: a.smartDesc, tag: a.recommended },
    { mode: 'noDebounce', label: t.dashboard.mode.noDebounce, desc: a.noDebounceDesc },
  ];
  return (
    <section
      aria-label={a.title}
      className="flex flex-col gap-3 rounded-card border border-line bg-card px-5 py-[18px]"
    >
      <div className="flex items-center justify-between gap-2.5">
        <CardLabel>{a.title}</CardLabel>
        <PowerSwitch />
      </div>
      <div role="radiogroup" aria-label={t.dashboard.mode.group} className="flex flex-col gap-2">
        {rows.map((r) => {
          const checked = mode === r.mode;
          const warn = r.mode === 'noDebounce';
          const box = checked
            ? warn
              ? 'border-warn bg-warntint'
              : 'border-blue bg-btint'
            : 'border-line bg-transparent hover:bg-raise';
          const ring = checked ? (warn ? 'border-warn' : 'border-blue') : 'border-line2';
          const dot = checked ? (warn ? 'bg-warn' : 'bg-blue') : 'bg-transparent';
          return (
            <button
              key={r.mode}
              type="button"
              role="radio"
              aria-checked={checked}
              onClick={() => {
                if (!checked) {
                  void actions.setMode(r.mode);
                }
              }}
              className={`flex cursor-pointer items-start gap-3 rounded-[12px] border px-3.5 py-[11px] text-left text-tx ${box}`}
            >
              <span
                className={`mt-px inline-flex size-4 flex-none items-center justify-center rounded-full border-2 ${ring}`}
              >
                <span className={`size-2 rounded-full ${dot}`} />
              </span>
              <span className="flex min-w-0 flex-col gap-1.5">
                <span className="flex items-center gap-2">
                  <span className="text-[14px] leading-none font-semibold">{r.label}</span>
                  {r.tag && (
                    <span className="text-[11.5px] leading-none font-semibold text-bt">
                      {r.tag}
                    </span>
                  )}
                </span>
                <span className="text-[12.5px] leading-snug text-tx2">{r.desc}</span>
              </span>
            </button>
          );
        })}
      </div>
      {mode === 'noDebounce' && (
        <p className="m-0 flex items-start gap-2.5 rounded-[12px] border border-warn/40 bg-warntint px-3.5 py-2.5 text-[12.5px] leading-normal text-warnt">
          <TriangleAlert size={16} strokeWidth={2.2} className="mt-px flex-none" aria-hidden />
          {a.warning}
        </p>
      )}
    </section>
  );
}
