import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from './App';
import { click, FakeHost, snapshot, status } from './test/fakeHost';

async function open(prepare: (fake: FakeHost) => void = () => undefined) {
  const fake = new FakeHost();
  prepare(fake);
  render(<App api={fake} />);
  await screen.findByRole('switch', { name: 'Limiteur' });
  return fake;
}

const button = (name: string) => screen.getByRole('button', { name });

describe('page principale', () => {
  it("dit ce que fait le limiteur et le coupe d'un clic", async () => {
    const fake = await open();
    expect(screen.getByText('En attente de Minecraft')).toBeInTheDocument();
    act(() => {
      fake.emit({
        kind: 'status',
        data: status('active', { minecraft: 'detected', minecraftVersion: '1.8.9' }),
      });
    });
    expect(screen.getByText('Actif sur Minecraft 1.8.9')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('switch', { name: 'Limiteur' }));
    expect(await screen.findByText('Désactivé')).toBeInTheDocument();
    expect(fake.calls).toEqual(['setEnabled false']);
  });

  it('montre les CPS transmis, les clics retirés et le graphe', async () => {
    const fake = await open();
    act(() => {
      fake.emit(
        snapshot(1000, [click(700), click(800, 'keptSwinging'), click(900, 'limit')], {
          detected: 21,
          passed: 18,
          blocked: 3,
        }),
      );
    });
    expect(screen.getByTestId('cps')).toHaveTextContent('18');
    expect(screen.getByText('21 cliqués')).toBeInTheDocument();
    expect(screen.getByText('3 retirés')).toBeInTheDocument();
    const graph = await screen.findByRole('img', { name: /2 transmis, 1 retirés/ });
    expect(graph.querySelectorAll('[data-removed="true"]')).toHaveLength(1);
  });

  it('sépare Smart CPS et Debounce, chacun avec son seul réglage', async () => {
    const fake = await open();
    const limit = screen.getByRole('slider', { name: 'Limite' });
    expect(limit).toHaveAttribute('min', '10');
    expect(limit).toHaveAttribute('max', '20');
    expect(screen.queryByRole('slider', { name: /Écart/ })).toBeNull();
    fireEvent.change(limit, { target: { value: '19' } });
    expect(await screen.findByText('19 CPS')).toBeInTheDocument();
    expect(screen.getByText(/Trop près des 20 CPS/)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('radio', { name: 'Debounce' }));
    const gap = await screen.findByRole('slider', { name: /Écart/ });
    expect(gap).toHaveAttribute('min', '0');
    expect(gap).toHaveAttribute('max', '20');
    expect(screen.queryByRole('slider', { name: 'Limite' })).toBeNull();
    fireEvent.change(gap, { target: { value: '20' } });
    expect(await screen.findByText('20 ms')).toBeInTheDocument();
    expect(fake.calls).toEqual([
      'setConfig {"limit":19}',
      'setConfig {"mode":"debounce"}',
      'setConfig {"debounceMs":20}',
    ]);
  });

  it('prévient au-delà de 20 CPS en Debounce', async () => {
    const fake = await open((f) => {
      f.config.mode = 'debounce';
    });
    act(() => {
      fake.emit(snapshot(1000, [], { detected: 24, passed: 24 }));
    });
    expect(screen.getByText(/le serveur peut te sanctionner/)).toBeInTheDocument();
  });

  it('essaie les réglages en cliquant dans le graphe', async () => {
    const fake = await open((f) => {
      f.trialReason = () => 'bounce';
    });
    const graph = screen.getByRole('img');
    expect(within(graph).getByText('Clique ici pour essayer')).toBeInTheDocument();
    fireEvent.mouseDown(graph, { button: 0 });
    fireEvent.mouseUp(graph, { button: 0 });
    fireEvent.mouseDown(graph, { button: 1 });
    await screen.findByRole('img', { name: /0 transmis, 1 retirés/ });
    expect(fake.trials.map((p) => [p.button, p.down])).toEqual([
      ['left', true],
      ['left', false],
    ]);
  });

  it("dit au survol pourquoi un clic n'est pas passé", async () => {
    const fake = await open();
    act(() => {
      fake.emit(snapshot(10_000, [click(8000, 'limit')]));
    });
    const graph = await screen.findByRole('img', { name: /1 retirés/ });
    graph.getBoundingClientRect = () => new DOMRect(0, 0, 400, 64);
    // Quatre secondes sur 400 px : le clic d'il y a deux secondes est au milieu.
    fireEvent.mouseMove(graph, { clientX: 200 });
    expect(screen.getByText('Retiré : limite atteinte.')).toBeInTheDocument();
    fireEvent.mouseLeave(graph);
    expect(screen.queryByText('Retiré : limite atteinte.')).toBeNull();
  });
});

