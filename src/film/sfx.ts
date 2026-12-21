// Short sounds for the cuts, made on the spot.
let audio: AudioContext | undefined;
let hiss: AudioBuffer | undefined;

export function sound(kind: 'tick' | 'thump' | 'yes') {
  const ctx = (audio ??= new AudioContext());
  if (ctx.state === 'suspended') void ctx.resume();
  const t = ctx.currentTime;
  const tone = (from: number, to: number, loud: number, long: number, at = 0) => {
    const o = ctx.createOscillator(), g = ctx.createGain();
    o.frequency.setValueAtTime(from, t + at);
    o.frequency.exponentialRampToValueAtTime(to, t + at + long * 0.6);
    g.gain.setValueAtTime(0.0001, t + at);
    g.gain.exponentialRampToValueAtTime(loud, t + at + 0.004);
    g.gain.exponentialRampToValueAtTime(0.0001, t + at + long);
    o.connect(g).connect(ctx.destination);
    o.start(t + at);
    o.stop(t + at + long);
  };
  const click = (loud: number, long: number, pitch: number) => {
    if (!hiss) {
      hiss = ctx.createBuffer(1, ctx.sampleRate / 4, ctx.sampleRate);
      const d = hiss.getChannelData(0);
      for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    }
    const n = ctx.createBufferSource(), f = ctx.createBiquadFilter(), g = ctx.createGain();
    n.buffer = hiss;
    f.type = 'bandpass';
    f.frequency.value = pitch;
    g.gain.setValueAtTime(loud, t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + long);
    n.connect(f).connect(g).connect(ctx.destination);
    n.start(t);
    n.stop(t + long);
  };
  if (kind === 'thump') (tone(120, 44, 0.55, 0.26), click(0.12, 0.03, 1800));
  else if (kind === 'tick') (click(0.3, 0.035, 2600), tone(210, 90, 0.22, 0.09));
  else (tone(660, 660, 0.12, 0.16), tone(990, 990, 0.12, 0.3, 0.07));
}
