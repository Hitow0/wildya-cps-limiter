import { useEffect, useState } from 'react';
import { useT } from '../../i18n';
import { useHostStore } from '../../state/HostContext';
import { useActions } from '../../state/useActions';
import type { About } from '../../types/contract';
import { Logo } from '../ui/Logo';
import { BUTTON } from './Row';

/**
 * À propos : version, build et signature vérifiée par Windows, éditeur, site, licence ; mises à
 * jour et notes de version.
 */
export function AboutTab() {
  const t = useT();
  const s = t.settings.about;
  const store = useHostStore();
  const actions = useActions();
  const [about, setAbout] = useState<About | null>(null);
  const [checking, setChecking] = useState(false);
  useEffect(() => {
    let live = true;
    store
      .getAbout()
      .then((a) => {
        if (live) {
          setAbout(a);
        }
      })
      .catch((error: unknown) => {
        console.error('à propos illisible', error);
      });
    return () => {
      live = false;
    };
  }, [store]);
  const signature = !about
    ? s.checking
    : about.signature === 'signed'
      ? s.signed(about.signer)
      : about.signature === 'unsigned'
        ? s.unsigned
        : s.invalid;
  const rows: [string, string, boolean?][] = [
    [s.version, about?.version ?? s.checking],
    [s.build, about?.build ?? s.checking],
    [s.publisher, s.publisherValue],
    [s.signature, signature, about?.signature === 'invalid'],
    [s.website, s.websiteValue],
    [s.license, s.licenseValue],
  ];
  return (
    <>
      <div className="flex items-center gap-4 pt-[18px] pb-4">
        <Logo size={56} />
        <span className="flex flex-col gap-[7px]">
          <b className="font-display text-[18px] leading-none font-bold text-tx">{t.app.name}</b>
          <span className="text-[13px] text-tx2">{s.tagline}</span>
        </span>
      </div>
      {rows.map(([k, v, bad]) => (
        <div key={k} className="flex h-[38px] items-center gap-4 border-t border-line">
          <span className="w-[150px] flex-none text-[13px] text-mut">{k}</span>
          <span
            className={`min-w-0 flex-auto truncate font-mono text-[13px] leading-[1.2] font-medium ${bad ? 'text-blkt' : 'text-tx1'}`}
          >
            {v}
          </span>
        </div>
      ))}
      <div className="flex gap-2.5 border-t border-line pt-4">
        <button
          type="button"
          disabled={checking}
          onClick={() => {
            setChecking(true);
            void actions.checkUpdate().finally(() => {
              setChecking(false);
            });
          }}
          className={`${BUTTON} disabled:cursor-wait disabled:opacity-60`}
        >
          {checking ? s.checkingUpdates : s.checkUpdates}
        </button>
        <button
          type="button"
          onClick={() => void actions.openReleaseNotes(false)}
          className={BUTTON}
        >
          {s.releaseNotes}
        </button>
        <button
          type="button"
          onClick={() => {
            store.openWebsite().catch((error: unknown) => {
              console.error('site officiel', error);
            });
          }}
          className={BUTTON}
        >
          {s.openWebsite}
        </button>
      </div>
    </>
  );
}
