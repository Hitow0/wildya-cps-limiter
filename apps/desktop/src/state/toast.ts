import { createContext, useContext } from 'react';

export type ToastTone = 'ok' | 'info' | 'warn' | 'neutral';

export interface Toast {
  title: string;
  sub: string;
  tone: ToastTone;
  id: number;
}

export type ShowToast = (title: string, sub: string, tone?: ToastTone) => void;

export const ToastContext = createContext<ShowToast>(() => undefined);

/** Affiche une notification interne. */
export function useToast(): ShowToast {
  return useContext(ToastContext);
}
