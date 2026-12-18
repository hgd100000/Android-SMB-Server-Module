<script lang="ts">
  export let label: string;
  export let description = '';
  export let checked: boolean;
  export let onchange: (value: boolean) => void;
  export let disabled = false;

  function handleChange(event: Event) {
    onchange((event.currentTarget as HTMLInputElement).checked);
  }
</script>

<label class="switch-row" class:disabled>
  <span class="switch-copy">
    <span class="switch-label">{label}</span>
    {#if description}<span class="switch-desc">{description}</span>{/if}
  </span>
  <span class="switch">
    <input
      type="checkbox"
      {checked}
      {disabled}
      aria-label={label}
      onchange={handleChange}
    />
    <span class="switch-track"><span class="switch-thumb"></span></span>
  </span>
</label>
