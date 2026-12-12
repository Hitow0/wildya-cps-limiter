import { getCurrentWindow } from '@tauri-apps/api/window';

/** Actions sur la fenêtre sans décoration (permissions `core:window:*` de capabilities/main.json). */
export const appWindow = {
  minimize: () => getCurrentWindow().minimize(),
  /** Détruit la fenêtre ; l'application reste dans la zone de notification. */
  close: () => getCurrentWindow().close(),
};
