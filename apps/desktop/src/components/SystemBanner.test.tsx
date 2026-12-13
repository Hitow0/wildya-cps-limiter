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
  it("propose la mise à jour prête et l'installe sur demande", async () => {
    const fake = await renderApp((f) => {
      f.status = status('active', { update: { version: '1.0.1', installable: true } });
    });
    const banner = screen.getByRole('status', { name: 'Mise à jour 1.0.1 prête' });
    expect(within(banner).getByText(/jamais pendant une partie/)).toBeInTheDocument();
    fireEvent.click(within(banner).getByRole('button', { name: 'Notes de version' }));
    fireEvent.click(within(banner).getByRole('button', { name: 'Redémarrer maintenant' }));
    await waitFor(() => {
      expect(fake.calls).toEqual(['openReleaseNotes true', 'installUpdate']);
    });
    fireEvent.click(within(banner).getByRole('button', { name: 'Masquer' }));
    expect(screen.queryByText('Mise à jour 1.0.1 prête')).not.toBeInTheDocument();
    act(() => {
      fake.emit({
        kind: 'status',
        data: status('active', { update: { version: '1.0.2', installable: true } }),
      });
    });
    expect(screen.getByRole('status', { name: 'Mise à jour 1.0.2 prête' })).toBeInTheDocument();
  });

  it('renvoie une copie portable vers la page de la version', async () => {
    await renderApp((f) => {
      f.status = status('active', { update: { version: '1.0.1', installable: false } });
    });
    const banner = screen.getByRole('status', { name: 'Version 1.0.1 disponible' });
    expect(
      within(banner).queryByRole('button', { name: 'Redémarrer maintenant' }),
    ).not.toBeInTheDocument();
    expect(within(banner).getByRole('button', { name: 'Notes de version' })).toBeInTheDocument();
  });

  it("passe après un bandeau plus grave : l'écoute rétablie d'abord", async () => {
    await renderApp((f) => {
      f.status = status('degraded', {
        hookRestores: 1,
        update: { version: '1.0.1', installable: true },
      });
    });
    expect(screen.getByRole('status', { name: 'Écoute souris rétablie' })).toBeInTheDocument();
    expect(screen.queryByText('Mise à jour 1.0.1 prête')).not.toBeInTheDocument();
  });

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
    // Le bandeau relit l'heure de l'hôte une fois par seconde : il paraît au battement suivant,
    // parfois après le délai d'une seconde de findByRole quand la machine est chargée.
    const banner = await screen.findByRole(
      'status',
      { name: 'Un autre outil injecte des clics' },
      { timeout: 3000 },
    );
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
