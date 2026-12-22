import { useState } from 'react';
import { useHostStore } from '../state/HostContext';
import type { HostView } from '../state/hostStore';
import { t } from '../text';
import { Button } from './ui/Button';

interface Notice {
  tone: 'danger' | 'warn' | 'info';
  title: string;
  text: string;
  action?: { label: string; run: () => void };
  hide?: () => void;
}

const TONE = {
  danger: 'border-blk/45 bg-blktint',
  warn: 'border-warn/45 bg-warntint',
  info: 'border-blue/45 bg-btint',
} as const;

/** Un seul bandeau à la fois : le premier de cette liste qui s'applique. */
export function Banner({ view }: { view: HostView }) {
  const store = useHostStore();
  const [hiddenUpdate, setHiddenUpdate] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const { status, problem } = view;
  const b = t.banner;

  const notice = ((): Notice | null => {
    if (problem) {
      return {
        tone: 'danger',
        title: b.problem,
        text: problem,
        hide: () => {
          store.hideProblem();
        },
      };
    }
    if (status.engine === 'error') {
      const run = () => void store.setEnabled(true);
      return { ...b.error, tone: 'danger', action: { label: b.error.action, run } };
    }
    if (status.engine === 'needsPermission') {
      const run = () => {
        setAsking(true);
        void store.requestPermission().finally(() => {
          setAsking(false);
        });
      };
      const { title, text, action } = b.permission;
      return { tone: 'warn', title, text: text[view.platform], action: { label: action, run } };
    }
    if (status.gameOutOfReach) {
      const run = () => void store.relaunchElevated();
      return { ...b.unreachable, tone: 'warn', action: { label: b.unreachable.action, run } };
    }
    // Masquée pour cette version seulement : une version plus récente revient.
    const update = status.update;
    if (update && update.version !== hiddenUpdate) {
      return {
        tone: 'info',
        title: b.update.title(update.version),
        text: update.installable ? b.update.ready : b.update.manual,
        action: update.installable
          ? { label: b.update.restart, run: () => void store.installUpdate() }
          : { label: b.update.notes, run: () => void store.openReleaseNotes(true) },
        hide: () => {
          setHiddenUpdate(update.version);
        },
      };
    }
    return null;
  })();

  if (!notice) {
    return null;
  }
  return (
    <section
      role={notice.tone === 'info' ? 'status' : 'alert'}
      aria-label={notice.title}
      className={`flex flex-col gap-2.5 rounded-opt border px-3.5 py-3 ${TONE[notice.tone]}`}
    >
      <span className="flex flex-col gap-0.5">
        <strong className="text-[13.5px] font-semibold text-tx">{notice.title}</strong>
        <span className="text-[12.5px] leading-snug text-tx2">{notice.text}</span>
      </span>
      <span className="flex gap-2">
        {notice.action && (
          <Button primary disabled={asking} onClick={notice.action.run}>
            {notice.action.label}
          </Button>
        )}
        {notice.hide && <Button onClick={notice.hide}>{b.hide}</Button>}
      </span>
    </section>
  );
}
