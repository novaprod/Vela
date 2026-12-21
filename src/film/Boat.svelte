<script lang="ts">
  // The logo: the hull floats up, the sails fill, the name comes out of them.
  // Sizes count in `--u`, so it fits a wide film and a tall one.
  type Step = 'none' | 'hull' | 'sail' | 'name' | 'line' | 'open' | 'away' | 'end' | 'black';
  let { step, first = '', last = '', tall = false, white = false }: { step: Step; first?: string; last?: string; tall?: boolean; white?: boolean } = $props();
  let sail: SVGPathElement;

  /** The big sail's outline on screen, `times` larger around its own middle. */
  export function outline(times: number): string {
    const at = sail.getScreenCTM()!;
    const long = sail.getTotalLength();
    const points = Array.from({ length: 60 }, (_, i) => sail.getPointAtLength((long * i) / 60).matrixTransform(at));
    const mid = points.reduce((b, p) => ({ x: b.x + p.x / 60, y: b.y + p.y / 60 }), { x: 0, y: 0 });
    return `polygon(${points.map((p) => `${(mid.x + (p.x - mid.x) * times).toFixed(1)}px ${(mid.y + (p.y - mid.y) * times).toFixed(1)}px`).join(',')})`;
  }
</script>

<div class={['logo', step, { tall, white }]}>
  <svg viewBox="84 84 344 356">
    <path class="main" bind:this={sail} d="M214 92C330 150 400 226 424 322C352 306 282 306 214 322Z" />
    <path class="jib" d="M186 168C150 214 118 266 98 322C128 314 158 312 186 316Z" />
    <path class="hull" d="M92 362C196 340 316 340 420 362C388 412 332 432 256 432C180 432 124 412 92 362Z" />
  </svg>
  <b>{#each 'Vela' as letter, i}<i style:--i={i}>{letter}</i>{/each}</b>
  <p class="first">{first}</p>
  <p class="last">{last}</p>
</div>

<style>
  .logo { --out: cubic-bezier(0.16, 1, 0.3, 1); position: absolute; inset: 0; }
  svg { position: absolute; left: 50%; top: 50%; width: calc(var(--u) * 19); margin: calc(var(--u) * -10.5) 0 0 calc(var(--u) * -9.5); overflow: visible; transition: transform 1s cubic-bezier(0.65, 0, 0.15, 1); animation: float 5s ease-in-out infinite alternate; }
  @keyframes float { from { rotate: -1.6deg; } to { rotate: 1.6deg; } }
  .hull { fill: #f5f0e6; transform: translateY(80px); opacity: 0; transition: transform 1.1s var(--out), opacity 0.5s; }
  .white path { fill: #fff; }
  .main, .jib { transform-box: fill-box; }
  .main { fill: #f5f0e6; transform-origin: 0 100%; transform: scale(0.02, 0.7); opacity: 0; transition: transform 1.2s var(--out), opacity 0.2s; }
  .jib { fill: #ff5b35; transform-origin: 100% 100%; transform: scale(0.02, 0.6); opacity: 0; transition: transform 1.1s 0.28s var(--out), opacity 0.2s 0.28s; }
  .logo:not(.none) .hull, .logo:not(.none, .hull) :is(.main, .jib) { transform: none; opacity: 1; }
  .logo:not(.none, .hull, .sail) svg { transform: translateX(calc(var(--u) * -17)); }
  .logo:is(.open, .line, .end) svg { animation-play-state: paused; }
  .away { visibility: hidden; }
  b { position: absolute; left: calc(50% - var(--u) * 4.5); top: calc(50% - var(--u) * 10.2); font: 750 calc(var(--u) * 16) / 1.1 'Bricolage Grotesque Variable'; letter-spacing: -0.04em; overflow: clip; padding: 0 0.1em 0 0.03em; }
  b i { display: inline-block; font-style: normal; transform: translateY(105%); transition: transform 0.95s calc(var(--i) * 70ms + 480ms) var(--out); }
  .logo:is(.name, .line, .open, .end) b i { transform: none; }
  p { position: absolute; left: 0; right: 0; top: calc(50% + var(--u) * 13); margin: 0; text-align: center; font: 550 calc(var(--u) * 2.6) 'Figtree Variable'; color: #a9b5b3; opacity: 0; transform: translateY(0.5em); transition: opacity 0.7s, transform 0.9s var(--out); }
  .line .first, .end .last { opacity: 1; transform: none; }

  /* On a tall film the name goes under the boat. */
  .logo.tall:not(.none, .hull, .sail) svg { transform: translateY(calc(var(--u) * -11)); }
  .tall b { left: 0; right: 0; top: calc(50% + var(--u) * 1); text-align: center; }
  .tall p { top: calc(50% + var(--u) * 22); }
</style>
