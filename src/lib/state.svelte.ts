import { flushSync, tick } from 'svelte';
import { call, native, on, quiet } from './api';
import { WEB_APPS } from './catalog';
import { languages, type Key } from './i18n';
import { ensureFocus, focus, focusFirst, onInput, release, setSmooth, used } from './nav';
import { setSound, sounds } from './sound';
import type { App, AppItem, Boot, Button, Game, Launcher, PadInfo, Run, Session, Settings, Status } from './types';

export type Screen = 'home' | 'library' | 'apps' | 'activity' | 'settings';
export const SCREENS: Screen[] = ['home', 'library', 'apps', 'settings', 'activity'];

export interface Question {
  title: string;
  text: string;
  yes: string;
  no?: string;
  danger?: boolean;
  run: () => void;
  otherwise?: () => void;
}

export interface Picker {
  title: string;
  value: string;
  options: { id: string; label: string; note?: string }[];
  run: (id: string) => void;
}

/** One object for the whole interface. Each screen reads what it needs. */
class Vela {
  booted = $state(false);
  settings = $state<Settings>({} as Settings);
  locale = $state('en');
  version = $state('');
  games = $state.raw<Game[]>([]);
  launchers = $state.raw<Launcher[]>([]);
  found = $state.raw<Launcher[]>([]);
  scanning = $state(true);
  pad = $state.raw<PadInfo>({ connected: false, kind: '', battery: null });
  run = $state.raw<Run | null>(null);
  status = $state.raw<Status>({ battery: null, charging: false, online: true });
  sessions = $state.raw<Session[]>([]);
  pcApps = $state.raw<AppItem[]>([]);

  /** "shell": the full interface. "overlay": only the menu, over a game. "away": nothing. */
  mode = $state<'shell' | 'overlay' | 'away'>('shell');
  screen = $state<Screen>('home');
  /** Game whose page is open. */
  page = $state<string | null>(null);
  menu = $state(false);
  power = $state(false);
  testing = $state(false);
  question = $state.raw<Question | null>(null);
  toast = $state<{ text: string; id: number } | null>(null);
  /** App about to open, shown with a card on how to drive it. */
  picker = $state.raw<Picker | null>(null);
  opening = $state.raw<{ name: string; tv: boolean; web: boolean } | null>(null);
  /** Game in the spotlight: gives background and colour. */
  spot = $state.raw<Game | null>(null);
  /** App in focus: its colour tints the room, like `spot` does for games. */
  app = $state.raw<App | null>(null);
  /** Last device used: the pad, the keys or the mouse. */
  hand = $state<'pad' | 'key' | 'mouse'>('pad');
  /** A web app such as YouTube is open behind the menu. */
  media = $state(false);
  guideTaught = $state(false);

  // Kept here so the library and the settings are as you left them.
  searching = $state(false);
  /** Library tab in view: what is on this PC, what is still to install, favorites. */
  tab = $state<'pc' | 'toInstall' | 'favorites'>('pc');
  /** Store picked in the Library's "Filter and sort": "all" or a store id. */
  store = $state('all');
  /** On this, the Library also lists the games hidden with "Hide", at the end. */
  showHidden = $state(false);
  sort = $state<'recent' | 'name' | 'time'>('recent');
  section = $state('look');
  /** Game whose cover is being changed. */
  covering = $state<string | null>(null);
  /** Which games Home shows. */
  group = $state<'recent' | 'favorites'>('recent');
  /** Choosing a theme, a layout or the sounds in front of the real Home. */
  looking = $state<'theme' | 'layout' | 'sound' | null>(null);
  /** The game being moved on Home, if any. */
  moving = $state<string | null>(null);

