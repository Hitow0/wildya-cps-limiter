import { useT } from '../../i18n';
import { KEEP_CHOICES, setDisplay, useDisplay, type KeepMs } from '../../state/display';
import { useActions } from '../../state/useActions';
import { Segmented } from '../ui/Segmented';
import { Switch } from '../ui/Switch';
import { BUTTON, Row } from './Row';

/**
 * Statistiques : affichage des clics bloqués, durée d'historique, remise à zéro. Pas de
 * « Réinitialiser à chaque lancement » : les compteurs ne vivent qu'en mémoire et repartent déjà
 * de zéro à chaque lancement.
 */
export function StatsTab() {
  const t = useT();
  const st = t.settings.stats;
  const actions = useActions();
  const display = useDisplay();
  return (
    <>
      <Row label={st.showBlocked} desc={st.showBlockedDesc}>
        <Switch
          on={display.showBlocked}
          label={st.showBlocked}
          onToggle={() => {
            setDisplay({ showBlocked: !display.showBlocked });
          }}
        />
      </Row>
      <Row label={st.keep} desc={st.keepDesc}>
        <Segmented<`${KeepMs}`>
          label={st.keep}
          value={String(display.keepMs) as `${KeepMs}`}
          onChange={(v) => {
            setDisplay({ keepMs: Number(v) as KeepMs });
          }}
          options={KEEP_CHOICES.map((ms) => ({
            value: String(ms) as `${KeepMs}`,
            label: st.minutes(ms / 60_000),
          }))}
        />
      </Row>
      <Row label={st.data} desc={st.dataDesc}>
        <button type="button" onClick={() => void actions.resetStats()} className={BUTTON}>
          {st.resetNow}
        </button>
      </Row>
    </>
  );
}
