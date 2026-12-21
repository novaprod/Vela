import type { Key } from './i18n';
import type { SoundPack } from './types';

/** The ids are older than the names and stay as they are: settings remember them. Colours live in styles/themes.css. */
export const THEMES: { id: string; name: Key; note: Key }[] = [
  { id: 'maestrale', name: 't_maestrale', note: 't_maestrale_d' },
  { id: 'arte', name: 't_arte', note: 't_arte_d' },
  { id: 'notte', name: 't_notte', note: 't_notte_d' },
  { id: 'nero', name: 't_nero', note: 't_nero_d' },
  { id: 'abisso', name: 't_abisso', note: 't_abisso_d' },
  { id: 'tramonto', name: 't_tramonto', note: 't_tramonto_d' },
];

export const LAYOUTS: { id: string; name: Key; note: Key }[] = [
  { id: 'carousel', name: 'l_carousel', note: 'l_carousel_d' },
  { id: 'grand', name: 'l_grand', note: 'l_grand_d' },
  { id: 'dock', name: 'l_dock', note: 'l_dock_d' },
  { id: 'front', name: 'l_front', note: 'l_front_d' },
  { id: 'grid', name: 'l_grid', note: 'l_grid_d' },
  { id: 'showcase', name: 'l_showcase', note: 'l_showcase_d' },
  { id: 'shelves', name: 'l_shelves', note: 'l_shelves_d' },
  { id: 'mosaic', name: 'l_mosaic', note: 'l_mosaic_d' },
  { id: 'index', name: 'l_index', note: 'l_index_d' },
];

/** Theme and layout that go well together, for whoever wants the guide to be quick. */
export const READY: { theme: string; layout: 'carousel' | 'showcase' | 'grid'; name: Key; note: Key }[] = [
  { theme: 'maestrale', layout: 'carousel', name: 'r_classic', note: 'r_classic_d' },
  { theme: 'arte', layout: 'showcase', name: 'l_showcase', note: 'r_showcase_d' },
  { theme: 'notte', layout: 'grid', name: 'l_grid', note: 'r_grid_d' },
];

/** Sound packs: the same menus in a different voice, all equally loud. */
export const SOUND_PACKS: { id: SoundPack; name: Key; note: Key }[] = [
  { id: 'auto', name: 'automatic', note: 'p_auto_d' },
  { id: 'vela', name: 'p_vela', note: 'p_vela_d' },
  { id: 'wood', name: 'p_wood', note: 'p_wood_d' },
  { id: 'glass', name: 'p_glass', note: 'p_glass_d' },
  { id: 'deep', name: 'p_deep', note: 'p_deep_d' },
  { id: 'creamy', name: 'p_creamy', note: 'p_creamy_d' },
  { id: 'keys', name: 'p_keys', note: 'p_keys_d' },
  { id: 'pop', name: 'p_pop', note: 'p_pop_d' },
  { id: 'dial', name: 'p_dial', note: 'p_dial_d' },
  { id: 'marimba', name: 'p_marimba', note: 'p_marimba_d' },
  { id: 'felt', name: 'p_felt', note: 'p_felt_d' },
  { id: 'drop', name: 'p_drop', note: 'p_drop_d' },
];

/** Web apps that Vela opens full screen. Keep the ids in step with WEB_APPS in main.rs. */
export const WEB_APPS: { id: string; name: string; color: string; ink: string; tv?: boolean }[] = [
  { id: 'web:youtube', name: 'YouTube', color: '#e4122b', ink: '#fff', tv: true },
  { id: 'web:netflix', name: 'Netflix', color: '#c5121f', ink: '#fff' },
  { id: 'web:twitch', name: 'Twitch', color: '#6d35d6', ink: '#fff' },
  { id: 'web:spotify', name: 'Spotify', color: '#1fbf5c', ink: '#04170b' },
  { id: 'web:primevideo', name: 'Prime Video', color: '#0f79af', ink: '#fff' },
  { id: 'web:disneyplus', name: 'Disney+', color: '#1a45c9', ink: '#fff' },
  { id: 'web:crunchyroll', name: 'Crunchyroll', color: '#f2701d', ink: '#1f0d00' },
  { id: 'web:geforcenow', name: 'GeForce NOW', color: '#76b31b', ink: '#0d1503' },
  { id: 'web:xboxcloud', name: 'Xbox Cloud', color: '#107c10', ink: '#fff' },
];
