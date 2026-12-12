import { X } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { useT } from '../i18n';
import type { ThemeChoice } from '../state/theme';
import { Logo } from './ui/Logo';
import { Segmented } from './ui/Segmented';

type Tab = 'general' | 'behaviour' | 'stats' | 'about';
const TABS: readonly Tab[] = ['general', 'behaviour', 'stats', 'about'];

function Row({ label, desc, children }: { label: string; desc: string; children: ReactNode }) {
  return (
    <div className="flex items-center gap-4 border-b border-line py-[13px] last:border-b-0">
      <span className="flex flex-auto flex-col gap-1">
        <span className="text-[14px] leading-[1.3] font-semibold text-tx">{label}</span>
        <span className="text-[12.5px] text-mut">{desc}</span>
      </span>
      {children}
    </div>
  );
}

/** Éléments focalisables de la modale, pour garder le focus dedans. */
function focusables(root: HTMLElement): HTMLElement[] {
  return Array.from(
    root.querySelectorAll<HTMLElement>(
      'button:not([disabled]), [href], select, input, [tabindex]:not([tabindex="-1"])',
    ),
  );
}

/** Paramètres en modale : onglets verticaux, Échap ferme, le focus reste dans la modale. */
export function SettingsModal({
  version,
  theme,
  onTheme,
  onClose,
}: {
  version: string;
  theme: ThemeChoice;
  onTheme: (theme: ThemeChoice) => void;
  onClose: () => void;
}) {
  const t = useT();
  const s = t.settings;
  const [tab, setTab] = useState<Tab>('general');
  const dialog = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const first = dialog.current ? focusables(dialog.current)[0] : undefined;
    first?.focus();
    return () => {
      opener?.focus();
    };
  }, []);
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Escape') {
      event.stopPropagation();
      onClose();
      return;
    }
    if (event.key !== 'Tab' || !dialog.current) {
      return;
    }
    const items = focusables(dialog.current);
    const first = items[0];
    const last = items[items.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last?.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first?.focus();
    }
  };
  return (
    <div className="absolute inset-0 z-20 flex items-center justify-center bg-ov">
      <div
        ref={dialog}
        role="dialog"
        aria-modal="true"
        aria-labelledby="wy-set-t"
        onKeyDown={onKeyDown}
        className="flex h-[548px] max-h-[calc(100%-48px)] w-[780px] max-w-[calc(100%-48px)] animate-[wy-in_.18s_ease-out] flex-col overflow-hidden rounded-[20px] border border-line2 bg-card shadow-modal"
      >
        <div className="flex flex-none items-center justify-between border-b border-line py-3.5 pr-3.5 pl-[22px]">
          <h2 id="wy-set-t" className="m-0 font-display text-[18px] leading-none font-bold text-tx">
            {s.title}
          </h2>
          <button
            type="button"
            aria-label={s.close}
            onClick={onClose}
            className="inline-flex size-9 cursor-pointer items-center justify-center rounded-ctl border-0 bg-transparent text-tx2 hover:bg-raise"
          >
            <X size={16} strokeWidth={2} aria-hidden />
          </button>
        </div>
        <div className="flex min-h-0 flex-auto">
          <div
            role="tablist"
            aria-orientation="vertical"
            aria-label={s.sections}
            className="flex w-[196px] flex-none flex-col gap-1 border-r border-line bg-side p-3"
          >
            {TABS.map((id) => (
              <button
                key={id}
                type="button"
                role="tab"
                id={`wy-tab-${id}`}
                aria-selected={tab === id}
                aria-controls="wy-tabpanel"
                onClick={() => {
                  setTab(id);
                }}
                className={`h-[38px] cursor-pointer rounded-ctl border-0 px-3 text-left text-[13px] leading-none font-semibold hover:bg-raise ${tab === id ? 'bg-btint text-tx' : 'bg-transparent text-tx2'}`}
              >
                {s.tabs[id]}
              </button>
            ))}
          </div>
          <div
            id="wy-tabpanel"
            role="tabpanel"
            aria-labelledby={`wy-tab-${tab}`}
            className="min-w-0 flex-auto overflow-auto px-6 pt-1.5 pb-[18px]"
          >
            {tab === 'general' && (
              <Row label={s.theme.label} desc={s.theme.desc}>
                <Segmented<ThemeChoice>
                  label={s.theme.label}
                  value={theme}
                  onChange={onTheme}
                  options={[
                    { value: 'dark', label: s.theme.dark },
                    { value: 'light', label: s.theme.light },
                    { value: 'system', label: s.theme.system },
                  ]}
                />
              </Row>
            )}
            {tab === 'about' && (
              <>
                <div className="flex items-center gap-4 pt-[18px] pb-4">
                  <Logo size={56} />
                  <span className="flex flex-col gap-[7px]">
                    <b className="font-display text-[18px] leading-none font-bold text-tx">
                      {t.app.name}
                    </b>
                    <span className="text-[13px] text-tx2">{s.about.tagline}</span>
                  </span>
                </div>
                {[
                  [s.about.version, version],
                  [s.about.publisher, s.about.publisherValue],
                  [s.about.website, s.about.websiteValue],
                ].map(([k, v]) => (
                  <div key={k} className="flex h-[38px] items-center gap-4 border-t border-line">
                    <span className="w-[150px] flex-none text-[13px] text-mut">{k}</span>
                    <span className="min-w-0 flex-auto truncate font-mono text-[13px] leading-[1.2] font-medium text-tx1">
                      {v}
                    </span>
                  </div>
                ))}
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
