import { describe, expect, it } from 'vitest';
import { click } from '../test/fakeHost';
import { fluidity, perSecond, regularity } from './metrics';

describe('fluidity', () => {
  it('compte les ticks où au moins un clic est passé', () => {
    // Quatre ticks touchés : deux avec un transmis, un bloqué seul, un avec bloqué et transmis.
    const clicks = [
      click(9810),
      click(9860, 'limit'),
      click(9910, 'sameTick'),
      click(9920),
      click(9990),
    ];
    expect(fluidity(clicks, 10_000)).toBe(75);
  });

  it('ignore les clics injectés et les appuis hors des 10 s', () => {
    expect(fluidity([click(100), click(9990, 'injected')], 20_000)).toBeNull();
  });
});

describe('regularity', () => {
  it("donne l'écart type des intervalles rapprochés", () => {
    const at = [0, 50, 100, 150, 200, 250, 900, 950];
    expect(
      regularity(
        at.map((t) => click(t)),
        1000,
      ),
    ).toBe(0);
    const uneven = [0, 40, 100, 140, 200, 240].map((t) => click(t));
    expect(regularity(uneven, 1000)).toBe(10);
  });

  it('ne conclut pas sous cinq intervalles', () => {
    expect(
      regularity(
        [0, 50, 100].map((t) => click(t)),
        1000,
      ),
    ).toBeNull();
  });
});

describe('perSecond', () => {
  it('range transmis et bloqués par seconde, la plus récente en dernier', () => {
    const bins = perSecond(
      [click(28_100), click(28_200, 'limit'), click(29_500), click(29_600, 'injected')],
      29_700,
      3,
    );
    expect(bins).toEqual([
      { passed: 0, blocked: 0 },
      { passed: 1, blocked: 1 },
      { passed: 1, blocked: 0 },
    ]);
  });
});
