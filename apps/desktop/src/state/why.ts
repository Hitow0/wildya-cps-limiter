import type { Messages } from '../i18n';
import type { Click, Outcome } from '../types/contract';
import { fmtMs } from './format';

/** Part de la limite rendue chaque seconde par le seau du lissage (CPS_ALGORITHM.md). */
const REFILL_SHARE = 0.95;

/** Classe d'affichage d'un appui : les trois états du design system. */
export function outcomeOf(click: Click): Outcome {
  switch (click.reason) {
    case 'passed':
    case 'unfiltered':
      return 'passed';
    case 'injected':
      return 'ignored';
    default:
      return 'blocked';
  }
}

/** Pourquoi le moteur a décidé ainsi, avec les valeurs qu'il a vues au moment de la décision. */
export function whyOf(click: Click, t: Messages): string {
  const w = t.why;
  switch (click.reason) {
    case 'passed':
      return w.passed(click.transmitted, click.limit);
    case 'unfiltered':
      return w.unfiltered;
    case 'limit':
      return w.limit(click.limit);
    case 'bounce':
      return w.bounce(fmtMs(click.causeMs ?? 0), fmtMs(click.debounceMs));
    case 'sameTick':
      return w.sameTick(fmtMs(click.causeMs ?? 0));
    case 'burst':
      return w.burst(Math.round(1000 / (REFILL_SHARE * Math.max(1, click.limit))));
    case 'injected':
      return w.injected;
  }
}

/** Raison en quelques mots, pour le journal. */
export function shortWhyOf(click: Click, t: Messages): string {
  const w = t.shortWhy;
  switch (click.reason) {
    case 'passed':
      return w.passed(click.transmitted, click.limit);
    case 'unfiltered':
      return w.unfiltered;
    case 'limit':
      return w.limit(click.limit);
    case 'bounce':
      return w.bounce(fmtMs(click.debounceMs));
    case 'sameTick':
      return w.sameTick;
    case 'burst':
      return w.burst;
    case 'injected':
      return w.injected;
  }
}
