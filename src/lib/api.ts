import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { mockCall, mockListen, mockOff } from './mock';

/** True inside the real app, false when the page is opened in a browser or plays
    the presentation film, which only ever sees made-up games. */
export const native = '__TAURI_INTERNALS__' in window && !/[?&](film|demo)\b/.test(location.search);

export function call<T = void>(command: string, args?: Record<string, unknown>): Promise<T> {
  return native ? invoke<T>(command, args) : mockCall<T>(command, args);
}

/** For calls whose failure the player cannot do anything about. */
export function quiet<T>(command: string, args?: Record<string, unknown>): Promise<T | undefined> {
  return call<T>(command, args).catch((error) => {
    console.warn(command, error);
    return undefined;
  });
}

export function on<T>(event: string, run: (value: T) => void): () => void {
  if (native) {
    const stop = listen<T>(event, (e) => run(e.payload));
    return () => void stop.then((off) => off());
  }
  const handler = run as (value: unknown) => void;
  mockListen(event, handler);
  return () => mockOff(event, handler);
}
