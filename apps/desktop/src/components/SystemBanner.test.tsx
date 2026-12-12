import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from '../App';
import { click, FakeHost, NO_TOTALS, status } from '../test/fakeHost';

async function renderApp(setup?: (fake: FakeHost) => void) {
  const fake = new FakeHost();
  fake.status = status('active');
  setup?.(fake);
  render(<App api={fake} />);
  await screen.findByRole('heading', { level: 1, name: 'Tableau de bord' });
  return fake;
}

describe('Bandeaux système', () => {
  it('montre le plus grave seulement : filtrage arrêté avant UIPI', async () => {
    const fake = await renderApp((f) => {
      f.status = status('error', { gameOutOfReach: true });
    });
    const banner = screen.getByRole('alert', { name: 'Filtrage arrêté' });
    expect(within(banner).getByText('HOOK_LOST')).toBeInTheDocument();
    expect(screen.queryByText('Minecraft tourne en administrateur')).not.toBeInTheDocument();
    fireEvent.click(within(banner).getByRole('button', { name: 'Relancer le filtrage' }));
    await waitFor(() => {
      expect(fake.calls).toEqual(['setEnabled false', 'setEnabled true']);
    });
  });

  it('explique le blocage UIPI et propose la relance en administrateur', async () => {
    const fake = await renderApp((f) => {
      f.status = status('active', { gameOutOfReach: true, minecraft: 'detected' });
    });
    const banner = screen.getByRole('alert', { name: 'Minecraft tourne en administrateur' });
    expect(within(banner).queryByText(/protection de Windows/)).not.toBeInTheDocument();
    fireEvent.click(within(banner).getByRole('button', { name: 'Pourquoi ?' }));
    expect(within(banner).getByText(/protection de Windows \(UIPI\)/)).toBeInTheDocument();
    fireEvent.click(within(banner).getByRole('button', { name: 'Relancer en administrateur' }));
    await waitFor(() => {
      expect(fake.calls).toEqual(['relaunchElevated']);
    });
  });

  it("signale l'écoute rétablie jusqu'à ce qu'on la masque, puis la suivante", async () => {
    const fake = await renderApp();
    expect(
      screen.queryByRole('status', { name: 'Écoute souris rétablie' }),
    ).not.toBeInTheDocument();
    act(() => {
      fake.emit({ kind: 'status', data: status('degraded', { hookRestores: 1 }) });
    });
    const banner = screen.getByRole('status', { name: 'Écoute souris rétablie' });
    expect(within(banner).getByText(/relancée tout seul/)).toBeInTheDocument();
    fireEvent.click(within(banner).getByRole('button', { name: 'Masquer' }));
    expect(
      screen.queryByRole('status', { name: 'Écoute souris rétablie' }),
    ).not.toBeInTheDocument();
    act(() => {
      fake.emit({ kind: 'status', data: status('degraded', { hookRestores: 2 }) });
    });
    expect(screen.getByText(/2 fois depuis l'activation/)).toBeInTheDocument();
  });

  it('compte les clics injectés sur 10 s et mène à la page Clics', async () => {
    const fake = await renderApp();
    act(() => {
      fake.emit({
        kind: 'snapshot',
        data: {
          tMs: 12_000,
          cps: { detected: 0, passed: 0, blocked: 0 },
          clicks: [click(1000, 'injected'), click(11_000, 'injected'), click(11_500, 'injected')],
          totals: NO_TOTALS,
        },
      });
    });
    const banner = await screen.findByRole('status', { name: 'Un autre outil injecte des clics' });
    expect(
      within(banner).getByText(/^2 clics injectés par un logiciel depuis 10 s/),
    ).toBeInTheDocument();
    fireEvent.click(within(banner).getByRole('button', { name: 'Voir dans Clics' }));
    expect(await screen.findByRole('heading', { level: 1, name: 'Clics' })).toBeInTheDocument();
    fireEvent.click(
      within(screen.getByRole('status', { name: 'Un autre outil injecte des clics' })).getByRole(
        'button',
        { name: 'Masquer' },
      ),
    );
    expect(
      screen.queryByRole('status', { name: 'Un autre outil injecte des clics' }),
    ).not.toBeInTheDocument();
  });
});
