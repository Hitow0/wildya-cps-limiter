import { useEffect, useMemo, useState } from 'react';
import { SettingsModal } from './components/SettingsModal';
import { Sidebar, type Screen } from './components/Sidebar';
import { SystemBanner } from './components/SystemBanner';
import { TitleBar } from './components/TitleBar';
import { useT } from './i18n';
import { I18nProvider } from './i18n/I18nProvider';
import { Clicks } from './pages/Clicks';
import { Dashboard } from './pages/Dashboard';
import { Limiter } from './pages/Limiter';
import { host } from './services/host';
import { useDisplay } from './state/display';
import { HostContext, useHostStore, useHostView } from './state/HostContext';
import { HostStore, type HostApi } from './state/hostStore';
import { useTheme } from './state/theme';
import { ToastProvider } from './components/Toasts';

function Shell() {
  const t = useT();
  const view = useHostView();
  const [screen, setScreen] = useState<Screen>('dashboard');
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [theme, setTheme] = useTheme();
  const store = useHostStore();
  const { keepMs } = useDisplay();
  useEffect(() => {
    store.setKeepMs(keepMs);
  }, [store, keepMs]);
  const version = view?.version ?? '';
  return (
    <div className="relative flex h-screen min-h-[720px] min-w-[1100px] flex-col overflow-hidden bg-bg text-[14px] leading-[1.45] text-tx">
      <TitleBar version={version} />
      <div className="flex min-h-0 flex-auto">
        <Sidebar
          screen={screen}
          onNavigate={setScreen}
          onOpenSettings={() => {
            setSettingsOpen(true);
          }}
        />
        <main className="min-w-0 flex-auto overflow-auto px-[26px] pt-5 pb-4">
          {view && <SystemBanner onNavigate={setScreen} />}
          {!view ? (
            <p className="text-[13px] text-mut">{t.app.loading}</p>
          ) : screen === 'dashboard' ? (
            <Dashboard onNavigate={setScreen} />
          ) : screen === 'clicks' ? (
            <Clicks />
          ) : (
            <Limiter />
          )}
        </main>
      </div>
      {settingsOpen && (
        <SettingsModal
          theme={theme}
          onTheme={setTheme}
          onClose={() => {
            setSettingsOpen(false);
          }}
        />
      )}
    </div>
  );
}

/** Application : un magasin de l'hôte par fenêtre, chaînes, notifications internes. */
export function App({ api = host }: { api?: HostApi }) {
  const store = useMemo(() => new HostStore(api), [api]);
  useEffect(() => {
    store.start().catch((error: unknown) => {
      console.error("état de l'hôte illisible", error);
    });
  }, [store]);
  return (
    <HostContext.Provider value={store}>
      <I18nProvider>
        <ToastProvider>
          <Shell />
        </ToastProvider>
      </I18nProvider>
    </HostContext.Provider>
  );
}