  lang = $derived<'en' | 'it'>(this.settings.lang === 'en' || this.settings.lang === 'it' ? this.settings.lang : this.locale.toLowerCase().startsWith('it') ? 'it' : 'en');
  // A manual choice always wins; otherwise the glyphs follow the last device used.
  glyphs = $derived(this.settings.glyphs !== 'auto' && this.settings.glyphs ? this.settings.glyphs : this.hand === 'pad' && this.pad.connected ? this.pad.kind || 'xbox' : 'keyboard');
  visible = $derived(this.games.filter((g) => !g.hidden));
  // Home is what you can play now: games not on this PC stay in the Library.
  recent = $derived(this.visible.filter((g) => g.installed !== false).sort((a, b) => Math.max(b.last, b.used ?? 0) - Math.max(a.last, a.used ?? 0) || a.title.localeCompare(b.title)));
  playing = $derived(this.run ? (this.games.find((g) => g.id === this.run!.id) ?? null) : null);
  current = $derived(this.page ? (this.games.find((g) => g.id === this.page) ?? null) : null);
}
export const vela = new Vela();

// The glyphs follow the last hand on the controls.
onInput((hand) => (vela.hand = hand));

export function t(key: Key, values: Record<string, string | number> = {}): string {
  return languages[vela.lang][key].replace(/\{(\w+)\}/g, (_, name) => String(values[name] ?? ''));
}

// ---- start ------------------------------------------------------------------

export async function start(): Promise<void> {
  stage.style.opacity = '0';
  listen();
  const boot = await call<Boot>('boot');
  Object.assign(vela, { settings: boot.settings, locale: boot.locale, version: boot.version, games: boot.games, launchers: boot.launchers, run: boot.run, pad: boot.pad });
  // The search starts with the program: if it is over, the launchers are known.
  vela.scanning = native && !boot.launchers.length;
  vela.spot = vela.recent[0] ?? null;
  vela.booted = true;
  applyLook();
  // A recreated shell window has no mode event to inherit the input source.
  if (boot.pad.connected) {
    document.documentElement.dataset.input = 'pad';
    vela.hand = 'pad';
  }
  if (boot.mode === 'overlay') onMode('overlay');
  else void arrived();
  void refreshSessions();
  void refreshStatus();
  setInterval(refreshStatus, 15000);
  void quiet<AppItem[]>('list_apps').then((list) => (vela.pcApps = list ?? []));
}

function listen(): void {
  on<PadInfo>('pad-info', (p) => (vela.pad = p));
  on<Launcher>('scan-step', (l) => (vela.found = [...vela.found.filter((x) => x.id !== l.id), l]));
  on<{ games: Game[]; launchers: Launcher[]; done: boolean }>('library', (l) => {
    vela.games = l.games;
    vela.launchers = l.launchers;
    vela.scanning = !l.done;
    if (!vela.spot || !l.games.some((g) => g.id === vela.spot!.id)) vela.spot = vela.recent[0] ?? null;
    void tick().then(ensureFocus);
  });
  on<Game>('game', (g) => (vela.games = vela.games.map((x) => (x.id === g.id ? g : x))));
  on<Run | null>('run', onRun);
  on<'shell' | 'overlay'>('mode', onMode);
  on<Button>('pad-up', release);
  on<'hide' | 'resume' | 'quit'>('leave', (command) => void leave(command));
  on<'pad' | 'key'>('hand', used);
  on<null>('guide', toggleMenu);
}

const refreshStatus = async () => {
  if (vela.mode !== 'away') vela.status = (await quiet<Status>('status')) ?? vela.status;
};
export const refreshSessions = async () => {
  vela.sessions = (await quiet<Session[]>('sessions')) ?? [];
};

export function search(): void {
  vela.scanning = true;
  vela.found = [];
  void quiet('scan');
}

// ---- moving between screens --------------------------------------------------------

const fancy = () => vela.settings.motion === 'full' && 'startViewTransition' in document && vela.mode === 'shell';

/** Changes the page with an animation, then puts focus where it belongs. */
export function change(update: () => void, kind: 'page' | 'left' | 'right' | 'up' | 'down' | 'none' = 'page', after: () => void = () => focusFirst()): void {
  const apply = () => {
    flushSync(update);
    after();
  };
  if (!fancy() || kind === 'none') return apply();
  document.documentElement.dataset.way = kind;
  const view = document.startViewTransition(apply);
  // Moving on before the animation ends is fine: the new screen is already there.
  view.ready.catch(() => {});
  view.finished.catch(() => {});
}

