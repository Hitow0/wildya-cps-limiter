import { useEffect, useState } from 'react';

export type ThemeChoice = 'dark' | 'light' | 'system';

const KEY = 'wcl.theme';

function stored(): ThemeChoice {
  const value = localStorage.getItem(KEY);
  return value === 'light' || value === 'system' ? value : 'dark';
}

function systemIsLight(): boolean {
  return window.matchMedia('(prefers-color-scheme: light)').matches;
}

/** Applique le thème au document : `data-theme` sur `<html>`. */
export function applyTheme(choice: ThemeChoice): void {
  const light = choice === 'light' || (choice === 'system' && systemIsLight());
  document.documentElement.dataset.theme = light ? 'light' : 'dark';
}

/** Thème choisi, enregistré dans la WebView ; « Système » suit l'ordinateur en direct. */
export function useTheme(): [ThemeChoice, (choice: ThemeChoice) => void] {
  const [choice, setChoice] = useState<ThemeChoice>(stored);
  useEffect(() => {
    applyTheme(choice);
    localStorage.setItem(KEY, choice);
    if (choice !== 'system') {
      return undefined;
    }
    const media = window.matchMedia('(prefers-color-scheme: light)');
    const follow = () => {
      applyTheme('system');
    };
    media.addEventListener('change', follow);
    return () => {
      media.removeEventListener('change', follow);
    };
  }, [choice]);
  return [choice, setChoice];
}
