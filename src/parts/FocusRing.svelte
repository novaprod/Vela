<script lang="ts">
  import { onMount } from 'svelte';
  import { current, ensureFocus } from '../lib/nav';
  import { vela } from '../lib/state.svelte';

  // One frame for the whole interface. It glides from item to item instead of
  // blinking on and off, which makes it easy to follow from the couch.
  let ring: HTMLDivElement;

  onMount(() => {
    const at = { x: 0, y: 0, w: 0, h: 0, r: 0 };
    let shown = false;
    let last = performance.now();
    let id = 0;
    let lost = 0;
    const step = (now: number) => {
      id = requestAnimationFrame(step);
      const dt = Math.min(now - last, 50);
      last = now;
      const el = current();
      // Whatever happens, the player is never left without a highlighted item.
      lost = el ? 0 : lost + dt;
      if (lost > 250) {
        lost = 0;
        ensureFocus();
      }
      if (!el || el.dataset.ring === 'none') {
        if (shown) ring.style.opacity = '0';
        shown = false;
        return;
      }
      const target = el.querySelector<HTMLElement>('[data-ring-here]') ?? el;
      const b = target.getBoundingClientRect();
      const radius = parseFloat(getComputedStyle(target).borderTopLeftRadius) || 0;
      const to = { x: b.x, y: b.y, w: b.width, h: b.height, r: radius };
      const glide = shown && vela.settings.motion === 'full';
      const ease = glide ? 1 - Math.exp(-dt / 38) : 1;
      let moved = !shown;
      for (const k of ['x', 'y', 'w', 'h', 'r'] as const) {
        const d = to[k] - at[k];
        if (Math.abs(d) < 0.25) at[k] = to[k];
        else {
          at[k] += d * ease;
          moved = true;
        }
      }
      if (moved) {
        ring.style.transform = `translate(${at.x}px, ${at.y}px)`;
        ring.style.width = `${at.w}px`;
        ring.style.height = `${at.h}px`;
        ring.style.setProperty('--r', `${at.r}px`);
      }
      if (!shown) ring.style.opacity = '1';
      shown = true;
    };
    id = requestAnimationFrame(step);
    return () => cancelAnimationFrame(id);
  });
</script>

<div class="ring" bind:this={ring} aria-hidden="true"></div>

<style>
  .ring { position: fixed; left: 0; top: 0; z-index: 90; pointer-events: none; opacity: 0; transition: opacity var(--quick); animation: appear 0.24s 0.24s backwards; border-radius: calc(var(--r) + 0.3rem); view-transition-name: ring; }
  .ring::after { content: ''; position: absolute; inset: calc(-1 * var(--ring-outset)); border: 0.24rem solid var(--ring); border-radius: calc(var(--r) + var(--ring-outset)); }
</style>
