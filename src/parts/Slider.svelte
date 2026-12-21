<script lang="ts">
  import { onMount } from 'svelte';
  import { onPad } from '../lib/nav';
  import { sounds } from '../lib/sound';
  import { t } from '../lib/state.svelte';
  import Icon, { type IconName } from './Icon.svelte';

  // Left and right change the value straight away. With `hold`, for pages where
  // left leads back to a menu, A takes hold of it first and lets go after.
  let { icon, label, value, text, disabled = false, first = false, hold = false, onchange, onpick }: {
    icon: IconName;
    label: string;
    value: number;
    text?: string;
    disabled?: boolean;
    first?: boolean;
    hold?: boolean;
    onchange: (value: number) => void;
    onpick?: () => void;
  } = $props();

  let held = $state(false);
  function pick() {
    if (!hold) return onpick?.();
    if (disabled) return sounds.edge();
    held = !held;
    if (held) sounds.toggleOn();
    else sounds.toggleOff();
  }
  onMount(() => onPad((button) => {
    if (!held || button !== 'b') return false;
    pick();
    return true;
  }));

  function steer(event: Event) {
    const { dir } = (event as CustomEvent<{ dir: string }>).detail;
    if (hold && !held) return;
    if (disabled || (dir !== 'left' && dir !== 'right')) return;
    event.preventDefault();
    const next = Math.max(0, Math.min(100, Math.round(value / 5) * 5 + (dir === 'right' ? 5 : -5)));
    if (next === value) sounds.edge();
    else {
      onchange(next);
      sounds.move();
    }
  }
  function drag(event: PointerEvent) {
    const bar = event.currentTarget as HTMLElement;
    const set = (e: PointerEvent) => {
      const b = bar.getBoundingClientRect();
      onchange(Math.round(Math.max(0, Math.min(1, (e.clientX - b.left) / b.width)) * 100));
    };
    bar.setPointerCapture(event.pointerId);
    set(event);
    bar.onpointermove = set;
    bar.onpointerup = () => (bar.onpointermove = null);
  }
</script>

<div class={['line slider', { off: disabled, held }]} data-held={held || undefined} onblur={() => (held = false)} role="slider" tabindex="0" aria-label={label} aria-valuenow={value} aria-valuemin="0" aria-valuemax="100" data-nav data-first={first || undefined} onsteer={steer} onclick={pick} onkeydown={() => {}}>
  <Icon name={icon} />
  <div class="grow">
    <div class="top"><b>{label}</b><span class="num dim">{#if hold}<em>{t(held ? 'holdOff' : 'holdOn')}</em>{/if}{#if held}<Icon name="left" size={1.1} />{/if}{text ?? `${value}%`}{#if held}<Icon name="right" size={1.1} />{/if}</span></div>
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
    <div class="hit" onpointerdown={drag} onclick={(e) => e.stopPropagation()}><i style:--v={value / 100}></i></div>
  </div>
</div>

<style>
  .top { display: flex; justify-content: space-between; }
  .hit { padding: 0.55rem 0 0.35rem; }
  i { display: block; height: 0.45rem; border-radius: 1rem; background: var(--line); overflow: hidden; }
  i::after { content: ''; display: block; height: 100%; border-radius: 1rem; background: var(--accent); transform-origin: left; transform: scaleX(var(--v)); transition: transform var(--quick) var(--ease); }
  .off { opacity: 0.45; }
  .top span { display: flex; align-items: center; gap: 0.5rem; }
  em { display: none; margin-right: 1.2rem; font-style: normal; font-size: 1.1rem; }
  .slider:focus em { display: block; }
  .held i { height: 0.9rem; }
  .held .num { color: var(--ink); font-weight: 650; }
</style>
