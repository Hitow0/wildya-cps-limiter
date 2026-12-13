import { useState } from 'react';
import { useT } from '../i18n';
import { useHostSelect } from '../state/HostContext';
import { useActions } from '../state/useActions';
import { useHostNow } from '../state/useHostNow';
import type { Click } from '../types/contract';
import { Banner } from './Banner';
import type { Screen } from './Sidebar';

const NO_CLICKS: readonly Click[] = [];

/** Fenêtre de comptage des clics injectés. */
const INJECTED_WINDOW_MS = 10_000;

/**
 * Un seul bandeau à la fois, le plus grave gagne : filtrage arrêté, jeu hors d'atteinte (UIPI),
 * écoute rétablie, clics injectés, mise à jour.
 */
export function SystemBanner({ onNavigate }: { onNavigate: (screen: Screen) => void }) {
  const t = useT().banners;
  const actions = useActions();
  const status = useHostSelect((v) => v.status, null);
  const clicks = useHostSelect((v) => v.clicks, NO_CLICKS);
  const now = useHostNow(1000);
  const [restoresSeen, setRestoresSeen] = useState(0);
  const [injectedHidden, setInjectedHidden] = useState(false);
  const [updateHidden, setUpdateHidden] = useState<string | null>(null);
  const [why, setWhy] = useState(false);
  if (!status) {
    return null;
  }
  if (status.engine === 'error') {
    const s = t.stopped;
    return (
      <Banner
        alert
        tone="danger"
        glyph="!"
        title={s.title}
        code={s.code}
        text={s.text}
        actions={[{ label: s.action, primary: true, run: () => void actions.retry() }]}
      />
    );
  }
  if (status.gameOutOfReach) {
    const s = t.uipi;
    return (
      <Banner
        alert
        tone="warn"
        glyph="!"
        title={s.title}
        code={s.code}
        text={s.text}
        actions={[
          { label: s.action, primary: true, run: () => void actions.relaunchElevated() },
          {
            label: s.why,
            run: () => {
              setWhy((w) => !w);
            },
          },
        ]}
      >
        {why && <span className="text-[13px] leading-normal text-tx1">{s.whyText}</span>}
      </Banner>
    );
  }
  // Le compteur repart de zéro quand le limiteur est réactivé.
  const seen = status.hookRestores < restoresSeen ? 0 : restoresSeen;
  if (status.hookRestores > seen) {
    const s = t.restored;
    return (
      <Banner
        tone="info"
        glyph="↻"
        title={s.title}
        code={s.code}
        text={s.text(status.hookRestores)}
        actions={[
          {
            label: s.hide,
            run: () => {
              setRestoresSeen(status.hookRestores);
            },
          },
        ]}
      />
    );
  }
  let injected = 0;
  for (let i = clicks.length - 1; i >= 0; i -= 1) {
    const c = clicks[i];
    if (!c || c.tMs < now - INJECTED_WINDOW_MS) {
      break;
    }
    if (c.tMs <= now && c.reason === 'injected') {
      injected += 1;
    }
  }
  if (injected > 0 && !injectedHidden) {
    const s = t.injected;
    return (
      <Banner
        tone="neutral"
        glyph="i"
        title={s.title}
        code={s.code}
        text={s.text(injected)}
        actions={[
          {
            label: s.see,
            run: () => {
              onNavigate('clicks');
            },
          },
          {
            label: s.hide,
            run: () => {
              setInjectedHidden(true);
            },
          },
        ]}
      />
    );
  }
  const update = status.update;
  // Masquée pour cette version seulement : une version plus récente revient.
  if (update && updateHidden !== update.version) {
    const s = t.update;
    const hide = {
      label: s.hide,
      run: () => {
        setUpdateHidden(update.version);
      },
    };
    const notes = { label: s.notes, run: () => void actions.openReleaseNotes(true) };
    return (
      <Banner
        tone="info"
        glyph="↑"
        title={update.installable ? s.readyTitle(update.version) : s.portableTitle(update.version)}
        code={s.code}
        text={update.installable ? s.ready : s.portable}
        actions={
          update.installable
            ? [
                { label: s.restart, primary: true, run: () => void actions.installUpdate() },
                notes,
                hide,
              ]
            : [{ ...notes, primary: true }, hide]
        }
      />
    );
  }
  return null;
}
