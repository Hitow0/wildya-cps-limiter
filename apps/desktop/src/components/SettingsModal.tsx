import { X } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { useT } from '../i18n';
import type { ThemeChoice } from '../state/theme';
import { AboutTab } from './settings/AboutTab';
import { BehaviourTab } from './settings/BehaviourTab';
import { GeneralTab } from './settings/GeneralTab';
import { StatsTab } from './settings/StatsTab';

type Tab = 'general' | 'behaviour' | 'stats' | 'about';
const TABS: readonly Tab[] = ['general', 'behaviour', 'stats', 'about'];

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
  theme,
  onTheme,
  onClose,
}: {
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
            {tab === 'general' && <GeneralTab theme={theme} onTheme={onTheme} />}
            {tab === 'behaviour' && <BehaviourTab />}
            {tab === 'stats' && <StatsTab />}
            {tab === 'about' && <AboutTab />}
          </div>
        </div>
      </div>
    </div>
  );
}
