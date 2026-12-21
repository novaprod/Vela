// What the player can do with an app: keep it on Home, or among the games.
import { call, quiet } from './api';
import { rgbOf } from './format';
import { say, set, t, vela } from './state.svelte';
import type { App, Game } from './types';

/** The game made from an app, when there is one. */
export const gameOf = (id: string): Game | undefined => vela.games.find((g) => g.app === id);

export function togglePin(app: App): void {
  const pins = vela.settings.pinnedApps;
  const has = pins.includes(app.id);
  set('pinnedApps', has ? pins.filter((p) => p !== app.id) : [...pins, app.id]);
  say(t(has ? 'unpinnedToast' : 'pinnedToast', { name: app.name }));
}

export function toggleGame(app: App): void {
  const own = gameOf(app.id);
  if (own) {
    void quiet('remove_custom', { id: own.id });
    say(t('unmadeGameToast', { name: app.name }));
    return;
  }
  call('add_app_as_game', { id: app.id, title: app.name, color: app.color ? rgbOf(app.color) : '' }).then(() => say(t('madeGameToast', { name: app.name })), () => say(t('cantOpen')));
}

export function appOptions(app: App): void {
  const pinned = vela.settings.pinnedApps.includes(app.id);
  vela.picker = {
    title: app.name,
    value: '',
    options: [
      { id: 'pin', label: t(pinned ? 'unpin' : 'pin'), note: t('pinNote') },
      { id: 'game', label: t(gameOf(app.id) ? 'unmakeGame' : 'makeGame'), note: t('makeGameNote') },
    ],
    run: (id) => (id === 'pin' ? togglePin(app) : toggleGame(app)),
  };
}
