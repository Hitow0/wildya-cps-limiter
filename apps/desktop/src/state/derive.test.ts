import { describe, expect, it } from 'vitest';
import { DEFAULT_CONFIG, status } from '../test/fakeHost';
import { isOverServer, isWatching, phaseOf } from './derive';

const calm = { detected: 10, passed: 10, blocked: 0 };
const busy = { detected: 22, passed: 18, blocked: 4 };

describe('phaseOf', () => {
  it("suit l'état du moteur", () => {
    expect(phaseOf(status('stopped'), DEFAULT_CONFIG, calm)).toBe('off');
    expect(phaseOf(status('starting'), DEFAULT_CONFIG, calm)).toBe('starting');
    expect(phaseOf(status('error'), DEFAULT_CONFIG, calm)).toBe('error');
    expect(phaseOf(status('idle'), DEFAULT_CONFIG, busy)).toBe('idle');
    expect(phaseOf(status('degraded'), DEFAULT_CONFIG, calm)).toBe('degraded');
  });

  it('distingue limitation, actif et sans filtre', () => {
    expect(phaseOf(status('active'), DEFAULT_CONFIG, calm)).toBe('active');
    expect(phaseOf(status('active'), DEFAULT_CONFIG, busy)).toBe('limiting');
    const nd = { ...DEFAULT_CONFIG, mode: 'noDebounce' as const };
    expect(phaseOf(status('active'), nd, busy)).toBe('noFilter');
  });

  it('signale le dépassement de 20 CPS en No Debounce seulement', () => {
    const over = { detected: 22, passed: 22, blocked: 0 };
    expect(isOverServer({ ...DEFAULT_CONFIG, mode: 'noDebounce' }, over)).toBe(true);
    expect(isOverServer(DEFAULT_CONFIG, over)).toBe(false);
    expect(isWatching(status('degraded'))).toBe(true);
    expect(isWatching(status('idle'))).toBe(false);
  });
});
