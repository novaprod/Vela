// Stand-in for the Rust side, used by `npm run dev` in a normal browser and for
// the screenshots. Every game here is made up and every picture is drawn below.
import type { AppItem, Boot, Game, Launcher, Run, Session, Settings } from './types';
import { languages } from './i18n';
import { THEMES } from './catalog';
import { famous, page } from './famous';

const params = new URLSearchParams(location.search);
const now = Math.floor(Date.now() / 1000);
const day = 86400;
/** Every film but the long one shows famous games instead of made-up ones. */
export const real = params.has('real') || (params.has('film') && params.get('film') !== 'trailer');

type Scene = 'peaks' | 'city' | 'orbit' | 'waves' | 'forest' | 'track' | 'dunes' | 'cards';
// title, source, scene, dark, middle, bright, hours, days since last played, not installed
const titles: [string, string, Scene, string, string, string, number, number, boolean?][] = [
  // title, source, scene, dark, middle, bright, hours, days since last played
  ['Lantern Pass', 'steam', 'peaks', '#14213d', '#b5473c', '#ffb454', 46, 0],
  ['Neon Courier', 'epic', 'city', '#12082b', '#7a2cf0', '#ff4f9a', 18, 1],
  ['Tidebreak', 'gog', 'waves', '#04222e', '#0f7f8c', '#9ff0d8', 9, 2],
  ['Orbit Garden', 'steam', 'orbit', '#0b1030', '#3b4fd1', '#ffd66b', 31, 4],
  ['Rally Norte', 'ea', 'track', '#2a0f0a', '#d8412f', '#ffe9c7', 22, 6],
  ['Mosswood', 'steam', 'forest', '#0c1f14', '#3d7a3a', '#e6f29a', 64, 8],
  ['Dune Runner', 'ubisoft', 'dunes', '#3b1a12', '#d97b3a', '#ffe0a3', 5, 12],
  ['Paper Kings', 'xbox', 'cards', '#1d1b38', '#c23b5b', '#f7efe0', 12, 20],
  ['Glass Harbor', 'epic', 'city', '#06202b', '#1c8db0', '#ffd9a0', 3, 33],
  ['Low Orbit', 'steam', 'orbit', '#180a24', '#93308f', '#ffc2d8', 0, 0],
  ['North Wind', 'gog', 'peaks', '#0d1f33', '#4f8fb8', '#f2fbff', 0, 0],
  ['Kite & Anchor', 'steam', 'waves', '#101a3a', '#3a5fc0', '#ffcf8a', 1, 50],
  ['Comet Farm', 'steam', 'orbit', '#0b1030', '#3b4fd1', '#ffd66b', 0, 0, false],
  ['Silver Strait', 'epic', 'waves', '#04222e', '#0f7f8c', '#9ff0d8', 7, 26, false],
];

function rand(seed: number) {
  return () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
}

// `?many` fills the shelf with made-up games, so the tabs can be tried at a
// real size. `?many=60` asks for a number; bare `?many` means 200.
const crowd = params.get('many') === null ? 0 : Math.min(Number(params.get('many') ?? 200) || 200, 500);
if (crowd) {
  const r = rand(97);
  const pick = <T,>(list: T[]) => list[Math.floor(r() * list.length)];
  const scenes: Scene[] = ['peaks', 'city', 'orbit', 'waves', 'forest', 'track', 'dunes', 'cards'];
  const words = ['Amber', 'Quiet', 'Iron', 'Velvet', 'Solar', 'Hollow', 'Crimson', 'Lucky', 'Frozen', 'Golden', 'Wild', 'Silent', 'Neon', 'Paper', 'Deep', 'Last', 'Far', 'Little', 'Brave', 'Northern'];
  const things = ['Vale', 'Signal', 'Circuit', 'Harbor', 'Voyage', 'Garden', 'Runner', 'Kingdom', 'Drift', 'Foundry', 'Crest', 'Anthem', 'Trail', 'Cargo', 'Bloom', 'Vigil', 'Ferry', 'Sonata', 'Cavern', 'Rally'];
  const darks = ['#14213d', '#12082b', '#04222e', '#0b1030', '#2a0f0a', '#0c1f14', '#3b1a12', '#1d1b38', '#06202b', '#180a24', '#0d1f33', '#101a3a'];
  const mids = ['#b5473c', '#7a2cf0', '#0f7f8c', '#3b4fd1', '#d8412f', '#3d7a3a', '#d97b3a', '#c23b5b', '#1c8db0', '#93308f', '#4f8fb8', '#3a5fc0'];
  const brights = ['#ffb454', '#ff4f9a', '#9ff0d8', '#ffd66b', '#ffe9c7', '#e6f29a', '#ffe0a3', '#f7efe0', '#ffd9a0', '#ffc2d8', '#f2fbff', '#ffcf8a'];
  for (let i = 0; i < crowd; i++)
    titles.push([`${pick(words)} ${pick(things)}`, pick(['steam', 'epic', 'gog', 'xbox', 'ubisoft', 'ea']), pick(scenes), pick(darks), pick(mids), pick(brights), Math.floor(r() * 90), Math.floor(r() * 120) + (/\b(film|demo)\b/.test(location.search) ? 60 : 0), r() < 0.14 ? false : undefined]);
}

