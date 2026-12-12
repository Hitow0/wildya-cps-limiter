import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { Profiler } from 'react';
import { describe, expect, it } from 'vitest';
import { App } from '../App';
import { ToastProvider } from '../components/Toasts';
import { I18nProvider } from '../i18n/I18nProvider';
import { HostContext } from '../state/HostContext';
import { HostStore } from '../state/hostStore';
import { click, FakeHost, NO_TOTALS, status } from '../test/fakeHost';
import { CpsCard } from './dashboard/CpsCard';

async function renderDashboard(fake = new FakeHost()) {
  render(<App api={fake} />);
  await screen.findByRole('heading', { level: 1, name: 'Tableau de bord' });
  return fake;
}

function snapshot(
  fake: FakeHost,
  tMs: number,
  cps: [number, number, number],
  clicks = [click(tMs)],
) {
  act(() => {
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs,
        cps: { detected: cps[0], passed: cps[1], blocked: cps[2] },
        clicks,
        totals: { ...NO_TOTALS, detected: 2705, passed: 2651, blocked: 54 },
      },
    });
  });
}

const card = (name: string) => screen.getByRole('region', { name });

describe('Tableau de bord', () => {
  it('suit les cinq états de la maquette', async () => {
    const fake = await renderDashboard();
    // En veille : rien n'est filtré hors du jeu.
    expect(
      screen.getByText("En attente de Minecraft · rien n'est filtré hors du jeu"),
    ).toBeInTheDocument();
    expect(within(card('CPS actuel · 1 s glissante')).getByText('En veille')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Changer de périmètre' })).toBeInTheDocument();

    // Actif sous la limite, Minecraft 1.8.9 détecté.
    act(() => {
      fake.emit({
        kind: 'status',
        data: status('active', {
          minecraft: 'detected',
          process: 'javaw.exe',
          minecraftVersion: '1.8.9',
        }),
      });
    });
    snapshot(fake, 1000, [11, 11, 0]);
    expect(
      screen.getByText('Minecraft 1.8.9 au premier plan · Smart CPS Limiter · 18 CPS max'),
    ).toBeInTheDocument();
    const cps = card('CPS actuel · 1 s glissante');
    expect(within(cps).getByText('Sous la limite')).toBeInTheDocument();
    expect(within(card('État')).getByText('Détecté · 1.8.9')).toBeInTheDocument();
    expect(within(card('État')).getByText('javaw.exe')).toBeInTheDocument();
    expect(within(card('Session')).getByText('2 705')).toBeInTheDocument();
    expect(within(card('Session')).getByText('2,0 %')).toBeInTheDocument();

    // Limitation en cours.
    snapshot(fake, 1100, [21, 18, 3]);
    expect(within(cps).getByText('Limitation en cours')).toBeInTheDocument();
    expect(
      within(cps).getByText(/21 clics détectés sur la dernière seconde, 18 transmis, 3 bloqués/),
    ).toBeInTheDocument();

    // No Debounce au-dessus de 20 CPS.
    act(() => {
      fireEvent.click(screen.getByRole('radio', { name: /No Debounce/ }));
    });
    await screen.findByText('No Debounce activé');
    snapshot(fake, 1200, [22, 22, 0]);
    expect(within(cps).getByText('Au-dessus de 20 CPS')).toBeInTheDocument();
    expect(within(card('Limite CPS')).getByText('inactive en No Debounce')).toBeInTheDocument();
    expect(screen.getByRole('slider', { name: 'Limite CPS, de 1 à 20' })).toBeDisabled();

    // Désactivé.
    fireEvent.click(screen.getByRole('switch', { name: 'Limiteur activé' }));
    await screen.findByText('Limiteur désactivé · la souris fonctionne normalement');
    expect(within(cps).getByText('—')).toBeInTheDocument();
    expect(fake.calls).toEqual(['setConfig {"mode":"noDebounce"}', 'setEnabled false']);
    fireEvent.click(within(cps).getByRole('button', { name: 'Activer' }));
    await screen.findByText('Limiteur activé');
    expect(fake.calls.at(-1)).toBe('setEnabled true');
  });

  it('règle la limite et remet la session à zéro', async () => {
    const fake = await renderDashboard();
    fireEvent.click(screen.getByRole('button', { name: 'Diminuer la limite' }));
    await screen.findByText('≤ 17 CPS');
    fireEvent.change(screen.getByRole('slider', { name: 'Limite CPS, de 1 à 20' }), {
      target: { value: '12' },
    });
    await screen.findByText('≤ 12 CPS');
    fireEvent.click(screen.getByRole('button', { name: 'Augmenter la limite' }));
    await screen.findByText('≤ 13 CPS');
    fireEvent.click(within(card('Session')).getByRole('button', { name: 'Réinitialiser' }));
    await screen.findByText('Statistiques réinitialisées');
    expect(fake.calls).toEqual([
      'setConfig {"limit":17}',
      'setConfig {"limit":12}',
      'setConfig {"limit":13}',
      'resetStats',
    ]);
  });

  it('explique un appui bloqué au survol de la timeline', async () => {
    const fake = await renderDashboard();
    act(() => {
      fake.emit({ kind: 'status', data: status('active') });
    });
    snapshot(
      fake,
      5000,
      [2, 1, 1],
      [
        click(4000, 'passed', { transmitted: 17 }),
        click(4500, 'sameTick', { transmitted: 18, causeMs: 7.5 }),
      ],
    );
    // L'affichage suit l'instant hôte à l'image suivante.
    const timeline = await screen.findByRole('img', {
      name: /Clics des 6 dernières secondes : 1 transmis, 1 bloqués, 0 ignorés/,
    });
    timeline.getBoundingClientRect = () => ({
      left: 0,
      width: 600,
      top: 0,
      height: 96,
      right: 600,
      bottom: 96,
      x: 0,
      y: 0,
      toJSON: () => ({}),
    });
    fireEvent.mouseEnter(timeline);
    // L'appui bloqué est à 4,5 s sur une fenêtre de 6 s qui finit vers 5 s.
    const at = (1 - (5000 - 4500) / 6000) * 600;
    fireEvent.mouseMove(timeline, { clientX: at });
    expect(
      await screen.findByText(
        'Lissage : 7,5 ms après le dernier clic transmis, il tomberait sans doute dans le même tick (50 ms). Bloqué, pas retardé.',
      ),
    ).toBeInTheDocument();
    fireEvent.mouseLeave(timeline);
    expect(screen.queryByText(/Lissage : 7,5 ms/)).not.toBeInTheDocument();
  });
});

describe('CpsCard', () => {
  it('ne rend pas quand seuls les appuis changent', async () => {
    const fake = new FakeHost();
    fake.status = status('active');
    const store = new HostStore(fake);
    await store.start();
    let renders = 0;
    render(
      <HostContext.Provider value={store}>
        <I18nProvider>
          <ToastProvider>
            <Profiler
              id="cps"
              onRender={() => {
                renders += 1;
              }}
            >
              <CpsCard onScope={() => undefined} />
            </Profiler>
          </ToastProvider>
        </I18nProvider>
      </HostContext.Provider>,
    );
    const first = renders;
    const emit = (tMs: number, detected: number) => {
      act(() => {
        fake.emit({
          kind: 'snapshot',
          data: {
            tMs,
            cps: { detected, passed: detected, blocked: 0 },
            clicks: [click(tMs)],
            totals: NO_TOTALS,
          },
        });
      });
    };
    emit(100, 1);
    emit(150, 1);
    emit(200, 1);
    expect(renders - first).toBe(1);
    emit(250, 2);
    expect(renders - first).toBe(2);
  });
});
