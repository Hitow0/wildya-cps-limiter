import { describe, expect, it } from 'vitest';
import { click, FakeHost, NO_TOTALS, status } from '../test/fakeHost';
import { DEFAULT_KEEP_MS, HostStore } from './hostStore';

async function started() {
  const fake = new FakeHost();
  const store = new HostStore(fake);
  await store.start();
  return { fake, store };
}

describe('HostStore', () => {
  it("charge l'état initial puis suit les messages de l'hôte", async () => {
    const { fake, store } = await started();
    let renders = 0;
    store.subscribe(() => {
      renders += 1;
    });
    expect(store.getView()?.status.engine).toBe('idle');
    fake.emit({ kind: 'status', data: status('active') });
    expect(store.getView()?.status.engine).toBe('active');
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs: 1000,
        cps: { detected: 2, passed: 1, blocked: 1 },
        clicks: [click(900), click(950, 'limit')],
        totals: { ...NO_TOTALS, detected: 2 },
      },
    });
    const view = store.getView();
    expect(view?.cps).toEqual({ detected: 2, passed: 1, blocked: 1 });
    expect(view?.clicks.map((c) => c.reason)).toEqual(['passed', 'limit']);
    expect(view?.totals.detected).toBe(2);
    expect(renders).toBe(2);
    // Mode changé depuis la zone de notification.
    fake.emit({ kind: 'config', data: { ...fake.config, mode: 'noDebounce' } });
    expect(store.getView()?.config.mode).toBe('noDebounce');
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
    await store.start();
    expect(subscriptions).toBe(1);
  });

  it("ne garde que la durée d'historique choisie", async () => {
    const { fake, store } = await started();
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs: 1000,
        cps: { detected: 1, passed: 1, blocked: 0 },
        clicks: [click(1000)],
        totals: NO_TOTALS,
      },
    });
    const later = 1000 + DEFAULT_KEEP_MS + 1;
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs: later,
        cps: { detected: 1, passed: 1, blocked: 0 },
        clicks: [click(later)],
        totals: NO_TOTALS,
      },
    });
    expect(store.getView()?.clicks.map((c) => c.tMs)).toEqual([later]);
  });

  it("garde le même tableau d'appuis quand rien n'arrive ni ne sort", async () => {
    const { fake, store } = await started();
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs: 1000,
        cps: { detected: 1, passed: 1, blocked: 0 },
        clicks: [click(1000)],
        totals: NO_TOTALS,
      },
    });
    const before = store.getView()?.clicks;
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs: 1500,
        cps: { detected: 0, passed: 0, blocked: 0 },
        clicks: [],
        totals: NO_TOTALS,
      },
    });
    expect(store.getView()?.clicks).toBe(before);
  });

  it("estime l'instant de l'hôte entre deux instantanés", async () => {
    const { fake, store } = await started();
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs: 5000,
        cps: { detected: 0, passed: 0, blocked: 0 },
        clicks: [],
        totals: NO_TOTALS,
      },
    });
    const at = store.getView()?.receivedAt ?? 0;
    expect(store.hostNow(at + 250)).toBe(5250);
  });

  it("applique les réponses des commandes et vide l'historique à la remise à zéro", async () => {
    const { fake, store } = await started();
    fake.emit({
      kind: 'snapshot',
      data: {
        tMs: 10,
        cps: { detected: 1, passed: 1, blocked: 0 },
        clicks: [click(10)],
        totals: { ...NO_TOTALS, detected: 1 },
      },
    });
    await store.setConfig({ limit: 12 });
    expect(store.getView()?.config.limit).toBe(12);
    await store.setEnabled(false);
    expect(store.getView()?.status.engine).toBe('stopped');
    await store.resetStats();
    expect(store.getView()?.clicks).toEqual([]);
    expect(store.getView()?.totals.detected).toBe(0);
    expect(fake.calls).toEqual(['setConfig {"limit":12}', 'setEnabled false', 'resetStats']);
  });
});
