<script lang="ts">
  import { onMount, tick } from 'svelte';

  type InterfaceEntry = { name: string; detail: string };
  let {
    entries = [],
    align = 'start',
  }: {
    entries?: InterfaceEntry[];
    align?: 'start' | 'end';
  } = $props();

  let container = $state<HTMLDivElement>();
  let measure = $state<HTMLDivElement>();
  let stacked = $state(false);

  function updateLayout() {
    if (!container || !measure || !entries.length) {
      stacked = false;
      return;
    }
    const available = container.clientWidth;
    const needed = measure.getBoundingClientRect().width;
    stacked = needed > available + 1;
  }

  $effect(() => {
    void entries;
    void tick().then(updateLayout);
  });

  onMount(() => {
    const observer = new ResizeObserver(updateLayout);
    if (container) observer.observe(container);
    updateLayout();
    return () => observer.disconnect();
  });
</script>

<div class={['interface-layout', { 'align-end': align === 'end' }]} bind:this={container}>
  <div class="interface-measure" bind:this={measure} aria-hidden="true">
    {#each entries as entry (entry.name + ' ' + entry.detail)}
      <span class="interface-entry">
        <span class="interface-name">{entry.name}</span>
        <span class="interface-dot">·</span>
        <span class="interface-detail">{entry.detail}</span>
      </span>
    {/each}
  </div>
  <div class={['interface-list', { stacked }]}>
    {#each entries as entry (entry.name + ' ' + entry.detail)}
      <span class="interface-entry">
        <span class="interface-name">{entry.name}</span>
        <span class="interface-dot">·</span>
        <span class="interface-detail">{entry.detail}</span>
      </span>
    {/each}
  </div>
</div>

<style>
  .interface-layout {
    position: relative;
    min-width: 0;
  }

  .interface-measure {
    position: absolute;
    left: 0;
    top: 0;
    width: max-content;
    height: 0;
    overflow: hidden;
    visibility: hidden;
    pointer-events: none;
    white-space: nowrap;
    display: inline-flex;
    align-items: baseline;
    gap: 12px;
  }

  .interface-list {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px 12px;
  }

  .interface-list.stacked {
    flex-direction: column;
    flex-wrap: nowrap;
    align-items: flex-start;
    gap: 3px;
  }

  .align-end .interface-list {
    justify-content: flex-end;
  }

  .align-end .interface-list.stacked {
    align-items: flex-end;
  }

  .interface-entry {
    display: inline-flex;
    align-items: baseline;
    gap: 4px;
    white-space: nowrap;
    font-size: 13px;
  }

  .interface-dot {
    color: var(--on-surface-3);
  }

  .interface-detail {
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    font-size: 12px;
  }
</style>
