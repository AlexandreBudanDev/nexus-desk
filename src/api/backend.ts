import { invoke } from '@tauri-apps/api/core';

// False when the frontend runs in a plain browser (npm run dev): modules then use
// their in-memory fallback so the UI stays usable for visual checks.
export const isTauri = (): boolean => '__TAURI_INTERNALS__' in window;

export const call = <T>(command: string, args?: Record<string, unknown>): Promise<T> =>
  invoke<T>(command, args);
