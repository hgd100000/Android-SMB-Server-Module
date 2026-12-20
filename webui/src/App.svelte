<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { get } from 'svelte/store';
  import Snackbar from './lib/components/Snackbar.svelte';
  import { messages } from './lib/i18n';
  import { serviceState } from './lib/serviceState';
  import { action, runServiceAction } from './lib/stores/actions';
  import { loadConfig } from './lib/stores/config';
  import { refreshStatus, status } from './lib/stores/status';
  import { activeTab, type Tab } from './lib/stores/ui';
  import StatusPage from './lib/pages/StatusPage.svelte';
  import SettingsPage from './lib/pages/SettingsPage.svelte';
  import AdvancedPage from './lib/pages/AdvancedPage.svelte';
  import MorePage from './lib/pages/MorePage.svelte';

  const icons = {
    status: 'M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z',
    settings: 'M19.14 12.94c.04-.31.06-.63.06-.94s-.02-.63-.06-.94l2.03-1.58c.18-.14.23-.38.12-.58l-1.92-3.32c-.12-.22-.37-.29-.59-.22l-2.39.96c-.5-.38-1.03-.7-1.62-.94l-.36-2.54c-.04-.24-.24-.41-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.57-1.62.94l-2.39-.96c-.22-.08-.47 0-.59.22L2.74 8.87c-.12.21-.08.45.12.58l2.03 1.58c-.04.31-.06.63-.06.94s.02.63.06.94l-2.03 1.58c-.18.14-.23.37-.12.58l1.92 3.32c.12.22.37.29.59.22l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96c.22.08.47 0 .59-.22l1.92-3.32c.12-.22.07-.45-.12-.58l-2.03-1.58zM12 15.6c-1.98 0-3.6-1.62-3.6-3.6s1.62-3.6 3.6-3.6 3.6 1.62 3.6 3.6-1.62 3.6-3.6 3.6z',
    advanced: 'M11.99 18.54l-7.37-5.73L3 14.07l9 7 9-7-1.63-1.27zM12 16l7.36-5.73L21 9l-9-7-9 7 1.63 1.27L12 16z',
    more: 'M6 10c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm12 0c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm-6 0c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2z',
    logo: 'M10 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z',
  };

  let mainElement: HTMLElement;
  let title = '';
  let active = false;
  let switchOn = false;

  $: title = $activeTab === 'status'
    ? $messages.tabStatus
    : $activeTab === 'settings'
      ? $messages.tabSettings
      : $activeTab === 'advanced'
        ? $messages.tabAdvanced
        : $messages.tabMore;

  $: active = !!$status
    && Boolean($status.running || $status.waitingNetwork || $status.waitingStorage);
  $: switchOn = active || $action === 'start' || $action === 'restart';

  const tabOrder: Tab[] = ['status', 'settings', 'advanced', 'more'];

  function iconFor(tab: Tab): string {
    if (tab === 'status') return icons.status;
    if (tab === 'settings') return icons.settings;
    if (tab === 'advanced') return icons.advanced;
    return icons.more;
  }

  $: navItems = tabOrder.map(tab => ({
    tab,
    label: tab === 'status'
      ? $messages.navStatus
      : tab === 'settings'
        ? $messages.navSettings
        : tab === 'advanced'
          ? $messages.navAdvanced
          : $messages.navMore,
    icon: iconFor(tab),
  }));

  async function selectTab(tab: Tab) {
    if ($activeTab === tab) return;
    activeTab.set(tab);
    if (tab === 'settings' || tab === 'advanced') void loadConfig();
    await tick();
    if (mainElement) mainElement.scrollTop = 0;
  }

  async function toggleService() {
    if (!$status || $action !== null) return;
    if (active) {
      await runServiceAction('stop', 'stopping');
    } else {
      await runServiceAction('start', 'starting');
    }
  }

  onMount(() => {
    void refreshStatus();
    let timer: number | null = null;
    const refreshSoon = () => {
      if (timer !== null) clearTimeout(timer);
      timer = window.setTimeout(() => {
        timer = null;
        if (get(action) !== null) return;
        if (document.visibilityState === 'hidden') return;
        void refreshStatus();
      }, 150);
    };
    const onVisibility = () => {
      if (document.visibilityState === 'visible') refreshSoon();
    };
    const connection = (navigator as Navigator & { connection?: EventTarget }).connection;
    document.addEventListener('visibilitychange', onVisibility);
    window.addEventListener('focus', refreshSoon);
    window.addEventListener('online', refreshSoon);
    window.addEventListener('offline', refreshSoon);
    window.addEventListener('pageshow', refreshSoon);
    connection?.addEventListener('change', refreshSoon);
    return () => {
      if (timer !== null) clearTimeout(timer);
      document.removeEventListener('visibilitychange', onVisibility);
      window.removeEventListener('focus', refreshSoon);
      window.removeEventListener('online', refreshSoon);
      window.removeEventListener('offline', refreshSoon);
      window.removeEventListener('pageshow', refreshSoon);
      connection?.removeEventListener('change', refreshSoon);
    };
  });
</script>

<div class="app-shell">
  <header class="top-bar">
    <div class="top-bar__inner">
      <div class="top-bar__brand">
        <span class="top-bar__logo" aria-hidden="true">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
            <path d={icons.logo} />
          </svg>
        </span>
        <div class="top-bar__title">
          <h1 class="top-bar__name">SMB Server</h1>
          <div class="top-bar__page">{title}</div>
        </div>
      </div>
      <button
        class="state-chip state-toggle tone-{$serviceState.tone}"
        class:on={switchOn}
        role="switch"
        aria-checked={switchOn}
        aria-label={$messages.serviceToggle}
        aria-live="polite"
        disabled={!$status || $action !== null}
        onclick={toggleService}
      >
        <span class="switch" aria-hidden="true">
          <span class="switch-track"><span class="switch-thumb"></span></span>
        </span>
        <span class="state-label">{$serviceState.text}</span>
      </button>
    </div>
  </header>

  <main class="app-main" bind:this={mainElement}>
    {#key $activeTab}
      {#if $activeTab === 'status'}
        <StatusPage />
      {:else if $activeTab === 'settings'}
        <SettingsPage />
      {:else if $activeTab === 'advanced'}
        <AdvancedPage />
      {:else}
        <MorePage />
      {/if}
    {/key}
  </main>

  <nav class="bottom-nav" aria-label="SMB Server">
    <div class="bottom-nav__inner">
      {#each navItems as item (item.tab)}
        <button
          class="nav-item"
          class:active={$activeTab === item.tab}
          aria-current={$activeTab === item.tab ? 'page' : undefined}
          onclick={() => selectTab(item.tab)}
        >
          <span class="nav-icon" aria-hidden="true">
            <svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor">
              <path d={item.icon} />
            </svg>
          </span>
          <span class="nav-label">{item.label}</span>
        </button>
      {/each}
    </div>
  </nav>

  <Snackbar />
</div>
