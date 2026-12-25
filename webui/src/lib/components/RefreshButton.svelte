<script lang="ts">
  let {
    label,
    busy = false,
    onactivate,
  }: {
    label: string;
    busy?: boolean;
    onactivate: () => void;
  } = $props();
</script>

<button
  type="button"
  class="icon-btn"
  aria-label={label}
  title={label}
  aria-busy={busy}
  disabled={busy}
  onclick={() => onactivate()}
>
  <svg
    viewBox="0 0 24 24"
    width="18"
    height="18"
    fill="none"
    stroke="currentColor"
    stroke-width="2"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    class={{ spinning: busy }}
  >
    <path d="M20 11a8 8 0 0 0-14.9-3"></path>
    <path d="M4 4v4h4"></path>
    <path d="M4 13a8 8 0 0 0 14.9 3"></path>
    <path d="M20 20v-4h-4"></path>
  </svg>
</button>

<style>
  .spinning {
    animation: refresh-spin 0.9s linear infinite;
  }

  @keyframes refresh-spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
