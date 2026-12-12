import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from './App';
import { FakeHost, status } from './test/fakeHost';

async function renderApp(fake = new FakeHost()) {
  render(<App api={fake} />);
  await screen.findByRole('heading', { level: 1, name: 'Tableau de bord' });
  return fake;
}

describe('App', () => {
  it('affiche la barre de titre, la navigation et la version', async () => {
    await renderApp();
    expect(screen.getByText('Wildya CPS Limiter')).toBeInTheDocument();
    expect(screen.getByText('1.0.0')).toBeInTheDocument();
    for (const name of ['Réduire', 'Agrandir', /Fermer la fenêtre/]) {
      expect(screen.getByRole('button', { name })).toBeInTheDocument();
    }
    expect(screen.getByRole('button', { name: 'Agrandir' })).toBeDisabled();
  });

  it('navigue entre les trois écrans', async () => {
    await renderApp();
    const nav = screen.getByRole('navigation', { name: 'Navigation principale' });
    fireEvent.click(within(nav).getByRole('button', { name: 'Clics' }));
    expect(screen.getByRole('heading', { level: 1, name: 'Clics' })).toBeInTheDocument();
    expect(within(nav).getByRole('button', { name: 'Clics' })).toHaveAttribute(
      'aria-current',
      'page',
    );
    fireEvent.click(within(nav).getByRole('button', { name: 'Limiteur' }));
    expect(screen.getByRole('heading', { level: 1, name: 'Limiteur' })).toBeInTheDocument();
  });

  it("montre l'état du limiteur dans la barre latérale", async () => {
    const fake = await renderApp();
    const nav = screen.getByRole('navigation', { name: 'Navigation principale' });
    expect(within(nav).getByText('En veille')).toBeInTheDocument();
    act(() => {
      fake.emit({ kind: 'status', data: status('active') });
      fake.emit({
        kind: 'snapshot',
        data: {
          tMs: 1000,
          cps: { detected: 21, passed: 18, blocked: 3 },
          clicks: [],
          totals: fake.totals,
        },
      });
    });
    expect(within(nav).getByText('Limitation')).toBeInTheDocument();
    expect(within(nav).getByText('21')).toBeInTheDocument();
    expect(within(nav).getByText('Smart · 18 CPS max')).toBeInTheDocument();
    act(() => {
      fake.emit({ kind: 'status', data: status('stopped') });
    });
    expect(within(nav).getByText('Désactivé')).toBeInTheDocument();
    expect(within(nav).getByText('Souris non filtrée')).toBeInTheDocument();
  });

  it('ouvre les paramètres en modale, change le thème, se ferme avec Échap', async () => {
    await renderApp();
    const opener = screen.getByRole('button', { name: 'Paramètres' });
    opener.focus();
    fireEvent.click(opener);
    const dialog = screen.getByRole('dialog', { name: 'Paramètres' });
    expect(within(dialog).getByRole('tab', { name: 'Général' })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    fireEvent.click(within(dialog).getByRole('radio', { name: 'Clair' }));
    expect(document.documentElement.dataset.theme).toBe('light');
    fireEvent.click(within(dialog).getByRole('radio', { name: 'Sombre' }));
    expect(document.documentElement.dataset.theme).toBe('dark');
    fireEvent.click(within(dialog).getByRole('tab', { name: 'À propos' }));
    expect(within(dialog).getByText('Wildya Network')).toBeInTheDocument();
    fireEvent.keyDown(dialog, { key: 'Escape' });
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(document.activeElement).toBe(opener);
  });
});
