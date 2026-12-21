<script lang="ts" module>
  // Simple signs for the known web apps, drawn for Vela: one colour, 24x24.
  const signs: Record<string, string> = {
    'web:youtube': '<path fill-rule="evenodd" d="M5 4.500h14A3.500 3.500 0 0 1 22.500 8v8a3.500 3.500 0 0 1-3.500 3.500H5A3.500 3.500 0 0 1 1.500 16V8A3.500 3.500 0 0 1 5 4.500Zm4.900 3.900v7.200l6.200-3.600Z"/>',
    'web:netflix': '<path d="M5 2h4.300v20H5ZM14.700 2H19v20h-4.300Z" opacity=".72"/><path d="M5 2h4.300L19 22h-4.300Z"/>',
    'web:twitch': '<path fill-rule="evenodd" d="M5.200 2H21v11.300L16.700 17.600h-3.500L9.700 21H7.300v-3.400H3V5.900ZM6 4.600v10.200h3.500v2.300l2.400-2.300h3.700l2.800-2.800V4.600Zm4.300 2.800h2v5h-2Zm4.400 0h2v5h-2Z"/>',
    'web:spotify': '<path fill-rule="evenodd" d="M12 1.500a10.500 10.500 0 1 0 0 21 10.500 10.500 0 0 0 0-21ZM6 7.300c4.300-1.300 9.200-.8 12.700 1.300l-1.100 1.900C14.600 8.700 10.400 8.300 6.600 9.400Zm.5 4c3.700-1 7.600-.6 10.700 1.200l-1 1.700c-2.700-1.500-6-1.900-9.200-1Zm.5 3.800c3-.8 6-.5 8.600 1l-.9 1.500c-2.200-1.200-4.700-1.500-7.300-.8Z"/>',
    'web:primevideo': '<path d="M8.500 3.200v9.600L17 8Z"/><path d="M2.500 15.500c5.500 4 12.500 4.200 18 .8" fill="none" stroke="currentColor" stroke-width="2.200"/><path d="M17.300 14.700 22 14l-1 4.600Z"/>',
    'web:disneyplus': '<path d="M2 12.500C5.500 4.200 16 3 21 9.800" fill="none" stroke="currentColor" stroke-width="2.200"/><path d="M11 10.500h2.600v3.700h3.700v2.600h-3.700v3.700H11v-3.700H7.300v-2.600H11Z"/>',
    'web:crunchyroll': '<path fill-rule="evenodd" d="M12 1.800A10.200 10.200 0 0 1 22.200 12c0 .7-.1 1.300-.2 2A8 8 0 1 0 10.900 22 10.200 10.200 0 0 1 12 1.800Z"/><path d="M14.200 8.200a6 6 0 1 0 5.500 8.500 2.700 2.700 0 0 1-3.900-3.500 2.700 2.700 0 0 1 2-1.600 6 6 0 0 0-3.600-3.400Z"/>',
    'web:geforcenow': '<path fill-rule="evenodd" d="M7 19.500a5.300 5.300 0 0 1-.8-10.500A6.700 6.700 0 0 1 19 10.300a4.700 4.700 0 0 1-1 9.200Zm3-9v6.600l5.600-3.300Z"/>',
    'web:xboxcloud': '<path d="M12 1.500c2.200 0 4.300.7 6 1.900-1.700-.3-4 .8-6 2.300-2-1.500-4.300-2.600-6-2.300a10.500 10.500 0 0 1 6-1.900ZM4.300 4.900c1.500-.3 3.600 1 5.500 2.800-3.500 3.600-5.900 8-5.600 11.300A10.500 10.500 0 0 1 4.300 4.900ZM19.700 4.900a10.500 10.500 0 0 1 .1 14.100c.3-3.300-2.100-7.700-5.600-11.300 1.900-1.800 4-3.100 5.500-2.800ZM12 9.800c3.500 3.300 6.200 7.300 5.800 10.900a10.500 10.500 0 0 1-11.600 0C5.800 17.100 8.500 13.100 12 9.800Z"/>',
  };
</script>

<script lang="ts">
  import type { App } from '../lib/types';

  let { app }: { app: App } = $props();
  let broken = $state(false);
</script>

<!-- Takes the size of the box around it. -->
{#if signs[app.id]}<svg viewBox="0 0 24 24" aria-hidden="true">{@html signs[app.id]}</svg>
{:else if app.icon && !broken}<img src={app.icon} alt="" loading="lazy" onerror={() => (broken = true)} />
{:else}<i>{app.name[0]}</i>{/if}

<style>
  svg, img, i { display: block; width: 100%; height: 100%; object-fit: contain; }
  svg { fill: currentColor; }
  i { container-type: size; display: grid; place-items: center; border-radius: 24%; background: var(--panel-up); font: 700 1.5rem var(--display); color: var(--ink); }
</style>
