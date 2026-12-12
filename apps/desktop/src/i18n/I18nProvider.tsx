import type { ReactNode } from 'react';
import { fr } from './fr';
import { I18nContext } from './index';

/** Fournit les chaînes de la langue choisie. */
export function I18nProvider({ children }: { children: ReactNode }) {
  return <I18nContext.Provider value={fr}>{children}</I18nContext.Provider>;
}
