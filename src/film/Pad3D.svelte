<script lang="ts">
  import { onMount } from 'svelte';
  import type { Button } from '../lib/types';
  import { drawPad, type Hold } from './pad3d';

  // Its picture is wider than the controller, so no turn ever cuts it.
  let { lit = '', yaw = 0.16, pitch = -0.55, roll = -0.035 }: { lit?: Button | 'guide' | '' } & Partial<Hold> = $props();
  let canvas: HTMLCanvasElement;
  onMount(() => drawPad(canvas, () => ({ lit, hold: { yaw, pitch, roll } })));
</script>

<canvas bind:this={canvas}></canvas>

<style>
  canvas { display: block; width: 100%; aspect-ratio: 4 / 3; filter: drop-shadow(0 2.2rem 2.4rem rgb(0 0 0 / 0.45)); }
</style>
