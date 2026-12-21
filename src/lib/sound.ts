// Interface sounds, made on the spot so there are no files to ship.
import { quiet } from './api';
import type { SoundPack } from './types';

type Sound =
  | 'move'
  | 'edge'
  | 'select'
  | 'back'
  | 'open'
  | 'close'
  | 'error'
  | 'launch'
  | 'tab'
  | 'menuOpen'
  | 'menuClose'
  | 'home'
  | 'key'
  | 'toggleOn'
  | 'toggleOff';

// The same short tune for every pack: the menus keep their meaning, only the
// voice changes. [pitch, seconds, loudness, delay?, end pitch as a ratio?]
type Tune = [number, number, number, number?, number?];
const TUNES: Record<Sound, Tune[]> = {
  // Moving plays far more often than choosing, so it stays quieter.
  move: [[560, 0.06, 0.45, 0, 0.94]],
  // A low, soft bump when a list cannot move any further.
  edge: [[170, 0.1, 0.62, 0, 0.8]],
  select: [[523, 0.075, 0.85], [784, 0.14, 0.78, 0.05]],
  back: [[523, 0.075, 0.7], [392, 0.13, 0.66, 0.05]],
  open: [[330, 0.15, 0.82, 0, 1.35], [495, 0.18, 0.58, 0.06]],
  close: [[440, 0.15, 0.72, 0, 0.72]],
  error: [[185, 0.13, 0.86], [147, 0.2, 0.82, 0.12, 0.97]],
  launch: [[262, 0.34, 0.68, 0], [330, 0.36, 0.74, 0.085], [392, 0.42, 0.8, 0.17], [523, 0.58, 0.92, 0.255]],
  // A short, quiet tick for switching between the Recent and Favorites tabs.
  tab: [[640, 0.04, 0.38, 0, 0.92]],
  menuOpen: [[247, 0.18, 0.8, 0, 1.3], [370, 0.2, 0.5, 0.06]],
  menuClose: [[392, 0.14, 0.7, 0, 0.7], [247, 0.17, 0.5, 0.055, 0.9]],
  // A game has ended: a warm, quiet welcome back.
  home: [[392, 0.18, 0.62, 0], [523, 0.3, 0.68, 0.11]],
  // On-screen keys: barely there, so typing stays quick.
  key: [[620, 0.03, 0.36, 0, 0.9]],
  toggleOn: [[440, 0.055, 0.58, 0, 1.22], [660, 0.085, 0.54, 0.04]],
  toggleOff: [[440, 0.055, 0.55, 0, 0.8], [294, 0.085, 0.5, 0.04]],
};

// `level` keeps every pack equally loud: a square wave carries more energy than
// a sine, low pitches are heard less, filtered noise loses most of its power.
interface Voice {
  /** Where the pack lives, as a pitch multiplier. */
  tune: number;
  /** Hit length multiplier. */
  len: number;
  wave: OscillatorType;
  /** How much filtered noise joins in, 0 to 1. */
  grain: number;
  /** The noise is hushed above this frequency. */
  cut: number;
  /** Resonance of that filter. */
  q: number;
  level: number;
}

const VOICES: Record<'vela' | 'wood' | 'glass' | 'deep', Voice> = {
  // The default voice: warm and soft, with a touch of air on each hit.
  vela: { tune: 1, len: 1, wave: 'sine', grain: 0, cut: 0, q: 1, level: 0.06 },
  // Short dry knocks: almost only filtered noise, low resonance.
  wood: { tune: 0.72, len: 0.8, wave: 'sine', grain: 1, cut: 900, q: 1.2, level: 0.1 },
  // Soft high taps with a little air.
  glass: { tune: 1.7, len: 0.7, wave: 'sine', grain: 0.35, cut: 6000, q: 0.7, level: 0.05 },
  // Two-note blips, quieter because a square wave is the loudest of the lot.
  // Low round thuds, more felt than heard.
  deep: { tune: 0.35, len: 1.4, wave: 'sine', grain: 0.3, cut: 350, q: 0.8, level: 0.13 },
};

// ---- played things ---------------------------------------------------------
// These packs are worked out sample by sample, as the thing would ring if it
// were really struck: a bar, a key, a drop. Each one is kept once made.

interface Thing {
  /** Where it lives, as a pitch multiplier. */
  tune: number;
  level: number;
  /** How much of the small room around it is heard. */
  room: number;
  /** Seconds it rings, for a note of ordinary length. */
  rings: number;
  /** How much one hit differs from the next: real keys and bubbles are never twins. */
  vary?: number;
  play: (f: number, rate: number, n: number, ring: number) => Float32Array;
}

