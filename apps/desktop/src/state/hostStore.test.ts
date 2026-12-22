import { afterEach, describe, expect, it, vi } from 'vitest';
import { click, FakeHost, snapshot, status } from '../test/fakeHost';
import { HostStore, isRemoved, shownCps } from './hostStore';

async function started() {
  const fake = new FakeHost();
  const store = new HostStore(fake);
  await store.start();
  const view = () => {
    const current = store.getView();
    if (!current) {
      throw new Error('vue absente');
    }
    return current;
  };
  return { fake, store, view };
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe('HostStore', () => {
  it("charge l'état initial puis suit les messages de l'hôte", async () => {
    const { fake, view } = await started();
    expect(view().status.engine).toBe('idle');
    fake.emit({ kind: 'status', data: status('active') });
    fake.emit({ kind: 'config', data: { ...fake.config, mode: 'debounce' } });
    fake.emit(snapshot(1000, [click(900), click(950, 'limit')], { detected: 2, blocked: 1 }));
    expect(view().status.engine).toBe('active');
    expect(view().config.mode).toBe('debounce');
    expect(view().cps).toEqual({ detected: 2, passed: 0, blocked: 1 });
    expect(view().clicks.map((c) => c.reason)).toEqual(['passed', 'limit']);
  });

  it("ne s'abonne qu'une fois, même démarré deux fois", async () => {
    const fake = new FakeHost();
    let subscriptions = 0;
    const subscribe = fake.subscribe;
    fake.subscribe = (onMessage) => {
      subscriptions += 1;
      return subscribe(onMessage);
    };
    const store = new HostStore(fake);
    await Promise.all([store.start(), store.start()]);
    expect(subscriptions).toBe(1);
  });

  it('oublie les clics sortis du graphe', async () => {
    const { fake, view } = await started();
    fake.emit(snapshot(1000, [click(1000)]));
    fake.emit(snapshot(7000, [click(7000)]));
    expect(view().clicks.map((c) => c.tMs)).toEqual([7000]);
  });

  it("estime l'instant de l'hôte entre deux instantanés", async () => {
    const { fake, store, view } = await started();
    fake.emit(snapshot(5000, []));
    expect(store.hostNow(view().receivedAt + 250)).toBe(5250);
  });

  it("garde le message d'un refus jusqu'à la commande suivante", async () => {
    const { fake, store, view } = await started();
    const setConfig = fake.setConfig;
    fake.setConfig = () =>
      // Tauri rejette avec l'objet sérialisé par Rust, pas avec une Error.
      // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors
      Promise.reject({ field: 'limit', message: 'Limite refusée.' });
    expect(await store.setConfig({ limit: 9 })).toBe(false);
    expect(view().problem).toBe('Limite refusée.');
    expect(view().config.limit).toBe(18);
    fake.setConfig = setConfig;
    expect(await store.setConfig({ limit: 12 })).toBe(true);
    expect(view().problem).toBeNull();
    expect(view().config.limit).toBe(12);
  });

  it("montre les CPS de la zone d'essai pendant une seconde", async () => {
    const { fake, store, view } = await started();
    fake.emit(snapshot(5000, [], { detected: 4, passed: 4 }));
    const at = view().receivedAt;
    fake.trialReason = (press) => (press.tMs > 100 ? 'bounce' : 'passed');
    for (const [down, ms] of [
      [true, 100],
      [false, 104],
      [true, 110],
    ] as const) {
      vi.spyOn(performance, 'now').mockReturnValue(at + ms);
      await store.trialPress('left', down, ms);
    }
    expect(fake.trials.map((p) => p.down)).toEqual([true, false, true]);
    expect(view().trial.map((c) => [c.tMs, isRemoved(c)])).toEqual([
      [5100, false],
      [5110, true],
    ]);
    expect(shownCps(view(), 5200)).toEqual({ detected: 2, passed: 1, blocked: 1 });
    expect(shownCps(view(), 6200)).toEqual({ detected: 4, passed: 4, blocked: 0 });
  });
});
