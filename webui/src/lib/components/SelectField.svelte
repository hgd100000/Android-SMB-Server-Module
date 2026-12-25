<script lang="ts">
  import { onMount, tick } from 'svelte';

  type SelectOption = { value: string; label: string };

  let {
    label,
    value,
    options,
    onchange,
    disabled = false,
  }: {
    label: string;
    value: string;
    options: SelectOption[];
    onchange: (value: string) => void;
    disabled?: boolean;
  } = $props();

  let root = $state<HTMLDivElement>();
  let trigger = $state<HTMLButtonElement>();
  let menu = $state<HTMLDivElement | null>(null);
  let open = $state(false);
  let activeIndex = $state(0);
  let menuLeft = $state(0);
  let menuTop = $state<number | null>(null);
  let menuBottom = $state<number | null>(null);
  let menuWidth = $state(0);
  let menuMaxHeight = $state(280);

  let selectedIndex = $derived(Math.max(0, options.findIndex(option => option.value === value)));
  let selectedLabel = $derived(options.find(option => option.value === value)?.label ?? '');

  function focusOption(index: number) {
    if (!options.length || !menu) return;
    activeIndex = Math.max(0, Math.min(options.length - 1, index));
    const buttons = menu.querySelectorAll<HTMLButtonElement>('[role="option"]');
    const button = buttons[activeIndex];
    if (!button) return;
    button.focus({ preventScroll: true });
    const menuRect = menu.getBoundingClientRect();
    const buttonRect = button.getBoundingClientRect();
    if (buttonRect.top < menuRect.top) menu.scrollTop -= menuRect.top - buttonRect.top;
    else if (buttonRect.bottom > menuRect.bottom) menu.scrollTop += buttonRect.bottom - menuRect.bottom;
  }

  async function openMenu() {
    if (disabled || open || !options.length || !trigger) return;
    const rect = trigger.getBoundingClientRect();
    const margin = 8;
    const estimatedHeight = Math.min(280, options.length * 48 + 8);
    const styles = getComputedStyle(document.documentElement);
    const safeTop = Number.parseFloat(styles.getPropertyValue('--safe-area-inset-top')) || 0;
    const spaceBelow = window.innerHeight - rect.bottom - margin;
    const spaceAbove = rect.top - safeTop - margin;
    const openUp = spaceBelow < estimatedHeight && spaceAbove > spaceBelow;

    menuMaxHeight = Math.max(96, Math.min(280, openUp ? spaceAbove : spaceBelow));
    menuWidth = Math.min(Math.max(rect.width, 180), window.innerWidth - margin * 2);
    menuLeft = Math.max(margin, Math.min(rect.left, window.innerWidth - menuWidth - margin));
    if (openUp) {
      menuTop = null;
      menuBottom = window.innerHeight - rect.top + 6;
    } else {
      menuBottom = null;
      menuTop = rect.bottom + 6;
    }

    activeIndex = selectedIndex;
    open = true;
    await tick();
    focusOption(activeIndex);
  }

  function closeMenu(restoreFocus = false) {
    if (!open) return;
    open = false;
    menu = null;
    if (restoreFocus) void tick().then(() => trigger?.focus());
  }

  function toggleMenu() {
    if (disabled) return;
    if (open) closeMenu(true);
    else void openMenu();
  }

  function choose(option: SelectOption) {
    closeMenu(true);
    if (option.value !== value) onchange(option.value);
  }

  function onTriggerKeydown(event: KeyboardEvent) {
    if (disabled) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      void openMenu();
    }
  }

  function onMenuKeydown(event: KeyboardEvent) {
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      focusOption(activeIndex + 1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      focusOption(activeIndex - 1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      focusOption(0);
    } else if (event.key === 'End') {
      event.preventDefault();
      focusOption(options.length - 1);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      closeMenu(true);
    } else if (event.key === 'Tab') {
      closeMenu(false);
    }
  }

  function onWindowClick(event: MouseEvent) {
    if (!open) return;
    const target = event.target as Node;
    if (root && !root.contains(target) && !menu?.contains(target)) closeMenu(false);
  }

  onMount(() => {
    const closeOnViewportChange = () => {
      if (open) closeMenu(false);
    };
    window.addEventListener('scroll', closeOnViewportChange, true);
    window.addEventListener('resize', closeOnViewportChange);
    return () => {
      window.removeEventListener('scroll', closeOnViewportChange, true);
      window.removeEventListener('resize', closeOnViewportChange);
    };
  });
</script>

<div class="select-field" bind:this={root}>
  <span class="field-label">{label}</span>
  <button
    bind:this={trigger}
    type="button"
    class="select select-trigger"
    aria-label={label}
    aria-haspopup="listbox"
    aria-expanded={open}
    disabled={disabled}
    onclick={toggleMenu}
    onkeydown={onTriggerKeydown}
  >
    <span class="select-value">{selectedLabel || value || '-'}</span>
    <svg class="select-chevron" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="m6 9 6 6 6-6"></path>
    </svg>
  </button>
  {#if open}
    <div
      bind:this={menu}
      class="select-menu"
      role="listbox"
      tabindex="-1"
      aria-label={label}
      style={`left:${menuLeft}px; width:${menuWidth}px; max-height:${menuMaxHeight}px; ${menuTop === null ? `bottom:${menuBottom}px` : `top:${menuTop}px`};`}
      onkeydown={onMenuKeydown}
    >
      {#each options as option, index (option.value)}
        <button
          type="button"
          class={['select-option', { selected: option.value === value }]}
          role="option"
          aria-selected={option.value === value}
          tabindex="-1"
          onclick={() => choose(option)}
          onfocus={() => { activeIndex = index; }}
        >
          <span class="select-option-label">{option.label}</span>
          {#if option.value === value}
            <svg class="select-option-check" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="m5 12 4 4L19 6"></path>
            </svg>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<svelte:window onclick={onWindowClick} />