describe('bandeau', () => {
  it("demande l'autorisation sous Linux et macOS", async () => {
    const fake = await open((f) => {
      f.platform = 'linux';
      f.status = status('needsPermission');
    });
    expect(screen.queryByRole('img')).toBeNull();
    expect(screen.getByRole('alert')).toHaveTextContent('Ton mot de passe est demandé');
    fireEvent.click(button('Autoriser'));
    await waitFor(() => {
      expect(fake.calls).toEqual(['requestPermission']);
    });
  });

  it("propose de réessayer après une erreur et de relancer pour un jeu hors d'atteinte", async () => {
    const fake = await open((f) => {
      f.status = status('error');
    });
    fireEvent.click(button('Réessayer'));
    await screen.findByText('En attente de Minecraft');
    act(() => {
      fake.emit({ kind: 'status', data: status('active', { gameOutOfReach: true }) });
    });
    fireEvent.click(button('Relancer en administrateur'));
    expect(fake.calls).toEqual(['setEnabled true', 'relaunchElevated']);
  });

  it('installe une mise à jour prête, renvoie vers sa page sinon, et se masque', async () => {
    const fake = await open((f) => {
      f.status = status('idle', { update: { version: '1.2.0', installable: true } });
    });
    fireEvent.click(button('Redémarrer'));
    act(() => {
      fake.emit({
        kind: 'status',
        data: status('idle', { update: { version: '1.3.0', installable: false } }),
      });
    });
    fireEvent.click(button('Voir la version'));
    expect(fake.calls).toEqual(['installUpdate', 'openReleaseNotes true']);
    fireEvent.click(button('Masquer'));
    expect(screen.queryByText('Version 1.3.0 disponible')).toBeNull();
  });

  it('explique une commande refusée', async () => {
    const fake = await open();
    fake.setEnabled = () => Promise.reject(new Error('refus'));
    fireEvent.click(screen.getByRole('switch', { name: 'Limiteur' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('refus');
    fireEvent.click(button('Masquer'));
    expect(screen.queryByRole('alert')).toBeNull();
  });
});

describe('paramètres', () => {
  it('règle le filtrage, les boutons, les préférences et le thème', async () => {
    const fake = await open();
    fireEvent.click(button('Paramètres'));
    fireEvent.click(screen.getByRole('radio', { name: 'Partout' }));
    fireEvent.click(screen.getByRole('switch', { name: 'Clic droit' }));
    fireEvent.click(screen.getByRole('switch', { name: "Lancer au démarrage de l'ordinateur" }));
    fireEvent.click(screen.getByRole('radio', { name: 'Clair' }));
    await waitFor(() => {
      expect(screen.getByRole('switch', { name: 'Clic droit' })).toBeChecked();
    });
    expect(document.documentElement.dataset.theme).toBe('light');
    expect(fake.calls).toEqual([
      'setConfig {"scope":"global"}',
      'setConfig {"rightButton":true}',
      'setPreferences {"autostart":true}',
    ]);
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.getByRole('switch', { name: 'Limiteur' })).toBeInTheDocument();
  });

  it('montre la version, la signature et le résultat de la vérification', async () => {
    const fake = await open((f) => {
      f.about = { ...f.about, signature: 'signed', signer: 'Wildya Network' };
    });
    fireEvent.click(button('Paramètres'));
    expect(await screen.findByText('1.0.0+3f2a9c1 · Windows x64')).toBeInTheDocument();
    expect(screen.getByText('Signé par Wildya Network')).toBeInTheDocument();
    fireEvent.click(button('Vérifier les mises à jour'));
    expect(await screen.findByText('À jour')).toBeInTheDocument();
    fake.updateFound = { version: '1.2.0', installable: true };
    fireEvent.click(button('Vérifier les mises à jour'));
    expect(await screen.findByText('Version 1.2.0 trouvée')).toBeInTheDocument();
  });

  it("n'affiche pas de signature hors de Windows", async () => {
    await open((f) => {
      f.about = { ...f.about, signature: null };
    });
    fireEvent.click(button('Paramètres'));
    await screen.findByText(/Windows x64/);
    expect(screen.queryByText(/igné/)).toBeNull();
  });
});
