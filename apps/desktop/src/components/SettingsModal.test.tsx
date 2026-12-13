import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from '../App';
import { click, FakeHost, NO_TOTALS, status } from '../test/fakeHost';

async function openSettings(setup?: (fake: FakeHost) => void) {
  const fake = new FakeHost();
  fake.status = status('active');
  setup?.(fake);
  render(<App api={fake} />);
  await screen.findByRole('heading', { level: 1, name: 'Tableau de bord' });
  fireEvent.click(screen.getByRole('button', { name: 'Paramètres' }));
  const dialog = screen.getByRole('dialog', { name: 'Paramètres' });
  const tab = (name: string) => {
    fireEvent.click(within(dialog).getByRole('tab', { name }));
  };
  return { fake, dialog, tab };
}

describe('Paramètres', () => {
  it('enregistre les préférences générales chez l’hôte et le confirme', async () => {
    const { fake, dialog } = await openSettings();
    const autostart = within(dialog).getByRole('switch', {
      name: 'Lancer au démarrage de Windows',
    });
    expect(autostart).toHaveAttribute('aria-checked', 'false');
    fireEvent.click(autostart);
    expect(await screen.findByText('Lancer au démarrage de Windows : activé')).toBeInTheDocument();
    await waitFor(() => {
      expect(autostart).toHaveAttribute('aria-checked', 'true');
    });
    fireEvent.click(
      within(dialog).getByRole('switch', { name: 'Réduire dans la zone de notification' }),
    );
    expect(
      await within(dialog).findByText('Fermer la fenêtre quitte le limiteur.'),
    ).toBeInTheDocument();
    expect(fake.calls).toEqual([
      'setPreferences {"autostart":true}',
      'setPreferences {"closeToTray":false}',
    ]);
  });

  it('règle les défauts de lancement, que « Réglages par défaut » rétablit', async () => {
    const { fake, dialog, tab } = await openSettings();
    tab('Comportement');
    fireEvent.click(within(dialog).getByRole('button', { name: 'Diminuer la limite par défaut' }));
    expect(await screen.findByText('Limite CPS par défaut : 17')).toBeInTheDocument();
    expect(within(dialog).getByRole('status', { name: 'Limite CPS par défaut' })).toHaveTextContent(
      '17',
    );
    fireEvent.click(within(dialog).getByRole('radio', { name: 'Global' }));
    expect(await screen.findByText('Périmètre par défaut : Global')).toBeInTheDocument();
    fireEvent.click(
      within(dialog).getByRole('switch', { name: 'Activer le filtrage au lancement' }),
    );
    expect(fake.calls).toEqual([
      'setPreferences {"defaultLimit":17}',
      'setPreferences {"defaultScope":"global"}',
      'setPreferences {"filterOnLaunch":false}',
    ]);
    fireEvent.keyDown(dialog, { key: 'Escape' });
    const nav = screen.getByRole('navigation', { name: 'Navigation principale' });
    fireEvent.click(within(nav).getByRole('button', { name: 'Limiteur' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Réglages par défaut' }));
    expect(
      await screen.findByText('Smart · 17 CPS · lissage Standard · Global.'),
    ).toBeInTheDocument();
    expect(fake.config).toMatchObject({ limit: 17, scope: 'global', mode: 'smart' });
  });

  it('masque les clics bloqués partout et garde le choix dans la WebView', async () => {
    const { fake, dialog, tab } = await openSettings();
    tab('Statistiques');
    fireEvent.click(within(dialog).getByRole('switch', { name: 'Afficher les clics bloqués' }));
    fireEvent.click(within(dialog).getByRole('radio', { name: '5 min' }));
    expect(localStorage.getItem('wcl.showBlocked')).toBe('false');
    expect(localStorage.getItem('wcl.keepMs')).toBe('300000');
    fireEvent.keyDown(dialog, { key: 'Escape' });
    const nav = screen.getByRole('navigation', { name: 'Navigation principale' });
    fireEvent.click(within(nav).getByRole('button', { name: 'Clics' }));
    await screen.findByRole('heading', { level: 1, name: 'Clics' });
    act(() => {
      fake.emit({
        kind: 'snapshot',
        data: {
          tMs: 2000,
          cps: { detected: 2, passed: 1, blocked: 1 },
          clicks: [
            click(1000, 'passed', { transmitted: 15, gapMs: 67 }),
            click(1022, 'sameTick', { transmitted: 15, gapMs: 22, causeMs: 22 }),
          ],
          totals: NO_TOTALS,
        },
      });
    });
    const journal = screen.getByRole('region', { name: 'Journal' });
    expect(await within(journal).findByText('15/18 sur 1 s')).toBeInTheDocument();
    expect(within(journal).queryByText('même tick')).not.toBeInTheDocument();
    expect(within(journal).queryByRole('radiogroup')).not.toBeInTheDocument();
  });

  it('remet les compteurs à zéro depuis les statistiques', async () => {
    const { fake, dialog, tab } = await openSettings();
    tab('Statistiques');
    expect(within(dialog).getByText(/Aucune télémétrie/)).toBeInTheDocument();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Réinitialiser maintenant' }));
    await waitFor(() => {
      expect(fake.calls).toEqual(['resetStats']);
    });
  });

  it('montre la build, la signature vue par Windows et ouvre le site officiel', async () => {
    const { fake, dialog, tab } = await openSettings();
    tab('À propos');
    expect(await within(dialog).findByText('1.0.0+3f2a9c1 · Windows x64')).toBeInTheDocument();
    expect(
      within(dialog).getByText('Non signé · préversion ou build de développement'),
    ).toBeInTheDocument();
    expect(within(dialog).getByText('GPL-3.0 · logiciel libre')).toBeInTheDocument();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Site officiel' }));
    expect(fake.calls).toEqual(['openWebsite']);
  });

  it('vérifie les mises à jour et ouvre les notes de la version installée', async () => {
    const { fake, dialog, tab } = await openSettings();
    tab('À propos');
    fireEvent.click(within(dialog).getByRole('button', { name: 'Vérifier les mises à jour' }));
    expect(await screen.findByText('Limiteur à jour')).toBeInTheDocument();
    fake.updateFound = { version: '1.0.1', installable: true };
    fireEvent.click(
      await within(dialog).findByRole('button', { name: 'Vérifier les mises à jour' }),
    );
    expect(await screen.findByText('Version 1.0.1 trouvée')).toBeInTheDocument();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Notes de version' }));
    await waitFor(() => {
      expect(fake.calls).toEqual(['checkUpdate', 'checkUpdate', 'openReleaseNotes false']);
    });
  });

  it('coupe la recherche des mises à jour', async () => {
    const { fake, dialog } = await openSettings();
    fireEvent.click(within(dialog).getByRole('switch', { name: 'Rechercher les mises à jour' }));
    await waitFor(() => {
      expect(fake.calls).toEqual(['setPreferences {"checkUpdates":false}']);
    });
  });
});
