<script lang="ts">
  import { action, runServiceAction } from '../stores/actions';
  import { refreshStatus, status, statusError, statusLoading } from '../stores/status';
  import { messages } from '../i18n';
  import { serviceState } from '../serviceState';
  import { copyText, friendlyError } from '../utils';
  import { notify } from '../snackbar';
  import VisibilityToggle from '../components/VisibilityToggle.svelte';
  import { activeTab } from '../stores/ui';
  import type { ShareStatus, Status } from '../types';

  let usernameVisible = false;
  let ipVisible = false;
  let copyTarget: { name: string; smb: string[]; windows: string[] } | null = null;

  $: current = $status;
  $: busy = $action !== null;
  $: active = !!current && (current.running || current.waitingNetwork || current.waitingStorage);
  $: shareList = shareListFrom(current);
  $: primaryShare = shareList.find(share => share.enabled !== '0' && share.addresses);
  $: primarySmb = primaryAddress(current);
  $: primaryWindows = toWindowsPath(primarySmb);
  $: primarySmbDisplay = primarySmb
    ? (ipVisible ? primarySmb : maskSmbHost(primarySmb))
    : '-';
  $: activeShareCount = current?.activeShareCount
    ?? shareList.filter(share => share.enabled !== '0').length;
  $: shareCount = current?.shareCount ?? shareList.length;
  $: authText = current
    ? (current.authMode === 'user' ? $messages.authUserValue : $messages.authGuest)
    : '';
  $: listenScopeText = current
    ? (current.bindInterfaces === '1' ? $messages.listenTrusted : $messages.listenAll)
    : '-';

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

  function primaryAddress(value: Status | null): string {
    return value?.addresses?.split(/\s+/).find(Boolean) ?? '';
  }

  function toWindowsPath(smb: string): string {
    const match = smb.trim().match(/^smb:\/\/([^/]+)\/(.*)$/i);
    if (!match) return '';
    const host = match[1];
    const share = match[2].replace(/\/+$/, '').replace(/\//g, '\\');
    return share ? `\\\\${host}\\${share}` : '';
  }

  function maskSmbHost(smb: string): string {
    return smb.replace(/^(smb:\/\/)[^/]+/i, '$1••••••••');
  }

  function maskIps(value: string): string {
    return value.replace(/\b\d{1,3}(?:\.\d{1,3}){3}\b/g, '••••••••');
  }

  async function copyValue(value: string) {
    if (!value) return;
    const ok = await copyText(value);
    notify(ok ? $messages.copied : $messages.operationFailed, ok ? 'ok' : 'warn');
  }

  function openCopyFor(share: ShareStatus) {
    const smb = (share.addresses ?? '').split(/\s+/).filter(Boolean);
    if (!smb.length) return;
    copyTarget = {
      name: share.name || $messages.shareLabel,
      smb,
      windows: smb.map(toWindowsPath).filter(Boolean),
    };
  }

  function openPrimaryCopy() {
    if (primaryShare) {
      openCopyFor(primaryShare);
      return;
    }
    if (!primarySmb) return;
    copyTarget = {
      name: $messages.primaryShareAddress,
      smb: [primarySmb],
      windows: primaryWindows ? [primaryWindows] : [],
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
        <h3 class="section-heading">{$messages.statusTitle}</h3>
        <div class="primary-address-block">
          <div class="primary-address-head">
            <span class="field-label">{$messages.primaryShareAddress}</span>
            <div class="primary-address-actions">
              {#if primarySmb}
                <VisibilityToggle
                  visible={ipVisible}
                  showLabel={$messages.showIp}
                  hideLabel={$messages.hideIp}
                  onchange={(value) => { ipVisible = value; }}
                />
                <button
                  class="btn btn-small btn-text"
                  onclick={openPrimaryCopy}
                >{$messages.copyAddress}</button>
              {/if}
            </div>
          </div>
          <div class="primary-address-value mono">{primarySmbDisplay}</div>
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
                    {#if share.enabled !== '0' && share.addresses}
                      <button
                        class="btn btn-small btn-text"
                        onclick={() => openCopyFor(share)}
                      >{$messages.copy}</button>
                    {/if}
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
                <span class="mono">{$status.smbUsername ? (usernameVisible ? $status.smbUsername : '••••••••') : ''}</span>
                <VisibilityToggle
                  visible={usernameVisible}
                  showLabel={$messages.showUsername}
                  hideLabel={$messages.hideUsername}
                  onchange={(value) => { usernameVisible = value; }}
                />
              </span>
            {/if}
          </span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.listenScope}</span></div>
          <span class="row-value">{listenScopeText}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.interfaceList}</span></div>
          <span class="row-value inline-value">
            <span class="mono">{$status.interfaces ? (ipVisible ? $status.interfaces : maskIps($status.interfaces)) : '-'}</span>
            {#if $status.interfaces}
              <VisibilityToggle
                visible={ipVisible}
                showLabel={$messages.showIp}
                hideLabel={$messages.hideIp}
                onchange={(value) => { ipVisible = value; }}
              />
            {/if}
          </span>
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
    <div class="dialog dialog-scroll" role="dialog" aria-modal="true" aria-label={$messages.copyAddress}>
      <h3 class="dialog-title">{$messages.copyAddress}</h3>
      <p class="field-hint" style="margin: -4px 0 10px;">{$messages.shareLabel}: {copyTarget.name}</p>
      <div class="copy-options">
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
      <div class="dialog-actions">
        <button class="btn btn-small btn-tonal" onclick={() => { copyTarget = null; }}>
          {$messages.close}
        </button>
      </div>
    </div>
  </div>
{/if}
