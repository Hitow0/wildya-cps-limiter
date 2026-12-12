import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from '../App';
import { click, FakeHost, NO_TOTALS, status } from '../test/fakeHost';

async function renderLimiter(setup?: (fake: FakeHost) => void) {
  const fake = new FakeHost();
  fake.status = status('active');
  setup?.(fake);
  render(<App api={fake} />);
  await screen.findByRole('heading', { level: 1, name: 'Tableau de bord' });
  const nav = screen.getByRole('navigation', { name: 'Navigation principale' });
  fireEvent.click(within(nav).getByRole('button', { name: 'Limiteur' }));
  await screen.findByRole('heading', { level: 1, name: 'Limiteur' });
  return fake;
}

describe('Limiteur', () => {
  it('avertit en No Debounce et désactive la limite', async () => {
    await renderLimiter((fake) => {
      fake.config = { ...fake.config, mode: 'noDebounce' };
    });
    expect(screen.getByText(/No Debounce ne filtre rien/)).toBeInTheDocument();
    const card = screen.getByRole('region', { name: 'Limite CPS' });
    expect(within(card).getByRole('slider', { name: 'Limite CPS, de 1 à 20' })).toBeDisabled();
    expect(within(card).getByRole('button', { name: 'Augmenter la limite' })).toBeDisabled();
    expect(within(card).getByRole('radio', { name: 'Fort' })).toBeDisabled();
    expect(
      within(card).getByText("Inactive en No Debounce : rien n'est filtré."),
    ).toBeInTheDocument();
  });

  it('confirme chaque réglage par une notification', async () => {
    const fake = await renderLimiter((f) => {
      f.config = { ...f.config, limit: 15 };
    });
    const card = screen.getByRole('region', { name: 'Limite CPS' });
    expect(within(card).getByText('CPS max · marge de 5 sous le serveur')).toBeInTheDocument();
    fireEvent.click(within(card).getByRole('button', { name: 'Valeur recommandée · 18' }));
    expect(await screen.findByText('Limite à 18 CPS')).toBeInTheDocument();
    fireEvent.click(within(card).getByRole('radio', { name: 'Fort' }));
    expect(await screen.findByText('Lissage : Fort')).toBeInTheDocument();
    fireEvent.change(within(card).getByRole('slider', { name: 'Debounce, de 0 à 10 ms' }), {
      target: { value: '4' },
    });
    expect(await screen.findByText('Debounce à 4 ms')).toBeInTheDocument();
    expect(
      within(card).getByText(/Ignore un appui à moins de 4 ms du précédent/),
    ).toBeInTheDocument();
    const scope = screen.getByRole('region', { name: 'Périmètre et boutons' });
    fireEvent.click(within(scope).getByRole('radio', { name: 'Global' }));
    expect(await screen.findByText('Périmètre : Global')).toBeInTheDocument();
    expect(within(scope).getByText(/sauf dans cette fenêtre/)).toBeInTheDocument();
    fireEvent.click(within(scope).getByRole('switch', { name: 'Clic droit' }));
    expect(await screen.findByText('Clic droit limité')).toBeInTheDocument();
    expect(fake.calls).toEqual([
      'setConfig {"limit":18}',
      'setConfig {"smoothing":"strong"}',
      'setConfig {"debounceMs":4}',
      'setConfig {"scope":"global"}',
      'setConfig {"rightButton":true}',
    ]);
    fireEvent.click(screen.getByRole('button', { name: 'Réglages par défaut' }));
    expect(await screen.findByText('Réglages par défaut rétablis')).toBeInTheDocument();
    expect(fake.config).toEqual({
      mode: 'smart',
      limit: 18,
      smoothing: 'standard',
      debounceMs: 0,
      scope: 'minecraft',
      leftButton: true,
      rightButton: false,
    });
    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Réglages par défaut' })).toBeDisabled();
    });
  });

  it('compte les rebonds ignorés et montre le jeu au premier plan', async () => {
    const fake = await renderLimiter((f) => {
      f.status = {
        ...status('active'),
        minecraft: 'detected',
        process: 'javaw.exe',
        minecraftVersion: '1.8.9',
      };
    });
    act(() => {
      fake.emit({
        kind: 'snapshot',
        data: {
          tMs: 1000,
          cps: { detected: 3, passed: 1, blocked: 2 },
          clicks: [click(900), click(903, 'bounce'), click(950, 'bounce')],
          totals: NO_TOTALS,
        },
      });
    });
    expect(await screen.findByText('2 rebonds ignorés sur 30 s')).toBeInTheDocument();
    expect(screen.getByText('javaw.exe · Minecraft 1.8.9')).toBeInTheDocument();
    expect(screen.getByText('Détecté au premier plan')).toBeInTheDocument();
  });

  it("fait décider la zone d'essai par l'hôte, bouton par bouton", async () => {
    const fake = await renderLimiter();
    let n = 0;
    fake.trialReason = () => {
      n += 1;
      return n === 2 ? 'limit' : 'passed';
    };
    const zone = screen.getByText('Clique ici pour tester ta limite');
    fireEvent.mouseDown(zone, { button: 0 });
    fireEvent.mouseUp(zone, { button: 0 });
    fireEvent.mouseDown(zone, { button: 0 });
    fireEvent.mouseDown(zone, { button: 2 });
    fireEvent.mouseDown(zone, { button: 1 });
    expect(fireEvent.contextMenu(zone)).toBe(false);
    expect(
      await screen.findByText('2 transmis · 1 bloqués sur 3 s · limite 18'),
    ).toBeInTheDocument();
    expect(fake.trials.map((p) => `${p.button} ${p.down ? 'down' : 'up'}`)).toEqual([
      'left down',
      'left up',
      'left down',
      'right down',
    ]);
    expect(fake.totals.detected).toBe(0);
  });
});
