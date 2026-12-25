<script lang="ts">
  let {
    label,
    description = '',
    checked,
    onchange,
    disabled = false,
  }: {
    label: string;
    description?: string;
    checked: boolean;
    onchange: (value: boolean) => void;
    disabled?: boolean;
  } = $props();

  function handleChange(event: Event) {
    onchange((event.currentTarget as HTMLInputElement).checked);
  }
</script>

<label class={['switch-row', { disabled }]}>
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
