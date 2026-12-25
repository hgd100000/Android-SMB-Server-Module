<script lang="ts">
  import { action, runServiceAction } from '../stores/actions';
  import { refreshStatus, status, statusError, statusLoading } from '../stores/status';
  import { messages } from '../i18n';
  import { serviceState } from '../serviceState';
  import { copyText, friendlyError } from '../utils';
  import { notify } from '../snackbar';
  import VisibilityToggle from '../components/VisibilityToggle.svelte';
  import RefreshButton from '../components/RefreshButton.svelte';
  import InterfaceList from '../components/InterfaceList.svelte';
  import { activeTab } from '../stores/ui';
  import type { ShareStatus, Status } from '../types';

  let privacyVisible = $state(false);
  let refreshingInterfaces = $state(false);
  let copyTarget = $state<{
    name: string;
    smb: string[];
    windows: string[];
    deviceSmb: string;
    deviceWindows: string;
  } | null>(null);

  let current = $derived($status);
  let busy = $derived($action !== null);
  let active = $derived(!!current && (current.running || current.waitingNetwork || current.waitingStorage));
  let shareList = $derived(shareListFrom(current));
  let activeShareCount = $derived(current?.activeShareCount
    ?? shareList.filter(share => share.enabled !== '0').length);
  let shareCount = $derived(current?.shareCount ?? shareList.length);
  let interfaceItems = $derived((current?.interfaceDetails ?? []).filter(item => item.included !== false));
  let interfaceEntries = $derived(interfaceItems.map(item => ({
    name: item.name,
    detail: privacyVisible ? item.address : maskIps(item.address),
  })));
  let authText = $derived(current
    ? (current.authMode === 'user' ? $messages.authUserValue : $messages.authGuest)
    : '');
  let listenScopeText = $derived(current
    ? (current.bindInterfaces === '1' ? $messages.listenTrusted : $messages.listenAll)
    : '-');

  function shareListFrom(value: Status | null): ShareStatus[] {
    if (!value) return [];
    if (Array.isArray(value.shares) && value.shares.length) return value.shares;
    return [{
      name: value.shareName ?? '',
      path: value.sharePath ?? '',
      readOnly: value.readOnly ?? '0',
      enabled: '1',
      addresses: value.addresses ?? '',
    }];
  }

  function toWindowsPath(smb: string): string {
    const match = smb.trim().match(/^smb:\/\/([^/]+)\/(.*)$/i);
    if (!match) return '';
    const host = match[1];
    const share = match[2].replace(/\/+$/, '').replace(/\//g, '\\');
    return share ? `\\\\${host}\\${share}` : '';
  }

  function maskIps(value: string): string {
    return value.replace(/\b\d{1,3}(?:\.\d{1,3}){3}\b/g, '••••••••');
  }

  async function copyValue(value: string) {
    if (!value) return;
    const ok = await copyText(value);
    notify(ok ? $messages.copied : $messages.operationFailed, ok ? 'ok' : 'warn');
  }

  async function refreshInterfaceList() {
    refreshingInterfaces = true;
    try {
      await refreshStatus();
    } finally {
      refreshingInterfaces = false;
    }
  }

  function openCopyFor(share: ShareStatus) {
    const smb = (share.addresses ?? '').split(/\s+/).filter(Boolean);
    if (!smb.length) return;
    const netbiosName = String($status?.netbiosName ?? '').trim();
    const sharePath = smb[0].replace(/^smb:\/\/[^/]+\//i, '');
    const deviceSmb = netbiosName && sharePath ? `smb://${netbiosName}/${sharePath}` : '';
    copyTarget = {
      name: share.name || $messages.shareLabel,
      smb,
      windows: smb.map(toWindowsPath).filter(Boolean),
      deviceSmb,
      deviceWindows: deviceSmb ? toWindowsPath(deviceSmb) : '',
    };
  }

</script>

{#if $statusLoading && !$status}
  <div class="page page-loading">
    <div class="skeleton">
      <div class="skeleton-block"></div>
      <div class="skeleton-line medium"></div>
      <div class="skeleton-line short"></div>
      <div class="skeleton-block"></div>
    </div>
  </div>
{:else if $statusError && !$status}
  <div class="page page-stack">
    <div class="banner banner-error">
      <div class="banner-copy">
        <span class="banner-title">{$messages.statusLoadFail}</span>
        <span>{friendlyError($statusError, $messages)}</span>
      </div>
      <button class="btn btn-small btn-text" onclick={() => refreshStatus()}>{$messages.retry}</button>
    </div>
  </div>
{:else if $status}
  <div class="page page-stack">
    {#if $statusError}
      <div class="banner banner-error">
        <div class="banner-copy">
          <span class="banner-title">{$messages.statusLoadFail}</span>
          <span>{friendlyError($statusError, $messages)}</span>
        </div>
        <button class="btn btn-small btn-text" onclick={() => refreshStatus()}>{$messages.retry}</button>
      </div>
    {/if}
    {#if $status.authMode === 'user' && !$status.passwordSet}
      <div class="banner banner-warn">
        <div class="banner-copy">
          <span>{$messages.passwordRequiredWarning}</span>
        </div>
        <button class="btn btn-small btn-text" onclick={() => activeTab.set('settings')}>
          {$messages.goSettings}
        </button>
      </div>
    {/if}

    <section class="hero-card">
      <div class="hero-top">
        <div class="hero-copy">
          <span class="hero-dot tone-{$serviceState.tone}"></span>
          <div>
            <h2 class="hero-title">{$serviceState.text}</h2>
            {#if $status.waitingNetwork || $status.waitingStorage || !$status.running}
              <div class="hero-sub">
                {#if $status.waitingNetwork && $status.waitingStorage}
                  {$messages.waitingNetworkAndStorage}
                {:else if $status.waitingNetwork}
                  {$messages.waitingNetwork}
                {:else if $status.waitingStorage}
                  {$messages.waitingStorage}
                {:else}
                  {$messages.stopped}
                {/if}
              </div>
            {/if}
          </div>
        </div>
      </div>
      <div class="action-row">
        <button
          class="btn btn-primary"
          disabled={busy || !$status || active}
          onclick={() => runServiceAction('start', 'starting')}
        >
          {#if $action === 'start'}<span class="spinner"></span>{/if}
          {$messages.btnStart}
        </button>
        <button
          class="btn btn-danger"
          disabled={busy || !$status}
          onclick={() => runServiceAction('stop', 'stopping')}
        >
          {#if $action === 'stop'}<span class="spinner"></span>{/if}
          {$messages.btnStop}
        </button>
        <button
          class="btn btn-tonal"
          disabled={busy || !$status || !active}
          onclick={() => runServiceAction('restart', 'restarting')}
        >
          {#if $action === 'restart'}<span class="spinner"></span>{/if}
          {$messages.btnRestart}
        </button>
      </div>
    </section>

    <div class="page-grid">
      <section class="card full-span">
        <div class="section-heading-row">
          <h3 class="section-heading">{$messages.statusTitle}</h3>
          <div class="section-heading-actions">
            <VisibilityToggle
              visible={privacyVisible}
              showLabel={$messages.showPrivacy}
              hideLabel={$messages.hidePrivacy}
              onchange={(value) => { privacyVisible = value; }}
            />
            <RefreshButton
              label={$messages.refreshInterfaceList}
              busy={refreshingInterfaces}
              onactivate={refreshInterfaceList}
            />
          </div>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.shareLabel}</span></div>
          <span class="row-value inline-value">
            <span>{$messages.sharesEnabled} {activeShareCount}/{shareCount}</span>
          </span>
        </div>
        <div class="share-status-list">
          {#each shareList as share, index (index)}
            <div class="share-status-item">
              <div class="share-status-head">
                <div class="share-status-main">
                  <div class="share-status-name">{share.name || '-'}</div>
                  <div class="share-status-path-row">
                    <span class="share-status-path mono">{share.path || '-'}</span>
                  </div>
                </div>
                <div class="share-status-badges">
                  <span class="badge {share.enabled === '0' ? 'warn' : 'ok'}">
                    {share.enabled === '0' ? $messages.shareDisabled : $messages.shareEnabled}
                  </span>
                  <span class="badge">
                    {share.readOnly === '1' ? $messages.readOnlyValue : $messages.readWrite}
                  </span>
                </div>
              </div>
              {#if share.enabled !== '0' && share.addresses}
                <div class="share-status-actions">
                  <button
                    class="btn btn-small btn-text"
                    onclick={() => openCopyFor(share)}
                  >{$messages.copyAddress}</button>
                </div>
              {/if}
            </div>
          {/each}
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.auth}</span></div>
          <span class="row-value inline-value">
            <span>{authText}</span>
            {#if $status.authMode === 'user' && $status.smbUsername}
              <span class="username-pill">
                <span class="muted-inline">{$messages.usernameShort}</span>
                <span class="mono">{$status.smbUsername ? (privacyVisible ? $status.smbUsername : '••••••••') : ''}</span>
              </span>
            {/if}
          </span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.listenScope}</span></div>
          <span class="row-value">{listenScopeText}</span>
        </div>
        <div class="row interface-status-row">
          <div class="row-copy"><span class="row-title">{$messages.interfaceList}</span></div>
          <div class="row-value interface-status-value">
            {#if interfaceEntries.length}
              <InterfaceList entries={interfaceEntries} align="end" />
            {:else}
              <span class="field-hint">{$messages.currentNetworkEmpty}</span>
            {/if}
          </div>
        </div>
      </section>
    </div>
  </div>
{/if}

{#if copyTarget && $status}
  <div
    class="dialog-overlay"
    role="presentation"
    onclick={(event) => { if (event.target === event.currentTarget) copyTarget = null; }}
  >
    <div class="dialog copy-dialog" role="dialog" aria-modal="true" aria-label={$messages.copyAddress}>
      <div class="copy-dialog-head">
        <h3 class="dialog-title">{$messages.copyAddress}</h3>
        <p class="field-hint" style="margin: -4px 0 10px;">{$messages.shareLabel}: {copyTarget.name}</p>
      </div>
      <div class="copy-dialog-body">
        <div class="copy-options">
          {#if copyTarget.deviceSmb}
            <div class="copy-option-group-title">{$messages.deviceNameAccess}</div>
            <div class="copy-option">
              <div class="copy-option-copy">
                <span class="field-label">{$messages.smbAddress}</span>
                <div class="copy-option-value mono">{copyTarget.deviceSmb}</div>
              </div>
              <button
                class="btn btn-small btn-tonal"
                onclick={() => copyValue(copyTarget?.deviceSmb ?? '')}
              >{$messages.copy}</button>
            </div>
            {#if copyTarget.deviceWindows}
              <div class="copy-option">
                <div class="copy-option-copy">
                  <span class="field-label">{$messages.windowsPath}</span>
                  <div class="copy-option-value mono">{copyTarget.deviceWindows}</div>
                </div>
                <button
                  class="btn btn-small btn-tonal"
                  onclick={() => copyValue(copyTarget?.deviceWindows ?? '')}
                >{$messages.copy}</button>
              </div>
            {/if}
          {/if}
          <div class="copy-option-group-title">{$messages.ipAccess}</div>
          {#each copyTarget.smb as address}
            <div class="copy-option">
              <div class="copy-option-copy">
                <span class="field-label">{$messages.smbAddress}</span>
                <div class="copy-option-value mono">{address}</div>
              </div>
              <button
                class="btn btn-small btn-tonal"
                onclick={() => copyValue(address)}
              >{$messages.copy}</button>
            </div>
          {/each}
          {#each copyTarget.windows as path}
            <div class="copy-option">
              <div class="copy-option-copy">
                <span class="field-label">{$messages.windowsPath}</span>
                <div class="copy-option-value mono">{path}</div>
              </div>
              <button
                class="btn btn-small btn-tonal"
                onclick={() => copyValue(path)}
              >{$messages.copy}</button>
            </div>
          {/each}
        </div>
      </div>
      <div class="dialog-actions copy-dialog-actions">
        <button class="btn btn-small btn-tonal" onclick={() => { copyTarget = null; }}>
          {$messages.close}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .copy-dialog {
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - 40px);
    overflow: hidden;
    padding: 0;
  }

  .copy-dialog-head {
    flex: 0 0 auto;
    padding: 18px 18px 4px;
  }

  .copy-dialog-body {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    padding: 0 18px;
    overscroll-behavior: contain;
    -webkit-overflow-scrolling: touch;
  }

  .copy-dialog-actions {
    flex: 0 0 auto;
    padding: 12px 18px 18px;
    border-top: 1px solid var(--outline-soft);
    background: var(--surface);
  }

  .interface-status-row {
    align-items: flex-start;
  }

  .interface-status-row .row-copy {
    flex: 0 0 auto;
  }

  .interface-status-row .row-title {
    white-space: nowrap;
  }

  .interface-status-value {
    flex: 1 1 0;
    min-width: 0;
    text-align: right;
  }

  .copy-option-group-title {
    margin: 8px 0 0;
    color: var(--on-surface-2);
    font-size: 13px;
    font-weight: 600;
  }

  .copy-option-group-title:first-child {
    margin-top: 0;
  }
</style>
