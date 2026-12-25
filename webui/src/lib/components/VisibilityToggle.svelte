<script lang="ts">
  let {
    visible,
    showLabel,
    hideLabel,
    onchange,
  }: {
    visible: boolean;
    showLabel: string;
    hideLabel: string;
    onchange: (visible: boolean) => void;
  } = $props();
</script>

<button
  type="button"
  class="icon-btn"
  aria-label={visible ? hideLabel : showLabel}
  title={visible ? hideLabel : showLabel}
  onclick={() => onchange(!visible)}
>
  {#if visible}
    <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M3 3l18 18"></path>
      <path d="M10.6 10.6a2.5 2.5 0 0 0 3.3 3.3"></path>
      <path d="M9.7 5.2A10.5 10.5 0 0 1 12 5c6.5 0 10 7 10 7a17.5 17.5 0 0 1-3.1 4.1"></path>
      <path d="M6.6 6.6C4 8.2 2 12 2 12s3.5 7 10 7c1.5 0 2.9-.4 4.1-1"></path>
    </svg>
  {:else}
    <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z"></path>
      <circle cx="12" cy="12" r="2.5"></circle>
    </svg>
  {/if}
</button>