export function goTo(screen: Screen): void {
  if (screen === vela.screen && !vela.page) return;
  const way = SCREENS.indexOf(screen) > SCREENS.indexOf(vela.screen) ? 'right' : 'left';
  sounds.select();
  change(() => {
    vela.screen = screen;
    vela.page = null;
    // The new screen picks its own focus, and with it its own background.
    vela.app = null;
  }, way);
}

let cameFrom: string | null = null;
const coverOf = (id: string | null) => (id ? document.querySelector<HTMLElement>(`[data-game="${CSS.escape(id)}"] .cover`) : null);

export function openGame(game: Game): void {
  sounds.open();
  cameFrom = game.id;
  vela.spot = game;
  vela.app = null;
  // The page is a sheet: it comes up over the list and goes back down.
  change(() => (vela.page = game.id), 'up');
}
export function closeGamePage(): void {
  sounds.back();
  change(
    () => (vela.page = null),
    'down',
    () => {
      const tile = coverOf(cameFrom)?.closest<HTMLElement>('[data-nav]');
      if (tile) focus(tile, true);
      else focusFirst();
    },
  );
}

// ---- menu and windows ---------------------------------------------------------------

// Fade the whole page, including any panels, before unmounting it.
const stage = document.getElementById('app')!;
const frame = () => new Promise<void>((done) => requestAnimationFrame(() => done()));
let changeId = 0;
let fade: Animation | undefined;

async function fadeTo(opacity: number, duration: number): Promise<void> {
  const from = getComputedStyle(stage).opacity;
  fade?.cancel();
  stage.style.opacity = String(opacity);
  if (vela.settings.motion === 'off' || Number(from) === opacity) return;
  fade = stage.animate([{ opacity: from }, { opacity }], duration);
  await fade.finished.catch(() => {});
}

