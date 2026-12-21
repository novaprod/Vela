export interface Game {
  id: string;
  title: string;
  source: string;
  cover: string;
  hero: string;
  logo: string;
  wide: string;
  icon: string;
  /** "r g b", taken from the artwork. */
  color: string;
  favorite: boolean;
  hidden: boolean;
  /** Place on Home among the recent games, from 1; 0 follows the most recent. */
  pin?: number;
  /** Place among the favorites, from 1; 0 after the ordered ones. */
  order?: number;
  minutes: number;
  /** Unix seconds, 0 when never played. */
  last: number;
  /** For apps among the games: when they were put there or last opened. */
  used?: number;
  sessions: number;
  /** The app it was made from: a Start menu id, or "web:name". */
  app?: string;
  /** The cover is one the player chose. */
  own?: boolean;
  /** False when the game is owned but not on this PC; missing counts as installed. */
  installed?: boolean;
}

/** A cover found by title; `ask` says for which search, `at` how good it is. */
export interface FoundCover {
  ask: number;
  at: number;
  key: string;
  title: string;
  picture: string;
}

export interface Launcher {
  id: string;
  name: string;
  installed: boolean;
  games: number;
  url: string;
}

export interface AppItem {
  id: string;
  name: string;
  icon: string;
}

/** An app on the Apps screen: a Windows program or a web app with its brand colour. */
export interface App {
  id: string;
  name: string;
  icon?: string;
  /** "#rrggbb"; web apps have one, Windows programs do not. */
  color?: string;
  ink?: string;
  tv?: boolean;
}

export interface Session {
  id: string;
  start: number;
  secs: number;
}

export interface Run {
  id: string;
  phase: 'launching' | 'running';
  started: number;
  secs: number;
  external: boolean;
}

export interface PadInfo {
  connected: boolean;
  kind: 'xbox' | 'playstation' | '';
  battery: number | null;
}

/** Raw pad state, sent to the controller test about 60 times a second. */
export interface PadRaw {
  buttons: number;
  left: [number, number];
  right: [number, number];
  l2: number;
  r2: number;
}

/** "auto" follows the theme; the rest are sound pack ids. */
export type SoundPack = 'auto' | 'vela' | 'wood' | 'glass' | 'deep' | 'creamy' | 'keys' | 'pop' | 'dial' | 'marimba' | 'felt' | 'drop';

export interface Settings {
  ready: boolean;
  lang: 'auto' | 'en' | 'it';
  theme: string;
  layout: string;
  text: number;
  motion: 'full' | 'soft' | 'off';
  sound: boolean;
  soundPack: SoundPack;
  rumble: boolean;
  /** How strong, 0 to 1; 0.5 is the ordinary strength. */
  rumbleLevel: number;
  glyphs: 'auto' | 'xbox' | 'playstation' | 'nintendo';
  disabledSources: string[];
  onlineArt: boolean;
  openAtLogin: boolean;
  openOnPad: boolean;
  hideOnPadOff: boolean;
  pinnedApps: string[];
}

export interface Boot {
  settings: Settings;
  locale: string;
  version: string;
  mode: 'shell' | 'overlay';
  games: Game[];
  launchers: Launcher[];
  run: Run | null;
  pad: PadInfo;
}

export interface Sound { level: number; muted: boolean }
export interface Output { id: string; name: string; active: boolean }
export interface Status { battery: number | null; charging: boolean; online: boolean }
export interface Perf { cpu: number; ram: number; ram_gb: number; gpu: number | null; gpu_temp: number | null }
export interface OpenWindow { hwnd: number; title: string; icon: string; game: boolean }

export type Button =
  | 'up' | 'down' | 'left' | 'right' | 'a' | 'b' | 'x' | 'y'
  | 'l1' | 'r1' | 'l2' | 'r2' | 'menu' | 'view' | 'l3' | 'r3';

/** The living part of a game's page: see `library/live.rs`. */
export interface Live {
  players: number | null;
  verdict: string;
  positive: number | null;
  votes: number;
  reviews: { text: string; good: boolean; hours: number }[];
  news: { title: string; date: number; text: string; picture: string }[];
  trophies: { done: number; total: number; list: { name: string; text: string; done: boolean; picture: string }[] } | null;
}
