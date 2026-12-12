import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import { ToastContext, type ShowToast, type Toast, type ToastTone } from '../state/toast';

/** Durée d'affichage d'une notification interne (design system : 4 s). */
const TOAST_MS = 4000;

/** Notifications internes : une à la fois, la plus récente remplace la précédente. */
export function ToastProvider({ children }: { children: ReactNode }) {
  const [toast, setToast] = useState<Toast | null>(null);
  const next = useRef(0);
  const show = useCallback<ShowToast>((title, sub, tone = 'info') => {
    next.current += 1;
    setToast({ title, sub, tone, id: next.current });
  }, []);
  useEffect(() => {
    if (!toast) {
      return undefined;
    }
    const timer = setTimeout(() => {
      setToast(null);
    }, TOAST_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [toast]);
  return (
    <ToastContext.Provider value={show}>
      {children}
      {toast && <ToastView key={toast.id} toast={toast} />}
    </ToastContext.Provider>
  );
}

const TONE: Record<ToastTone, string> = {
  ok: 'bg-mint',
  info: 'bg-bt',
  warn: 'bg-warn',
  neutral: 'bg-tx2',
};

/** Pastille de couleur, titre, détail : bas droite de la fenêtre. */
function ToastView({ toast }: { toast: Toast }) {
  return (
    <div
      role="status"
      className="absolute right-[22px] bottom-[22px] z-30 flex max-w-[420px] animate-[wy-in_.18s_ease-out] items-start gap-[11px] rounded-[12px] border border-line2 bg-raise px-3.5 py-3 shadow-modal"
    >
      <span aria-hidden className={`mt-[5px] size-2 flex-none rounded-full ${TONE[toast.tone]}`} />
      <span className="flex flex-col gap-0.5">
        <b className="text-[13.5px] leading-[1.3] font-semibold text-tx">{toast.title}</b>
        {toast.sub && <span className="text-[12.5px] leading-[1.4] text-tx2">{toast.sub}</span>}
      </span>
    </div>
  );
}