async function arrived(): Promise<void> {
  const id = ++changeId;
  stage.inert = false;
  await tick();
  if (vela.settings.motion !== 'off' && stage.style.opacity === '0') {
    // Let WebView2 present the clear frame before starting the clock.
    await frame();
    await frame();
    if (id !== changeId) return;
    if (vela.settings.motion === 'full' && fade?.playState !== 'running') {
      for (const el of stage.querySelectorAll('.shell > main, .shell > header')) {
        el.animate([{ transform: 'translateY(1.6rem)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 250, easing: 'cubic-bezier(.2,.8,.2,1)' });
      }
    }
  }
  if (id !== changeId) return;
  await fadeTo(1, 250);
  if (id !== changeId || vela.mode !== 'shell') return;
  document.documentElement.dataset.backdrop = 'solid';
  await frame();
  if (id !== changeId) return;
  void quiet('shown');
}

function onMode(mode: 'shell' | 'overlay'): void {
  document.documentElement.dataset.backdrop = 'clear';
  vela.opening = null;
  if (mode === 'overlay' && !vela.settings.ready) {
    void quiet('to_shell');
    return;
  }
  if (mode === 'overlay') {
    vela.mode = 'overlay';
    vela.menu = true;
    sounds.menuOpen();
  } else {
    vela.mode = 'shell';
    vela.media = false;
    vela.menu = vela.power = vela.testing = false;
    vela.question = vela.picker = vela.covering = null;
    void refreshSessions();
    // Something may have been installed while Vela was away.
    void quiet('scan');
  }
  void arrived();
  void refreshStatus();
  void tick().then(ensureFocus);
}

export function toggleMenu(): void {
  if (stage.inert || vela.mode === 'away') return onMode(leftFrom);
  if (!vela.settings.ready) {
    vela.guideTaught = true;
    return;
  }
  if (vela.run?.phase === 'launching') return;
  if (vela.menu) closeMenu();
  else {
    sounds.menuOpen();
    vela.power = false;
    vela.menu = true;
  }
}

/** Over a game, closing the menu means going back to it. */
export function closeMenu(): void {
  sounds.menuClose();
  if (vela.mode === 'overlay') return void leave('resume');
  vela.menu = vela.power = false;
  void tick().then(ensureFocus);
}

/** How long a panel takes to come and go: the one length for all of them. */
export const panel = () => (vela.settings.motion === 'off' ? 0 : vela.settings.motion === 'soft' ? 150 : 260);

const frames = (ms: number) => new Promise((done) => setTimeout(done, vela.settings.motion === 'off' ? 0 : ms));

/** Fades everything out, then hides the window, so no old picture flashes next time. */
let leftFrom: 'shell' | 'overlay' = 'shell';
export async function leave(command: 'resume' | 'hide' | 'desktop' | 'quit' | 'focus_window', hwnd?: number): Promise<void> {
  if (stage.inert || vela.mode === 'away') return;
  const id = ++changeId;
  leftFrom = vela.mode;
  stage.inert = true;
  await quiet('see_through');
  if (id !== changeId) return;
  document.documentElement.dataset.backdrop = 'clear';
  // Another app can already cover Vela and suspend animation frames.
  await Promise.race([fadeTo(0, 180), frames(400)]);
  if (id !== changeId) return;
  fade?.cancel();
  vela.menu = vela.power = vela.testing = false;
  vela.question = vela.picker = null;
  vela.covering = null;
  vela.mode = 'away';
  await quiet(command, hwnd === undefined ? undefined : { hwnd });
  if (!native && id === changeId) onMode('shell');
}

// ---- games -----------------------------------------------------------------------------

let launched = 0;
export async function play(game: Game): Promise<void> {
  const web = WEB_APPS.find((a) => a.id === game.app);
  if (web) return openApp(web);
  // An app standing among the games opens like from the Apps screen: launched
  // as a game, it would leave a launch screen behind when you come home.
  if (game.app) return openApp({ id: game.app, name: game.title });
  // A game you own but have not installed installs from here: its store does the work.
  if (game.installed === false) return install(game);
  if (vela.run?.id === game.id && vela.run.phase === 'running') return leave('resume');
  if (vela.run?.phase === 'launching' || Date.now() - launched < 1200) return;
  if (vela.run && vela.playing) {
    const other = vela.playing;
    return ask({
      title: t('otherOpen', { name: other.title }),
      text: t('otherOpenText', { name: game.title }),
      yes: t('closeAndPlay'),
      run: async () => {
        const start = () => {
          launched = 0;
          void play(game);
        };
        if (await quiet<boolean>('close_game', { force: false })) start();
        else askForce(other, start);
      },
    });
  }
  launched = Date.now();
  vela.spot = game;
  sounds.launch();
  try {
    await call('play', { id: game.id });
  } catch (error) {
    console.warn(error);
    sounds.error();
    ask({ title: t('cantStart', { name: game.title }), text: t('cantStartText'), yes: t('retry'), no: t('back'), run: () => void play(game) });
  }
}

/** Asks once, then opens the store on the game: the store does the installing. */
export function install(game: Game): void {
  ask({
    title: t('installAsk', { name: game.title }),
    text: t('installText'),
    yes: t('installGame'),
    run: () => {
      void quiet<string>('install', { id: game.id }).then((what) => {
        if (what === 'steam') say(t('installSteam'));
        else if (what === 'epic') say(t('installEpic'));
        else if (what === 'none') say(t('installCant'));
      });
    },
  });
}

/** Polite first: the game gets a chance to save and to ask. */
export function askClose(game: Game, before?: () => void): void {
  ask({
    title: t('closeAsk', { name: game.title }),
    text: t('closeText'),
    yes: t('closeGame'),
    danger: true,
    run: async () => {
      before?.();
      say(t('closing'));
      if (!(await quiet<boolean>('close_game', { force: false }))) askForce(game);
    },
  });
}
function askForce(game: Game, after?: () => void): void {
  ask({
    title: t('stuck', { name: game.title }),
    text: t('stuckText'),
    yes: t('forceClose'),
    no: t('goBack'),
    danger: true,
    run: async () => {
      say(t('closing'));
      if (!(await quiet<boolean>('close_game', { force: true }))) {
        ask({ title: t('cantClose', { name: game.title }), text: t('cantCloseText'), yes: t('goBack'), no: t('back'), run: () => void leave('resume') });
      } else {
        after?.();
      }
    },
    otherwise: () => void leave('resume'),
  });
}

function onRun(run: Run | null): void {
  const before = vela.run;
  vela.run = run;
  if (!run && before) {
    // A finished game ends on a warm note; a cancelled launch stays silent.
    if (before.phase === 'running') sounds.home();
    vela.menu = false;
    void refreshSessions();
    void tick().then(ensureFocus);
  }
}

export function updateGame(game: Game, patch: Partial<Pick<Game, 'favorite' | 'hidden' | 'pin' | 'order'>>): void {
  vela.games = vela.games.map((g) => (g.id === game.id ? { ...g, ...patch } : g));
  void quiet('set_meta', { id: game.id, ...patch });
}

// ---- apps ------------------------------------------------------------------------------

export async function openApp(app: { id: string; name: string; tv?: boolean }): Promise<void> {
  if (vela.opening) return;
  sounds.launch();
  vela.opening = { name: app.name, tv: !!app.tv, web: app.id.startsWith('web:') };
  const shown = frames(app.tv ? 900 : 1900);
  await shown;
  try {
    await call('open_app', { id: app.id });
    vela.media = app.id.startsWith('web:');
    await frames(700);
    await leave('hide');
  } catch {
    sounds.error();
    say(t('cantOpen'));
  }
  vela.opening = null;
}

export async function openPage(page: string, name: string): Promise<void> {
  vela.opening = { name, tv: false, web: false };
  sounds.launch();
  await frames(1900);
  if (page.startsWith('launcher:')) await quiet('get_launcher', { id: page.slice(9) });
  else await quiet('open_page', { page });
  await frames(500);
  await leave('hide');
  vela.opening = null;
}

// ---- settings, messages --------------------------------------------------------------------

export function set<K extends keyof Settings>(key: K, value: Settings[K]): void {
  setAll({ [key]: value } as Partial<Settings>);
}

/** Changes several settings at once: one picture of them all is saved, so the parts cannot overtake each other. */
export function setAll(patch: Partial<Settings>): void {
  Object.assign(vela.settings, patch);
  applyLook();
  save();
}

let saving = false;
let newest: Settings | null = null;
/** One save at a time, the newest picture last: two quick changes can never land out of order. */
function save(): void {
  newest = $state.snapshot(vela.settings) as Settings;
  if (saving) return;
  saving = true;
  void (async () => {
    while (newest) {
      const picture = newest;
      newest = null;
      await call('save_settings', { settings: picture }).catch((error) => {
        console.warn('save_settings', error);
        if (error !== 'startup') return;
        // Windows keeps Vela out of its startup apps: the switches go back off.
        Object.assign(vela.settings, { openAtLogin: false, openOnPad: false });
        say(t('startupBlocked'));
      });
    }
    saving = false;
  })();
}

export function applyLook(preview?: { theme?: string }): void {
  const s = vela.settings;
  const root = document.documentElement;
  root.dataset.theme = preview?.theme ?? s.theme;
  root.dataset.motion = s.motion;
  root.lang = vela.lang;
  root.style.setProperty('--text', String(s.text));
  setSmooth(s.motion !== 'off');
  setSound(s.sound, s.soundPack, root.dataset.theme);
}

export function say(text: string): void {
  const id = Date.now();
  vela.toast = { text, id };
  setTimeout(() => vela.toast?.id === id && (vela.toast = null), 3200);
}

export function ask(question: Question): void {
  vela.question = question;
}
