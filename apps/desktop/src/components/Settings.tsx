import { ArrowLeft } from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';
import { useHostStore } from '../state/HostContext';
import type { HostView } from '../state/hostStore';
import type { ThemeChoice } from '../state/theme';
import { t } from '../text';
import type { About, Scope } from '../types/contract';
import { Button } from './ui/Button';
import { Segmented } from './ui/Segmented';
import { Switch } from './ui/Switch';

const s = t.settings;

const SCOPES: readonly { value: Scope; label: string }[] = [
  { value: 'minecraft', label: s.minecraft },
  { value: 'global', label: s.global },
];
const THEMES: readonly { value: ThemeChoice; label: string }[] = [
  { value: 'dark', label: s.dark },
  { value: 'light', label: s.light },
  { value: 'system', label: s.system },
];

function Group({ children }: { children: ReactNode }) {
  return (
    <div className="flex flex-col divide-y divide-line rounded-card border border-line bg-card px-4">
      {children}
    </div>
  );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex min-h-11 items-center justify-between gap-3">
      <span className="text-[13px] text-tx1">{label}</span>
      {children}
    </div>
  );
}

function Toggle({ label, on, set }: { label: string; on: boolean; set: (on: boolean) => unknown }) {
  return (
    <Row label={label}>
      <Switch
        on={on}
        label={label}
        onToggle={() => {
          set(!on);
        }}
      />
    </Row>
  );
}

/** Version, signature et mise à jour. */
function AboutApp({ version }: { version: string }) {
  const store = useHostStore();
  const [about, setAbout] = useState<About | null>(null);
  const [checked, setChecked] = useState<string | null>(null);
  useEffect(() => {
    let open = true;
    store.api.getAbout().then(
      (value) => {
        if (open) {
          setAbout(value);
        }
      },
      () => undefined,
    );
    return () => {
      open = false;
    };
  }, [store]);
  const check = () => {
    setChecked(s.checking);
    store.api.checkUpdate().then(
      (found) => {
        setChecked(found ? s.found(found.version) : s.upToDate);
      },
      (error: unknown) => {
        setChecked(String(error));
      },
    );
  };
  const signature =
    about?.signature === 'signed'
      ? s.signature.signed(about.signer)
      : about?.signature && s.signature[about.signature];
  return (
    <footer className="flex flex-col gap-3 text-[12px] text-mut">
      <span className="flex flex-wrap gap-2">
        <Button disabled={checked === s.checking} onClick={check}>
          {s.checkNow}
        </Button>
        <Button onClick={() => void store.openReleaseNotes(false)}>{s.notes}</Button>
        <Button onClick={() => void store.openWebsite()}>{s.website}</Button>
      </span>
      {checked && (
        <span role="status" className="text-tx1">
          {checked}
        </span>
      )}
      <span className="flex flex-col gap-0.5">
        <span className="select-text">{about?.build ?? version}</span>
        {signature && (
          <span className={about?.signature === 'invalid' ? 'text-blkt' : ''}>{signature}</span>
        )}
      </span>
    </footer>
  );
}

/** Tout ce qui se règle une fois : remplace la page principale. */
export function Settings({
  view,
  theme,
  onTheme,
  onBack,
}: {
  view: HostView;
  theme: ThemeChoice;
  onTheme: (choice: ThemeChoice) => void;
  onBack: () => void;
}) {
  const store = useHostStore();
  const { config, preferences } = view;
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        onBack();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('keydown', onKey);
    };
  }, [onBack]);
  return (
    <>
      <div className="flex items-center gap-2">
        <button
          type="button"
          autoFocus
          aria-label={s.back}
          onClick={onBack}
          className="-ml-1.5 inline-flex size-8 cursor-pointer items-center justify-center rounded-[8px] border-0 bg-transparent text-tx1 hover:bg-raise"
        >
          <ArrowLeft size={17} aria-hidden />
        </button>
        <h2 className="m-0 text-[15px] font-semibold text-tx">{s.title}</h2>
      </div>
      <Group>
        <Row label={s.scope}>
          <Segmented
            label={s.scope}
            options={SCOPES}
            value={config.scope}
            onChange={(scope) => void store.setConfig({ scope })}
          />
        </Row>
        <Toggle
          label={s.left}
          on={config.leftButton}
          set={(leftButton) => store.setConfig({ leftButton })}
        />
        <Toggle
          label={s.right}
          on={config.rightButton}
          set={(rightButton) => store.setConfig({ rightButton })}
        />
      </Group>
      <Group>
        {(['autostart', 'startMinimized', 'closeToTray', 'checkUpdates'] as const).map((name) => (
          <Toggle
            key={name}
            label={s[name]}
            on={preferences[name]}
            set={(on) => store.setPreferences({ [name]: on })}
          />
        ))}
        <Row label={s.theme}>
          <Segmented label={s.theme} options={THEMES} value={theme} onChange={onTheme} />
        </Row>
      </Group>
      <AboutApp version={view.version} />
    </>
  );
}