/** A body that rings at several pitches at once: [ratio, loudness, share of the ring]. */
function bars(modes: [number, number, number][], mallet: number, malletSecs: number) {
  return (f: number, rate: number, n: number, ring: number) => {
    const out = new Float32Array(n);
    for (const [ratio, gain, share] of modes) {
      const w = (2 * Math.PI * f * ratio) / rate;
      if (w > 2.8) continue;
      const fall = Math.exp(-5 / (ring * share * rate));
      let loud = gain;
      for (let i = 0; i < n; i++, loud *= fall) out[i] += Math.sin(w * i) * loud;
    }
    let soft = 0;
    for (let i = 0; i < Math.min(n, malletSecs * rate * 5); i++) {
      soft += (Math.random() * 2 - 1 - soft) * 0.25;
      out[i] += soft * mallet * Math.exp(-i / (malletSecs * rate));
    }
    return out;
  };
}

/** A drop: a bubble whose pitch runs up as it closes. */
function drop(f: number, rate: number, n: number, ring: number) {
  const out = new Float32Array(n);
  let turn = 0;
  for (let i = 0; i < n; i++) {
    const s = i / rate;
    turn += (2 * Math.PI * f * (0.62 + 0.75 * (1 - Math.exp(-s / 0.022)))) / rate;
    out[i] = Math.sin(turn) * Math.exp((-5 * s) / ring) + 0.1 * Math.sin(turn * 2.3) * Math.exp((-16 * s) / ring);
  }
  return out;
}

/** Noise heard through a narrow opening around `f`. */
function through(noise: (i: number) => number, f: number, q: number, rate: number, n: number) {
  const out = new Float32Array(n);
  const w = (2 * Math.PI * Math.min(f, rate * 0.4)) / rate;
  const a = Math.sin(w) / (2 * q);
  const c = Math.cos(w);
  let x1 = 0, x2 = 0, y1 = 0, y2 = 0;
  for (let i = 0; i < n; i++) {
    const x = noise(i);
    const y = (a * x - a * x2 + 2 * c * y1 - (1 - a) * y2) / (1 + a);
    [x2, x1, y2, y1] = [x1, x, y1, y];
    out[i] = y;
  }
  return out;
}

/** A key: the tap going down and, just after, the plate under it. */
function key(f: number, rate: number, n: number) {
  const lean = Math.sqrt(f / 500);
  const tap = (at: number, secs: number) => (i: number) => (i < at * rate ? 0 : (Math.random() * 2 - 1) * Math.exp(-(i - at * rate) / (secs * rate)));
  const [high, body, plate] = [through(tap(0, 0.0016), 3100 * lean, 2.2, rate, n), through(tap(0.001, 0.004), 1150 * lean, 3, rate, n), through(tap(0.011, 0.006), 340 * lean, 2.4, rate, n)];
  return high.map((v, i) => v + body[i] * 0.9 + plate[i] * 0.8);
}

/** A well-oiled key on a thick board: a round, muffled knock and a softer one as it comes back up. */
function creamy(f: number, rate: number, n: number) {
  // The notes stay close together: these are keys, not a tune.
  const lean = Math.pow(f / 500, 0.3);
  const out = new Float32Array(n);
  const knock = (at: number, gain: number, lift: number) => {
    const from = Math.round(at * rate);
    for (const [hz, loud, fall] of [[215, 1, 0.017], [395, 0.75, 0.011], [720, 0.3, 0.006]]) {
      const w = (2 * Math.PI * hz * lean * lift) / rate;
      for (let i = from; i < n; i++) {
        const s = (i - from) / rate;
        out[i] += gain * loud * Math.min(1, s / 0.0012) * Math.exp(-s / fall) * Math.sin(w * (i - from));
      }
    }
    const felt = through((i) => (i < from ? 0 : (Math.random() * 2 - 1) * Math.exp(-(i - from) / (0.0035 * rate))), 820 * lean * lift, 0.9, rate, n);
    for (let i = from; i < n; i++) out[i] += felt[i] * gain * 1.1;
  };
  knock(0, 1, 1);
  knock(0.066, 0.26, 1.28);
  return out;
}