function picture(w: number, h: number, scene: Scene, dark: string, mid: string, bright: string, seed: number, title = '') {
  const r = rand(seed * 7919 + 13);
  const n = (a: number, b: number) => a + r() * (b - a);
  let art = '';
  // A mountain line: broken again and again, a little less each time.
  const ridge = (base: number, height: number, color: string, opacity = 1) => {
    let line = [n(0.2, 0.7), n(0.7, 1), n(0.3, 0.6), n(0.75, 1), n(0.1, 0.5)];
    for (let rough = 0.34; line.length < 200; rough *= 0.52)
      line = line.flatMap((v, i) => (i ? [(line[i - 1] + v) / 2 + n(-rough, rough) * 0.5, v] : [v]));
    return `<path d="M0 ${h} ${line.map((v, i) => `L${((w / (line.length - 1)) * i).toFixed(1)} ${(base - v * height).toFixed(1)}`).join(' ')} L${w} ${h}Z" fill="${color}" opacity="${opacity}"/>`;
  };
  const sun = (x: number, y: number, size: number) => `<circle cx="${w * x}" cy="${h * y}" r="${h * size * 4.2}" fill="url(#g)"/><circle cx="${w * x}" cy="${h * y}" r="${h * size}" fill="${bright}"/>`;
  const mist = (y: number, tall: number, strength: number) => `<rect y="${h * y}" width="${w}" height="${h * tall}" fill="url(#m)" opacity="${strength}"/>`;
  if (scene === 'peaks') {
    art = sun(0.68, 0.3, 0.1) + ridge(h * 0.72, h * 0.32, mid, 0.45) + mist(0.4, 0.34, 0.5) + ridge(h * 0.86, h * 0.34, mid) + mist(0.56, 0.34, 0.45) + ridge(h * 1.02, h * 0.34, dark, 0.75) + ridge(h * 1.1, h * 0.3, dark);
  } else if (scene === 'city') {
    for (let layer = 0; layer < 3; layer++)
      for (let x = 0; x < w; ) {
        const bw = n(w * 0.03, w * 0.09), bh = n(h * 0.2, h * (0.72 - layer * 0.16));
        art += `<rect x="${x}" y="${h - bh}" width="${bw}" height="${bh}" fill="${layer === 2 ? dark : mid}" opacity="${0.35 + layer * 0.3}"/>`;
        if (layer === 2) for (let k = 0; k < 5; k++) art += `<rect x="${x + n(0.1, 0.8) * bw}" y="${h - n(0.1, 0.9) * bh}" width="${w * 0.006}" height="${h * 0.014}" fill="${bright}"/>`;
        x += bw * 1.1;
      }
    art = sun(0.7, 0.34, 0.16) + art + mist(0.62, 0.4, 0.55);
  } else if (scene === 'waves') {
    for (let i = 0; i < 8; i++) {
      const y = h * (0.42 + i * 0.08), a = h * 0.045, l = w / 4;
      let d = `M${-l} ${h} L${-l} ${y}`;
      for (let x = -l + n(0, l); x < w + l; x += l) d += ` q${l / 4} ${-a} ${l / 2} 0 t${l / 2} 0`;
      art += `<path d="${d} L${w + l * 2} ${h}Z" fill="${i % 2 ? mid : dark}" opacity="${0.35 + i * 0.08}"/>`;
    }
    art = `<path d="M${w * 0.64} ${h * 0.16} Q${w * 0.8} ${h * 0.3} ${w * 0.8} ${h * 0.44} L${w * 0.64} ${h * 0.44}Z" fill="${bright}"/>` + sun(0.36, 0.3, 0.05) + art;
  } else if (scene === 'orbit') {
    for (let i = 0; i < 60; i++) art += `<circle cx="${n(0, w)}" cy="${n(0, h)}" r="${n(0.6, 2.4) * (h / 600)}" fill="#fff" opacity="${n(0.2, 0.9)}"/>`;
    const cx = w * 0.66, cy = h * 0.42, s = h * 0.22;
    art += `<circle cx="${cx}" cy="${cy}" r="${s * 3}" fill="url(#g)" opacity=".6"/><circle cx="${cx}" cy="${cy}" r="${s}" fill="${mid}"/><path d="M${cx - s} ${cy} a${s} ${s} 0 0 0 ${2 * s} 0 a${s * 1.4} ${s * 0.6} 0 0 1 ${-2 * s} 0" fill="${dark}" opacity=".5"/><ellipse cx="${cx}" cy="${cy}" rx="${s * 1.8}" ry="${s * 0.42}" fill="none" stroke="${bright}" stroke-width="${s * 0.09}" transform="rotate(-18 ${cx} ${cy})"/>`;
  } else if (scene === 'forest') {
    for (let layer = 0; layer < 3; layer++)
      for (let i = 0; i < 14; i++) {
        const x = n(-0.05, 1.05) * w, t = h * (0.25 + layer * 0.12), base = h * (0.78 + layer * 0.14);
        art += `<path d="M${x} ${base - t} L${x + t * 0.28} ${base} L${x - t * 0.28} ${base}Z" fill="${layer === 2 ? dark : mid}" opacity="${0.4 + layer * 0.3}"/>`;
      }
    art = sun(0.66, 0.34, 0.12) + ridge(h * 0.7, h * 0.3, mid, 0.3) + mist(0.4, 0.4, 0.5) + art + `<rect y="${h * 0.92}" width="${w}" height="${h * 0.1}" fill="${dark}"/>`;
  } else if (scene === 'track') {
    for (let i = 0; i < 9; i++) art += `<path d="M${w * (0.2 + i * 0.16)} ${-h * 0.1} L${w * (-0.5 + i * 0.16)} ${h * 1.1}" stroke="${i % 3 === 1 ? bright : mid}" stroke-width="${w * 0.045}" opacity="${0.4 + (i % 3) * 0.25}"/>`;
  } else if (scene === 'dunes') {
    art = sun(0.7, 0.28, 0.12) + ridge(h * 0.6, h * 0.16, mid, 0.4);
    for (let i = 0; i < 4; i++) {
      const y = h * (0.5 + i * 0.13);
      art += `<path d="M0 ${y} C${w * n(0.2, 0.4)} ${y - h * 0.22} ${w * n(0.5, 0.7)} ${y + h * 0.16} ${w} ${y - h * 0.06} L${w} ${h} L0 ${h}Z" fill="${i % 2 ? dark : mid}" opacity="${0.55 + i * 0.15}"/>`;
    }
  } else {
    for (let i = 0; i < 6; i++) {
      const cw = h * 0.26, x = w * 0.3 + i * w * 0.09, y = h * 0.28 + Math.abs(i - 2.5) * h * 0.02;
      art += `<rect x="${x}" y="${y}" width="${cw}" height="${cw * 1.42}" rx="${cw * 0.08}" fill="${i % 2 ? bright : mid}" stroke="${dark}" stroke-width="${cw * 0.03}" transform="rotate(${(i - 2.5) * 9} ${x + cw / 2} ${h})"/>`;
    }
  }
  const words = title.toUpperCase().split(' ');
  // Every made-up studio has its own lettering, or the shelf looks like one game.
  const [face, wide, weight] = ([['Georgia', 0.86, 700], ['Impact', 0.62, 400], ['Bahnschrift', 0.68, 700], ['Segoe UI Black', 0.82, 900], ['Constantia', 0.8, 700], ['Arial Black', 0.95, 900], ['Trebuchet MS', 0.76, 700]] as const)[seed % 7];
  const size = Math.min((w * 0.86) / (Math.max(...words.map((t) => t.length), 1) * wide), h * 0.17);
  const label = title
    ? `<rect y="${h * 0.55}" width="${w}" height="${h * 0.45}" fill="url(#f)"/>` + words.map((t, i) => `<text x="${w * 0.08}" y="${h * 0.93 - (words.length - 1 - i) * size * 0.98}" font-family="${face}, sans-serif" font-weight="${weight}" font-size="${size}" fill="${bright}">${t.replace('&', '&amp;')}</text>`).join('')
    : '';
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" preserveAspectRatio="xMidYMid slice"><defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${dark}"/><stop offset="1" stop-color="${mid}"/></linearGradient><linearGradient id="f" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${dark}" stop-opacity="0"/><stop offset=".75" stop-color="${dark}"/></linearGradient><radialGradient id="g"><stop stop-color="${bright}" stop-opacity=".55"/><stop offset=".3" stop-color="${bright}" stop-opacity=".2"/><stop offset="1" stop-color="${bright}" stop-opacity="0"/></radialGradient><linearGradient id="m" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${bright}" stop-opacity="0"/><stop offset=".6" stop-color="${bright}" stop-opacity=".32"/><stop offset="1" stop-color="${bright}" stop-opacity="0"/></linearGradient></defs><rect width="${w}" height="${h}" fill="url(#s)"/>${art}${label}</svg>`;
  return 'data:image/svg+xml,' + encodeURIComponent(svg);
}

// The film draws the pictures once and hands them to the interface inside it.
const drawn = (() => {
  try {
    return params.has('demo') ? ((parent as unknown as { __art?: string[][] }).__art ?? []) : [];
  } catch {
    return [];
  }
})();
/** Turns the drawings into plain pictures: moving them around costs nothing after. */
export async function drawArt(): Promise<void> {
  if (real) return;
  const flat = async (svg: string, w: number, h: number) => {
    const img = Object.assign(new Image(), { src: svg });
    await img.decode();
    const canvas = Object.assign(document.createElement('canvas'), { width: w, height: h });
    canvas.getContext('2d')!.drawImage(img, 0, 0, w, h);
    const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/webp', 0.94));
    return blob ? URL.createObjectURL(blob) : svg;
  };
  const art = await Promise.all(games.slice(0, 14).map(async (g) => ((g.cover = await flat(g.cover, 600, 900)), (g.hero = await flat(g.hero, 1920, 1080)), [g.cover, g.hero])));
  Object.assign(window, { __art: art });
}

const rgb = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(' ');

const games: Game[] = real ? famous.map((g, i) => ({
  id: `${g.source}:${i}`, title: g.title, source: g.source, cover: g.cover, hero: g.hero, logo: g.logo, wide: '', icon: '', color: g.color,
  favorite: [0, 2, 5, 11, 17].includes(i), hidden: false, minutes: g.hours * 60, last: g.hours ? now - g.ago * day - 7200 : 0, sessions: g.hours ? 3 + i : 0, installed: g.installed,
})) : titles.map(([title, source, scene, dark, mid, bright, hours, ago, missing], i) => ({
  id: `${source}:${i}`,
  title,
  source,
  cover: drawn[i]?.[0] ?? picture(600, 900, scene, dark, mid, bright, i + 1, title),
  hero: drawn[i]?.[1] ?? picture(1920, 1080, scene, dark, mid, bright, i + 1),
  logo: '',
  wide: '',
  icon: '',
  color: rgb(bright),
  // The first 14 are the hand-made ones; a few of the ?many crowd turn out
  // favorite or hidden, so every tab has something to count.
  favorite: i === 0 || i === 5 || (i > 13 && i % 23 === 6),
  hidden: i > 13 && i % 41 === 20,
  minutes: hours * 60 + (i * 17) % 60 * (hours ? 1 : 0),
  last: hours ? now - ago * day - 3600 * 2 : 0,
  sessions: hours ? 3 + i : 0,
  installed: missing !== false,
}));

const launchers: Launcher[] = [
  ['steam', 'Steam', true], ['epic', 'Epic Games', true], ['xbox', 'Xbox', true], ['gog', 'GOG', true], ['ubisoft', 'Ubisoft Connect', true], ['ea', 'EA app', true],
  ['battlenet', 'Battle.net', false], ['riot', 'Riot Games', false], ['rockstar', 'Rockstar Games', real], ['roblox', 'Roblox', false], ['minecraft', 'Minecraft', false],
].map(([id, name, installed]) => ({ id: id as string, name: name as string, installed: installed as boolean, url: '', games: games.filter((g) => g.source === id).length }));

const sessions: Session[] = [];
for (let d = 0; d < 13; d++) {
  const r = rand(d * 37 + 5);
  for (let k = 0; k < 1 + Math.floor(r() * 2.4); k++) {
    if (d === 3) continue;
    sessions.push({ id: games[Math.floor(r() * 7)].id, start: now - d * day - 3600 * (2 + k * 2), secs: Math.floor(900 + r() * 6800) });
  }
}

const apps: AppItem[] = ['Calculator', 'Discord', 'Files', 'Mail', 'Music', 'Notes', 'Photos', 'Recorder', 'Terminal', 'Weather'].map((name) => ({ id: name, name, icon: '' }));

const settings: Settings = {
  ready: params.get('first') === null,
  lang: (params.get('lang') as Settings['lang']) ?? 'auto',
  theme: THEMES.find((theme) => theme.id === params.get('theme'))?.id ?? 'maestrale',
  layout: params.get('layout') ?? 'carousel',
  text: 1,
  motion: (params.get('motion') as Settings['motion']) ?? 'full',
  sound: true,
  soundPack: (params.get('pack') as Settings['soundPack']) ?? 'auto',
  rumble: true,
  rumbleLevel: 0.5,
  glyphs: 'auto',
  disabledSources: [],
  onlineArt: true,
  openAtLogin: false,
  openOnPad: false,
  hideOnPadOff: false,
  pinnedApps: ['web:youtube', 'web:netflix', 'web:twitch', 'web:spotify'],
};

const listeners = new Map<string, ((value: unknown) => void)[]>();
export function mockListen(event: string, run: (value: unknown) => void) {
  listeners.set(event, [...(listeners.get(event) ?? []), run]);
}
export function mockOff(event: string, run: (value: unknown) => void) {
  listeners.set(event, (listeners.get(event) ?? []).filter((f) => f !== run));
}
export function mockEmit(event: string, value: unknown = null) {
  listeners.get(event)?.forEach((run) => run(value));
}
// Lets tests and screenshots press buttons: __vela('pad', ['a', false])
(window as unknown as Record<string, unknown>).__vela = mockEmit;

const empty = params.get('empty') !== null;
let run: Run | null = null;
let sound = { level: 60, muted: false };
let light = 80;
let windows = [{ hwnd: 1, title: 'Discord', icon: '', game: false }, { hwnd: 2, title: 'Music', icon: '', game: false }];
let padMouse = false;
let padTimer: ReturnType<typeof setInterval> | undefined;
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const library = (done: boolean) => ({ games: empty ? [] : games, launchers, done });

const viewed = new Set<string>();
function details(id: string, lang: 'it' | 'en') {
  const i = games.findIndex((g) => g.id === id);
  const key = `${lang}:${id}`;
  if (i < 0 || !titles[i] || (!settings.onlineArt && !viewed.has(key))) return null;
  viewed.add(key);
  if (real) return i ? null : page.details;
  const [, , scene, dark, mid, bright] = titles[i];
  const copy = languages[lang];
  const stories = { peaks: copy.demoPeaks, city: copy.demoCity, waves: copy.demoWaves, orbit: copy.demoOrbit,
    track: copy.demoTrack, forest: copy.demoForest, dunes: copy.demoDunes, cards: copy.demoCards };
  const [genre, short] = stories[scene].split('|');
  return {
    short, about: '', developers: [['Cairn Studio', 'Signal House', 'Jetty Works', 'Stone Finch'][i % 4]],
    publishers: [i % 2 ? 'Copper Bay' : 'Small Atlas'], genres: [genre], features: copy.demoFeatures.split(', '),
    release: `${2025 - i % 5}-09-12`, score: Math.max(88 - i, 61), minimum: copy.demoMinimum, needs: copy.demoNeeds.split('|').map((n) => n.split('=')), link: '',
    screenshots: Array.from({ length: 6 }, (_, j) => picture(1600, 900, scene, dark, j % 2 ? bright : mid, j % 2 ? mid : bright, 71 + i * 6 + j)),
  };
}

const commands: Record<string, (args: Record<string, any>) => unknown> = {
  save_settings: ({ settings: next }) => { settings.onlineArt = next.onlineArt; },
  boot: (): Boot => ({ settings, locale: navigator.language, version: '1.0.0', mode: 'shell', games: empty || !settings.ready ? [] : games, launchers, run, pad: { connected: true, kind: params.get('pad') === 'playstation' ? 'playstation' : 'xbox', battery: 80 } }),
  scan: async () => {
    for (const l of launchers) {
      await wait(160);
      mockEmit('scan-step', l);
    }
    mockEmit('library', library(true));
  },
  play: async ({ id }) => {
    mockEmit('run', (run = { id, phase: 'launching', started: now, secs: 0, external: false }));
    await wait(3500);
    if (run?.id === id) mockEmit('run', (run = { ...run!, phase: 'running', secs: 1860 }));
  },
  cancel_launch: () => mockEmit('run', (run = null)),
  close_game: async () => {
    await wait(700);
    mockEmit('run', (run = null));
    return true;
  },
  to_shell: () => mockEmit('mode', 'shell'),
  shown: () => undefined,
  sessions: () => sessions,
  game_size: async ({ id }) => (await wait(500), games.find((g) => g.id === id)?.installed === false ? 0 : 34_800_000_000),
  game_info: ({ id }) => {
    const game = games.find((g) => g.id === id);
    if (!game || real || game.installed === false) return { update: '', progress: null, installed: 0 };
    return {
      update: id === 'steam:0' ? 'waiting' : id === 'steam:3' ? 'updating' : id.startsWith('steam:') || id === 'epic:1' ? 'current' : '',
      progress: id === 'steam:3' ? 42 : null, installed: now - 96 * day,
    };
  },
  store_live: async ({ id }) => {
    await wait(200);
    const i = games.findIndex((g) => g.id === id);
    if (real) return i ? null : page.live;
    const art = (n: number) => { const [, , scene, dark, mid, bright] = titles[(i + n) % titles.length]; return picture(640, 280, scene, dark, mid, bright, 90 + n); };
    const it = settings.lang !== 'en';
    return i < 0 || !titles[i] ? null : {
      players: 3476, verdict: it ? 'Estremamente positive' : 'Overwhelmingly positive', positive: 97, votes: 289325,
      reviews: [
        { good: true, hours: 84, text: it ? 'Un viaggio che non dimentichi: la storia cresce piano e la musica fa il resto. Finito due volte e lo rifarei domani.' : 'A trip you will not forget: the story grows slowly and the music does the rest. Finished it twice.' },
        { good: true, hours: 31, text: it ? 'Perfetto col controller sul divano. Qualche calo nelle zone grandi, ma niente che rovini il gioco.' : 'Perfect with a controller on the sofa. A few drops in the big areas, nothing that spoils it.' },
        { good: false, hours: 6, text: it ? 'Bello da vedere, ma i salvataggi sono troppo lontani e certe parti si ripetono.' : 'Lovely to look at, but the save points are too far apart and some parts repeat.' }],
      news: [0, 1, 2].map((n) => ({ title: [it ? 'Aggiornamento 1.4: nuova zona e modalità foto' : 'Update 1.4: a new area and photo mode', it ? 'Fine settimana doppio' : 'Double weekend', it ? 'Dietro le quinte della colonna sonora' : 'Behind the soundtrack'][n], date: now - 86400 * (2 + n * 9), text: it ? 'Il testo della novità.' : 'The text of the news.', picture: art(n + 1) })),
      trophies: { done: 12, total: 40, list: ['Prima luce', 'Passo alto', 'Senza mappa', 'Lanterna piena', 'Notte bianca', 'Fine del sentiero'].map((name, n) => ({ name, text: '', done: n < 4, picture: art(n + 3) })) },
    };
  },
  store_info: async ({ id, lang }) => (await wait(320), details(id, lang)),
  list_apps: async () => (await wait(250), apps),
  open_windows: () => windows,
  close_open_window: ({ hwnd }) => void (windows = windows.filter((w) => w.hwnd !== hwnd)),
  status: () => ({ battery: null, charging: false, online: true }),
  perf: () => ({ cpu: 20 + Math.round(Math.random() * 20), ram: 52, ram_gb: 8.3, gpu: 61, gpu_temp: 63 }),
  sound: () => sound,
  set_sound: ({ level, muted }) => (sound = { level: level ?? sound.level, muted: muted ?? false }),
  outputs: () => [{ id: 'tv', name: params.get('lang') === 'it' ? 'TV del salotto' : 'Living room TV', active: true }, { id: 'hs', name: params.get('lang') === 'it' ? 'Cuffie' : 'Wireless headset', active: false }],
  brightness: ({ level }) => (light = level ?? light),
  game_bar: () => true,
  pad_mouse: ({ on }) => (padMouse = on ?? padMouse),
  pad_stream: ({ on }) => {
    clearInterval(padTimer);
    if (!on) return;
    // A stick that moves by itself, so the controller test answers in a browser.
    padTimer = setInterval(() => {
      const t = Date.now() / 1000;
      mockEmit('pad-state', {
        buttons: [4096, 1, 256, 32768, 64, 16][Math.floor(t * 1.5) % 6],
        left: [Math.cos(t * 1.2), Math.sin(t * 1.2)],
        right: [0.02 * Math.cos(t * 0.7), 0.03 * Math.sin(t * 0.9)],
        l2: (Math.sin(t * 0.8) + 1) / 2,
        r2: (Math.sin(t * 0.5 + 2) + 1) / 2,
      });
    }, 16);
  },
  media_open: () => false,
  add_game: async () => 'My Game',
  add_app_as_game: async ({ id, title, color }) => {
    games.push({ id: `custom:${id}`, title, source: 'custom', cover: '', hero: '', logo: '', wide: '', icon: '', color, favorite: false, hidden: false, minutes: 0, last: 0, used: now, sessions: 0, app: id });
    mockEmit('library', { ...library(true), games: [...games] });
    return title;
  },
  find_covers: async ({ title, ask }) => {
    const like = games.filter((g) => g.cover && title && !title.startsWith('zz'));
    for (const [at, g] of like.entries()) {
      await wait(60);
      mockEmit('cover-found', { ask, at, key: g.id, title: g.title, picture: g.cover });
    }
    return true;
  },
  set_cover: ({ id, key }) => {
    const game = games.find((g) => g.id === id)!;
    mockEmit('game', { ...game, cover: key ? games.find((g) => g.id === key)!.cover : game.cover, own: !!key });
  },
  cover_from_pc: () => false,
  remove_custom: ({ id }) => mockEmit('library', { ...library(true), games: games.splice(0, games.length, ...games.filter((g) => g.id !== id)) && [...games] }),
  // Says who takes over, so the note below shows; in the real app the rest happens there.
  uninstall: ({ id }) => {
    const source = games.find((g) => g.id === id)?.source ?? '';
    return source === 'epic' ? 'epic' : source === 'gog' ? 'gog' : 'steam';
  },
  // Same story: the store opens on the game and does the installing.
  install: ({ id }) => (games.find((g) => g.id === id)?.source === 'epic' ? 'epic' : 'steam'),
};

export async function mockCall<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  return (await commands[command]?.(args)) as T;
}
