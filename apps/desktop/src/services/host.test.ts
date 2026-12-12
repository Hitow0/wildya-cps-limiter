import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it } from 'vitest';
import type { Config, ConfigPatch } from '../types/contract';
import { host, isConfigError } from './host';

const config: Config = {
  mode: 'smart',
  limit: 18,
  smoothing: 'standard',
  debounceMs: 0,
  scope: 'minecraft',
  leftButton: true,
  rightButton: false,
};

afterEach(() => {
  clearMocks();
});

describe('host', () => {
  it('appelle les commandes du contrat avec leurs arguments', async () => {
    const calls: { cmd: string; args: unknown }[] = [];
    mockIPC((cmd, args) => {
      calls.push({ cmd, args });
      if (cmd === 'set_config') {
        const { patch } = args as { patch: ConfigPatch };
        return { ...config, ...patch };
      }
      if (cmd === 'set_enabled') {
        return {
          engine: 'stopped',
          minecraft: 'notDetected',
          elevated: false,
          injectedClicksSeen: false,
        };
      }
      return undefined;
    });

    await expect(host.setConfig({ limit: 17 })).resolves.toMatchObject({ limit: 17 });
    await expect(host.setEnabled(false)).resolves.toMatchObject({ engine: 'stopped' });
    expect(calls).toEqual([
      { cmd: 'set_config', args: { patch: { limit: 17 } } },
      { cmd: 'set_enabled', args: { enabled: false } },
    ]);
  });

  it('remonte un refus de validation typé', async () => {
    mockIPC((cmd) => {
      if (cmd === 'set_config') {
        // Tauri rejette avec l'objet sérialisé par Rust, pas avec une Error.
        // eslint-disable-next-line @typescript-eslint/only-throw-error
        throw { field: 'limit', message: 'La limite doit être comprise entre 1 et 20 CPS.' };
      }
      return undefined;
    });

    const error: unknown = await host.setConfig({ limit: 0 }).catch((e: unknown) => e);
    expect(isConfigError(error)).toBe(true);
    expect(isConfigError(new Error('autre'))).toBe(false);
  });

  it('ouvre un canal pour les instantanés', async () => {
    let channelId: unknown;
    mockIPC((cmd, args) => {
      if (cmd === 'subscribe_snapshots') {
        channelId = (args as { channel: unknown }).channel;
      }
      return undefined;
    });

    await host.subscribe(() => undefined);
    expect(channelId).toBeDefined();
  });
});