/** A bubble giving way: a skin that snaps and a little air that jumps up. */
function pop(f: number, rate: number, n: number) {
  const lean = Math.pow(f / 500, 0.5);
  const snap = through((i) => (Math.random() * 2 - 1) * Math.exp(-i / (0.0009 * rate)), 2300 * lean, 1.2, rate, n);
  let turn = 0;
  return snap.map((v, i) => {
    const s = i / rate;
    turn += (2 * Math.PI * 430 * lean * (1 + 1.1 * (1 - Math.exp(-s / 0.009)))) / rate;
    return v * 0.55 + Math.sin(turn) * Math.min(1, s / 0.0008) * Math.exp(-s / 0.0125);
  });
}

/** One notch of a metal ring: the spring lifts, then lands. */
function dial(f: number, rate: number, n: number) {
  const lean = Math.pow(f / 500, 0.35);
  const tap = (at: number, secs: number) => (i: number) => (i < at * rate ? 0 : (Math.random() * 2 - 1) * Math.exp(-(i - at * rate) / (secs * rate)));
  const lift = through(tap(0, 0.0012), 2100 * lean, 2.6, rate, n);
  const land = through(tap(0.009, 0.0018), 1250 * lean, 3.4, rate, n);
  return lift.map((v, i) => {
    const s = i / rate - 0.009;
    return v * 0.6 + land[i] * 1.2 + (s > 0 ? 0.16 * Math.sin(2 * Math.PI * 290 * lean * s) * Math.exp(-s / 0.009) : 0);
  });
}

const THINGS: Record<Exclude<SoundPack, 'auto' | keyof typeof VOICES>, Thing> = {
  marimba: { tune: 0.75, level: 1, room: 0.16, rings: 0.42, play: bars([[1, 1, 1], [3.93, 0.24, 0.28], [9.4, 0.08, 0.1]], 0.5, 0.004) },
  felt: { tune: 0.75, level: 0.95, room: 0.26, rings: 0.7, play: bars([[1, 1, 1], [1.0016, 0.45, 1.2], [2.002, 0.36, 0.55], [3.008, 0.13, 0.32], [4.02, 0.05, 0.2]], 0.9, 0.007) },
  drop: { tune: 1.25, level: 0.9, room: 0.24, rings: 0.13, play: drop },
  keys: { tune: 1, level: 0.85, room: 0.05, rings: 0.06, play: key },
  creamy: { tune: 1, level: 1, room: 0.05, rings: 0.14, vary: 0.07, play: creamy },
  pop: { tune: 1, level: 0.85, room: 0.07, rings: 0.07, vary: 0.16, play: pop },
  dial: { tune: 1, level: 0.8, room: 0.04, rings: 0.06, vary: 0.04, play: dial },
};
const isThing = (pack: string): pack is keyof typeof THINGS => pack in THINGS;

const made = new Map<string, AudioBuffer>();
let room: AudioNode | undefined;

/** The small room: a third of a second of soft echo, the same for every thing. */
function around(ctx: AudioContext): AudioNode {
  if (room) return room;
  const n = Math.ceil(ctx.sampleRate * 0.34);
  const echo = ctx.createBuffer(2, n, ctx.sampleRate);
  for (let c = 0; c < 2; c++) {
    const data = echo.getChannelData(c);
    let soft = 0;
    for (let i = 0; i < n; i++) data[i] = (soft += (Math.random() * 2 - 1 - soft) * 0.4) * Math.exp((-5.5 * i) / n) * Math.min(1, i / 400);
  }
  const node = ctx.createConvolver();
  node.buffer = echo;
  node.connect(ctx.destination);
  return (room = node);
}

function ringOut(pack: keyof typeof THINGS, freq: number, secs: number, loud: number, at: number): Stroke {
  const ctx = context!;
  const thing = THINGS[pack];
  const id = `${pack} ${Math.round(freq)} ${secs}`;
  let buffer = made.get(id);
  if (!buffer) {
    // A quick sound rings less: moving fast must not turn into a cloud.
    const ring = thing.vary ? thing.rings : thing.rings * Math.max(0.4, Math.min(secs / 0.14, 2));
    const n = Math.ceil(ctx.sampleRate * Math.min(ring * 1.1, 1.7));
    const wave = thing.play(freq * thing.tune, ctx.sampleRate, n, ring);
    // Every thing equally loud: what counts is the loudest fiftieth of a second.
    const step = Math.ceil(ctx.sampleRate / 50);
    let most = 1e-6, peak = 1e-6;
    for (let i = 0; i < n; i += step) {
      let sum = 0;
      for (let k = i; k < Math.min(n, i + step); k++) (sum += wave[k] * wave[k]), (peak = Math.max(peak, Math.abs(wave[k])));
      most = Math.max(most, Math.sqrt(sum / step));
    }
    const gain = Math.min(0.036 / most, 0.24 / peak);
    const edge = ctx.sampleRate * 0.0012, tail = ctx.sampleRate * 0.02;
    buffer = ctx.createBuffer(1, n, ctx.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < n; i++) data[i] = wave[i] * gain * Math.min(1, i / edge, (n - i) / tail);
    made.set(id, buffer);
  }
  const src = ctx.createBufferSource();
  src.buffer = buffer;
  src.playbackRate.value = 1 + (Math.random() - 0.5) * (thing.vary ?? 0.014);
  const gain = ctx.createGain();
  gain.gain.value = loud * thing.level;
  const send = ctx.createGain();
  send.gain.value = thing.room;
  src.connect(gain).connect(ctx.destination);
  gain.connect(send).connect(around(ctx));
  src.addEventListener('ended', () => live--);
  src.start(ctx.currentTime + at);
  return { gain, srcs: [src] };
}

