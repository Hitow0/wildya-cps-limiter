import { Minus, Square, X } from 'lucide-react';
import { useT } from '../i18n';
import { appWindow } from '../services/window';
import { Logo } from './ui/Logo';

const BUTTON =
  'inline-flex h-[38px] w-[46px] cursor-pointer items-center justify-center border-0 bg-transparent text-tx2';

/** Barre de titre de la fenêtre sans décoration : 38 px, zone de glisser, trois boutons Windows. */
export function TitleBar({ version }: { version: string }) {
  const t = useT();
  return (
    <div className="flex h-[38px] flex-none items-center border-b border-line bg-deep">
      <span
        data-tauri-drag-region
        className="flex h-full min-w-0 flex-auto items-center gap-[9px] px-3.5"
      >
        <Logo size={16} />
        <span data-tauri-drag-region className="text-[12.5px] leading-none font-semibold text-tx1">
          {t.app.name}
        </span>
        <span
          data-tauri-drag-region
          className="font-mono text-[11px] leading-none font-medium text-mut"
        >
          {version}
        </span>
      </span>
      <button
        type="button"
        aria-label={t.titleBar.minimize}
        className={`${BUTTON} hover:bg-raise`}
        onClick={() => void appWindow.minimize()}
      >
        <Minus size={14} strokeWidth={2} aria-hidden />
      </button>
      <button
        type="button"
        disabled
        aria-label={t.titleBar.maximize}
        title={t.titleBar.maximizeOff}
        className={`${BUTTON} cursor-not-allowed text-off`}
      >
        <Square size={12} strokeWidth={2.4} aria-hidden />
      </button>
      <button
        type="button"
        aria-label={t.titleBar.close}
        className={`${BUTTON} hover:bg-[#C42B1C] hover:text-white`}
        onClick={() => void appWindow.close()}
      >
        <X size={14} strokeWidth={2} aria-hidden />
      </button>
    </div>
  );
}
