import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import { ToastContext, type ShowToast, type Toast, type ToastTone } from '../state/toast';

/** Durée d'affichage d'une notification interne. */
const TOAST_MS = 2800;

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
  info: 'bg-bt',
  warn: 'bg-warn',
  neutral: 'bg-knob',
};

function ToastView({ toast }: { toast: Toast }) {
  return (
    <div
      role="status"
      className="absolute right-[22px] bottom-[22px] z-30 flex max-w-[420px] animate-[wy-in_.18s_ease-out] items-center gap-3 rounded-[14px] border border-line2 bg-raise px-4 py-3 shadow-modal"
    >
      <span
        className={`inline-flex size-6 flex-none items-center justify-center rounded-full text-[#06101F] ${TONE[toast.tone]}`}
      >
        <svg
          width="13"
          height="13"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="3"
          strokeLinecap="round"
          aria-hidden="true"
        >
          <path d="M12 8v5" />
          <path d="M12 17h.01" />
        </svg>
      </span>
      <span className="flex flex-col gap-[3px]">
        <b className="text-[14px] font-semibold text-tx">{toast.title}</b>
        <span className="text-[12.5px] text-tx2">{toast.sub}</span>
      </span>
    </div>
  );
}