/** "auto" keeps what Vela did before packs: the theme decides. */
export function packForTheme(theme: string): 'deep' | 'vela' {
  return theme === 'abisso' ? 'deep' : 'vela';
}

let context: AudioContext | undefined;
let on = true;
let voice: Exclude<SoundPack, 'auto'> = 'vela';

export function setSound(enabled: boolean, pack: SoundPack, theme: string): void {
  on = enabled;
  voice = known(pack, theme);
}

/** A name from a newer or older Vela falls back to the theme's own. */
function known(pack: SoundPack, theme: string): Exclude<SoundPack, 'auto'> {
  return pack !== 'auto' && (pack in VOICES || isThing(pack)) ? pack : packForTheme(theme);
}

// A sprint down a long list lights many sounds at once: past this many, the
// newest give way, previews included, so a burst can never pile up into a peak.
const FULL = 10;
let live = 0;

/** One scheduled note: kept around so a preview can be faded out mid-flight. */
interface Stroke {
  gain: GainNode;
  srcs: AudioScheduledSourceNode[];
}

function hit(name: Sound, pack = voice, bend = 1, shift = 0): Stroke[] {
  if (!on) return [];
  context ??= new AudioContext();
  if (context.state === 'suspended') void context.resume();
  // Every hit drifts a hair, so a repeated sound never lands exactly the same.
  const wobble = 1 + (Math.random() - 0.5) * 0.016;
  const strokes: Stroke[] = [];
  for (const [f, d, loud, at = 0, slide = 1] of TUNES[name]) {
    if (live >= FULL) break;
    live++;
    if (isThing(pack)) strokes.push(ringOut(pack, f, d, loud, at + shift));
    else {
      const v = VOICES[pack];
      strokes.push(strike(f * v.tune * bend * wobble, d * v.len, loud * v.level, at + shift, slide, v));
    }
  }
  return strokes;
}

// A note is a fundamental with two quiet detuned partials for body, a short
// hush of noise on the attack, and a gentle lowpass so nothing turns shrill.
const PARTIALS: [number, number][] = [[1, 1], [1.007, 0.22], [2.006, 0.12]];

function strike(freq: number, secs: number, peak: number, at: number, slide: number, v: Voice): Stroke {
  const ctx = context!;
  const start = ctx.currentTime + at;
  const end = start + secs;
  const gain = ctx.createGain();
  // Every voice keeps a little noise for the click, stronger in wood and glass.
  const air = Math.min(0.85, v.grain + 0.14);
  const tonePeak = Math.max(peak * 0.85 * (1 - air * 0.5), 0.0002);
  const noiseLevel = (peak * air * 0.7) / tonePeak;
  // A soft attack and a two-step decay read as a natural knock, not a beep.
  const attack = Math.max(0.004, Math.min(0.014, secs * 0.3));
  gain.gain.setValueAtTime(0.0001, start);
  gain.gain.exponentialRampToValueAtTime(tonePeak, start + attack);
  gain.gain.exponentialRampToValueAtTime(Math.max(tonePeak * 0.32, 0.0002), start + attack + (secs - attack) * 0.42);
  gain.gain.exponentialRampToValueAtTime(0.0001, end);
  gain.connect(ctx.destination);
  const colour = ctx.createBiquadFilter();
  colour.type = 'lowpass';
  colour.frequency.value = Math.max(480, Math.min(freq * 4.5, 4800));
  colour.Q.value = 0.5;
  colour.connect(gain);
  const srcs: AudioScheduledSourceNode[] = [];
  for (const [ratio, level] of PARTIALS) {
    const tone = ctx.createOscillator();
    tone.type = ratio === 1 ? v.wave : 'sine';
    // A tiny drift on the upper partials keeps the body alive.
    const drift = 1 + (ratio === 1 ? 0 : (Math.random() - 0.5) * 0.008);
    tone.frequency.setValueAtTime(freq * ratio * drift, start);
    tone.frequency.exponentialRampToValueAtTime(freq * ratio * drift * slide, end);
    const part = ctx.createGain();
    part.gain.value = level;
    tone.connect(part).connect(colour);
    // The count goes down with the note, even when a preview cuts it short.
    if (ratio === 1) tone.addEventListener('ended', () => live--);
    srcs.push(tone);
    tone.start(start);
    tone.stop(end + 0.06);
  }
  srcs.push(noise(start, Math.max(0.02, Math.min(secs, 0.11)), noiseLevel, freq, v, gain));
  return { gain, srcs };
}

