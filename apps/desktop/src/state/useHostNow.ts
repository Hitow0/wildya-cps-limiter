import { useEffect, useState } from 'react';
import { useHostStore } from './HostContext';

/**
 * Instant hôte courant, rafraîchi toutes les `periodMs` (par image sous 250 ms, par minuterie
 * au-delà). Figé tant que `paused` est vrai. L'image s'arrête d'elle-même fenêtre réduite.
 */
export function useHostNow(periodMs: number, paused = false): number {
  const store = useHostStore();
  const [now, setNow] = useState(() => store.hostNow());
  useEffect(() => {
    if (paused) {
      return undefined;
    }
    if (periodMs >= 250 || typeof requestAnimationFrame !== 'function') {
      const timer = setInterval(() => {
        setNow(store.hostNow());
      }, periodMs);
      return () => {
        clearInterval(timer);
      };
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
