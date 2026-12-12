import { createContext, useContext } from 'react';
import { fr, type Messages } from './fr';

/** Chaînes de la langue choisie. Seul le français existe pour l'instant (Q6). */
export const I18nContext = createContext<Messages>(fr);

/** Chaînes de la langue courante. */
export function useT(): Messages {
  return useContext(I18nContext);
}

export type { Messages };