let white: AudioBuffer | undefined;

/** A breath of filtered noise for the first instant of a note. */
function noise(start: number, secs: number, level: number, freq: number, v: Voice, bus: GainNode): AudioBufferSourceNode {
  const ctx = context!;
  if (!white) {
    white = ctx.createBuffer(1, Math.ceil(ctx.sampleRate), ctx.sampleRate);
    const data = white.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
  }
  const src = ctx.createBufferSource();
  src.buffer = white;
  const filter = ctx.createBiquadFilter();
  filter.type = 'lowpass';
  filter.frequency.value = Math.max(260, Math.min(v.cut || freq * 3.2, 4500));
  filter.Q.value = v.q;
  const gain = ctx.createGain();
  const end = start + Math.max(0.02, secs);
  gain.gain.setValueAtTime(0.0001, start);
  gain.gain.exponentialRampToValueAtTime(Math.max(level, 0.0002), start + Math.min(0.008, secs * 0.3));
  gain.gain.exponentialRampToValueAtTime(0.0001, end);
  src.connect(filter).connect(gain).connect(bus);
  src.start(start, Math.random() * Math.max(0, white.duration - secs), secs);
  src.stop(end + 0.03);
  return src;
}

// Only the newest preview is heard: moving on fades out the one before it.
let preview: Stroke[] = [];

/** Moving onto a card plays a little of the pack: choosing is listening. */
export function previewPack(pack: SoundPack, theme: string): void {
  cancel(preview);
  const v = known(pack, theme);
  preview = [...hit('move', v), ...hit('select', v, 1, 0.13), ...hit('open', v, 1, 0.3)];
}

/** A quick fade, never a hard stop: no click on the way out either. */
function cancel(strokes: Stroke[]): void {
  if (!strokes.length || !context) return;
  const now = context.currentTime;
  for (const { gain, srcs } of strokes) {
    gain.gain.cancelScheduledValues(now);
    gain.gain.setValueAtTime(Math.max(gain.gain.value, 0.0001), now);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.03);
    for (const src of srcs) {
      try {
        src.stop(now + 0.04);
      } catch {
        // A note that already finished has nothing to stop.
      }
    }
  }
}

// A short controller pulse next to the sound. Rust checks the rumble setting,
// stops everything with no pad connected, and spaces move ticks 70 ms apart.
function buzz(strength: number, ms: number, tick = false): void {
  void quiet('rumble', { strength, ms, tick });
}

export const sounds = {
  // A tiny random detune, so a fast scroll is not a machine gun.
  move: () => {
    hit('move', voice, 1 + (Math.random() - 0.5) * 0.04);
    buzz(0.18, 24, true);
  },
  edge: () => {
    hit('edge');
    buzz(0.3, 55);
  },
  select: () => {
    hit('select');
    buzz(0.46, 80);
  },
  back: () => hit('back'),
  open: () => {
    hit('open');
    buzz(0.46, 80);
  },
  close: () => hit('close'),
  error: () => {
    hit('error');
    buzz(0.36, 60);
    setTimeout(() => buzz(0.28, 60), 140);
  },
  launch: () => {
    hit('launch');
    buzz(0.6, 160);
  },
  tab: () => {
    hit('tab');
    buzz(0.18, 24, true);
  },
  menuOpen: () => {
    hit('menuOpen');
    buzz(0.42, 90);
  },
  menuClose: () => hit('menuClose'),
  home: () => hit('home'),
  key: () => {
    hit('key');
    buzz(0.14, 18, true);
  },
  toggleOn: () => hit('toggleOn'),
  toggleOff: () => hit('toggleOff'),
};
