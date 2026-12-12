import { CardLabel } from '../../components/ui/Card';
import { PowerSwitch } from '../../components/PowerSwitch';
import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import { useActions } from '../../state/useActions';
import type { Mode } from '../../types/contract';

/** Mode : interrupteur du limiteur, Smart ou No Debounce. */
export function ModeCard() {
  const t = useT().dashboard.mode;
  const config = useHostSelect((v) => v.config, null);
  const actions = useActions();
  if (!config) {
    return null;
  }
  const nd = config.mode === 'noDebounce';
  const rows: { mode: Mode; label: string; hint: string }[] = [
    { mode: 'smart', label: t.smart, hint: t.smartHint(config.limit) },
    { mode: 'noDebounce', label: t.noDebounce, hint: t.noDebounceHint },
  ];
  return (
    <section
      aria-label={t.title}
      className="flex flex-col gap-3 rounded-card border border-line bg-card px-5 py-[18px]"
    >
      <div className="flex items-center justify-between gap-2.5">
        <CardLabel>{t.title}</CardLabel>
        <PowerSwitch />
      </div>
      <div role="radiogroup" aria-label={t.group} className="@container flex flex-col gap-1.5">
        {rows.map((r) => {
          const checked = config.mode === r.mode;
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
              className={`flex h-10 cursor-pointer items-center gap-2.5 rounded-[11px] border px-3 text-left text-tx ${box}`}
            >
              <span
                className={`inline-flex size-4 flex-none items-center justify-center rounded-full border-2 ${ring}`}
              >
                <span className={`size-2 rounded-full ${dot}`} />
              </span>
              <span className="flex-auto text-[13px] leading-none font-semibold whitespace-nowrap">
                {r.label}
              </span>
              {/* Fenêtre étroite : le rappel de la limite cède la place au nom du mode. */}
              <span className="font-mono text-[11.5px] leading-none font-medium whitespace-nowrap text-mut @max-[250px]:hidden">
                {r.hint}
              </span>
            </button>
          );
        })}
      </div>
      <p className={`m-0 text-[12.5px] leading-normal ${nd ? 'text-warnt' : 'text-tx2'}`}>
        {nd ? t.noDebounceDesc : t.smartDesc}
      </p>
    </section>
  );
}
