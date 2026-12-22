import { useEffect, useState } from 'react';
import { useHostStore } from './HostContext';

/**
 * Instant hôte courant, rafraîchi image par image, au plus toutes les `periodMs`. Figé tant que
 * `paused` est vrai. Le navigateur arrête les images d'une fenêtre réduite.
 */
export function useHostNow(periodMs: number, paused = false): number {
  const store = useHostStore();
  const [now, setNow] = useState(() => store.hostNow());
  useEffect(() => {
    if (paused) {
      return undefined;
    }
    let frame = 0;
    let last = 0;
    const loop = (ts: number) => {
      if (ts - last >= periodMs - 1) {
        // L'échéance avance d'une période, sans se caler sur l'image : à 165 Hz, se caler
        // donnait une image sur six, 27,5 rafraîchissements par seconde au lieu de 30.
        last = ts - last > 2 * periodMs ? ts : last + periodMs;
        setNow(store.hostNow());
      }
      frame = requestAnimationFrame(loop);
    };
    frame = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(frame);
    };
  }, [store, periodMs, paused]);
  return now;
}
