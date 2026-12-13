import { useT } from '../../i18n';
import { useHostSelect } from '../../state/HostContext';
import type { ThemeChoice } from '../../state/theme';
import { useActions } from '../../state/useActions';
import type { Preferences } from '../../types/contract';
import { Segmented } from '../ui/Segmented';
import { Switch } from '../ui/Switch';
import { Row } from './Row';

type Toggle = 'autostart' | 'closeToTray' | 'startMinimized' | 'checkUpdates';

/** Général : démarrage avec Windows, zone de notification, mises à jour, langue, thème. */
export function GeneralTab({
  theme,
  onTheme,
}: {
  theme: ThemeChoice;
  onTheme: (theme: ThemeChoice) => void;
}) {
  const t = useT();
  const s = t.settings;
  const g = s.general;
  const actions = useActions();
  const prefs = useHostSelect((v) => v.preferences, null);
  if (!prefs) {
    return null;
  }
  const toggle = (key: Toggle, label: string) => {
    const on = !prefs[key];
    void actions.setPreferences(
      { [key]: on } satisfies Partial<Pick<Preferences, Toggle>>,
      t.toast.applied.preferences(t.toast.applied.onOff(label, on)),
    );
  };
  const rows: { key: Toggle; label: string; desc: string }[] = [
    { key: 'autostart', label: g.autostart, desc: g.autostartDesc },
    { key: 'closeToTray', label: g.tray, desc: prefs.closeToTray ? g.trayDesc : g.trayOffDesc },
    { key: 'startMinimized', label: g.minimized, desc: g.minimizedDesc },
    { key: 'checkUpdates', label: g.updates, desc: g.updatesDesc },
  ];
  return (
    <>
      {rows.map((r) => (
        <Row key={r.key} label={r.label} desc={r.desc}>
          <Switch
            on={prefs[r.key]}
            label={r.label}
            onToggle={() => {
              toggle(r.key, r.label);
            }}
          />
        </Row>
      ))}
      <Row label={g.language} desc={g.languageDesc}>
        <select
          aria-label={g.language}
          defaultValue="fr"
          className="h-9 flex-none cursor-pointer rounded-ctl border border-line2 bg-hollow px-3 text-[13px] font-semibold text-tx"
        >
          <option value="fr">{g.french}</option>
        </select>
      </Row>
      <Row label={s.theme.label} desc={s.theme.desc}>
        <Segmented<ThemeChoice>
          label={s.theme.label}
          value={theme}
          onChange={onTheme}
          options={[
            { value: 'dark', label: s.theme.dark },
            { value: 'light', label: s.theme.light },
            { value: 'system', label: s.theme.system },
          ]}
        />
      </Row>
    </>
  );
}
