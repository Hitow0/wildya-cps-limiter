import { Minus, Settings, X } from 'lucide-react';
import { appWindow } from '../services/window';
import { t } from '../text';
import { Logo } from './ui/Logo';

const BUTTON =
  'inline-flex h-10 w-11 cursor-pointer items-center justify-center border-0 bg-transparent text-tx2 hover:bg-raise';

/** Barre de titre de la fenêtre sans décoration : zone de glisser, paramètres, réduire, fermer. */
export function TitleBar({ onSettings }: { onSettings: () => void }) {
  return (
    <header className="flex h-10 flex-none items-center bg-bg">
      <span
        data-tauri-drag-region
        className="flex h-full min-w-0 flex-auto items-center gap-2 pl-4"
      >
        <Logo size={16} />
        <h1
          data-tauri-drag-region
          className="m-0 text-[12.5px] leading-none font-semibold text-tx1"
        >
          {t.name}
        </h1>
      </span>
      <button type="button" aria-label={t.window.settings} className={BUTTON} onClick={onSettings}>
        <Settings size={15} aria-hidden />
      </button>
      <button
        type="button"
        aria-label={t.window.minimize}
        className={BUTTON}
        onClick={() => void appWindow.minimize()}
      >
        <Minus size={15} aria-hidden />
      </button>
      <button
        type="button"
        aria-label={t.window.close}
        className={`${BUTTON} hover:bg-[#C42B1C] hover:text-white`}
        onClick={() => void appWindow.close()}
      >
        <X size={15} aria-hidden />
      </button>
    </header>
  );
}
