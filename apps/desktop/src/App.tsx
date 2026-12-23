import { useCallback, useEffect, useMemo, useState } from 'react';
import { Banner } from './components/Banner';
import { Graph } from './components/Graph';
import { Meter } from './components/Meter';
import { ModeControl } from './components/ModeControl';
import { Settings } from './components/Settings';
import { StatusLine } from './components/StatusLine';
import { TitleBar } from './components/TitleBar';
import { host } from './services/host';
import { HostContext, useHostView } from './state/HostContext';
import { HostStore, type HostApi } from './state/hostStore';
import { useTheme } from './state/theme';
import { t } from './text';

function Window() {
  const view = useHostView();
  const [settings, setSettings] = useState(false);
  const [theme, setTheme] = useTheme();
  const back = useCallback(() => {
    setSettings(false);
  }, []);
  // Sans la souris, il n'y a rien à compter : le bandeau dit quoi faire.
  const listening = view?.status.engine !== 'error' && view?.status.engine !== 'needsPermission';
  return (
    <div className="flex h-screen flex-col overflow-hidden border border-line bg-bg text-tx">
      <TitleBar
        onSettings={() => {
          setSettings((open) => !open);
        }}
      />
      <main className="flex min-h-0 flex-auto flex-col gap-5 overflow-auto px-5 pt-3 pb-5">
        {!view ? (
          <p className="text-[13px] text-mut">{t.loading}</p>
        ) : (
          <>
            {!settings && <StatusLine view={view} />}
            <Banner view={view} />
            {settings ? (
              <Settings view={view} theme={theme} onTheme={setTheme} onBack={back} />
            ) : (
              <>
                {listening && (
                  <>
                    <Meter view={view} />
                    <Graph view={view} />
                  </>
                )}
                <ModeControl view={view} />
              </>
            )}
          </>
        )}
      </main>
    </div>
  );
}

/** Application : une fenêtre, un magasin de l'état de l'hôte. */
export function App({ api = host }: { api?: HostApi }) {
  const store = useMemo(() => new HostStore(api), [api]);
  useEffect(() => {
    store.start().catch((error: unknown) => {
      console.error("état de l'hôte illisible", error);
    });
  }, [store]);
  return (
    <HostContext.Provider value={store}>
      <Window />
    </HostContext.Provider>
  );
}
