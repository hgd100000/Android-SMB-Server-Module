<script lang="ts">
  import BackupPanel from './BackupPanel.svelte';
  import { getLogText, getSmbConfText, getStatusText } from '../api';
  import { messages } from '../i18n';
  import { notify } from '../snackbar';
  import { serviceState } from '../serviceState';
  import { action, refreshModuleCard, runServiceAction } from '../stores/actions';
  import { refreshStatus, status } from '../stores/status';
  import { copyText } from '../utils';

  type OutputKind = 'log' | 'config' | 'diagnostics';

  let outputOpen = $state(false);
  let outputKind = $state<OutputKind | null>(null);
  let outputTitle = $state('');
  let outputText = $state('');
  let outputLoading = $state<OutputKind | null>(null);
  let forceConfirmOpen = $state(false);
  let runtimeOpen = $state(false);

  let busy = $derived($action !== null || outputLoading !== null);
  let runtimeListenScope = $derived($status?.bindInterfaces === '1'
    ? $messages.listenTrusted
    : $messages.listenAll);
  let runtimeInterfaces = $derived(($status?.interfaceDetails ?? [])
    .filter(item => item.included !== false)
    .map(item => `${item.name} · ${item.address}`));
  let runtimeNetworkWatch = $derived($status?.networkWatchMode === 'rust-rtnetlink-inotify-pidfd'
    ? 'rtnetlink + inotify + pidfd'
    : ($status?.networkWatchMode || '-'));
  let runtimeShares = $derived($status?.shares ?? []);
  let runtimePrimaryAddress = $derived(
    runtimeShares.find(share => share.enabled !== '0' && share.addresses)?.addresses || '-'
  );
  let runtimeShareTotal = $derived($status?.shareCount ?? runtimeShares.length);
  let runtimeShareActive = $derived($status?.activeShareCount
    ?? runtimeShares.filter(share => share.enabled !== '0').length);
  let runtimeAuth = $derived($status?.authMode === 'user' ? $messages.authUserValue : $messages.authGuest);

  async function showOutput(kind: OutputKind) {
    if (outputLoading) return;
    outputLoading = kind;
    try {
      const text = kind === 'log'
        ? await getLogText()
        : kind === 'config'
          ? await getSmbConfText()
          : await getStatusText();
      outputKind = kind;
      outputTitle = kind === 'log'
        ? $messages.logModeModule
        : kind === 'config'
          ? $messages.logModeConfig
          : $messages.diagnostics;
      outputText = text;
      outputOpen = true;
    } catch (error) {
      notify(`${$messages.operationFailed}: ${error instanceof Error ? error.message : String(error)}`, 'error', 5000);
    } finally {
      outputLoading = null;
    }
  }

  function openRuntime() {
    if (busy || !$status) return;
    runtimeOpen = true;
    void refreshStatus();
  }

  async function copyOutput() {
    if (!outputText) return;
    const ok = await copyText(outputText);
    notify(ok ? $messages.copied : $messages.operationFailed, ok ? 'ok' : 'warn');
  }

  async function confirmForceStop() {
    forceConfirmOpen = false;
    await runServiceAction('stop', 'stopping');
  }
</script>

<section class="card">
  <h3 class="section-heading">{$messages.maintenanceCenter}</h3>
  <div class="page-stack">
    <div class="maintenance-section">
      <div class="section-heading-row">
        <h4 class="subsection-heading">{$messages.logsAndStatus}</h4>
        <button class="btn btn-small btn-text" disabled={busy} onclick={() => refreshModuleCard()}>
          {#if $action === 'refresh'}<span class="spinner"></span>{/if}
          {$messages.refreshCard}
        </button>
      </div>
      <div class="action-grid maintenance-status-grid">
        <button
          class="btn btn-tonal btn-small"
          disabled={busy || !$status}
          onclick={openRuntime}
        >
          {$messages.runningStatus}
        </button>
        <button
          class="btn btn-tonal btn-small"
          disabled={busy}
          onclick={() => showOutput('log')}
        >
          {#if outputLoading === 'log'}<span class="spinner"></span>{/if}
          {$messages.logModeModule}
        </button>
        <button
          class="btn btn-tonal btn-small"
          disabled={busy}
          onclick={() => showOutput('config')}
        >
          {#if outputLoading === 'config'}<span class="spinner"></span>{/if}
          {$messages.logModeConfig}
        </button>
        <button
          class="btn btn-tonal btn-small"
          disabled={busy}
          onclick={() => showOutput('diagnostics')}
        >
          {#if outputLoading === 'diagnostics'}<span class="spinner"></span>{/if}
          {$messages.diagnostics}
        </button>
      </div>
      <div class="field-hint">{$messages.logsAndStatusHint}</div>
    </div>

    <BackupPanel />

    <div class="maintenance-section">
      <h4 class="subsection-heading">{$messages.serviceControl}</h4>
      <button class="btn btn-danger" disabled={busy} onclick={() => { forceConfirmOpen = true; }}>
        {$messages.forceStop}
      </button>
      <div class="field-hint">{$messages.forceStopDesc}</div>
    </div>
  </div>
</section>

{#if outputOpen}
  <div class="dialog-overlay" role="presentation" onclick={(event) => {
    if (event.target === event.currentTarget) outputOpen = false;
  }}>
    <div class="dialog dialog-with-pre" role="dialog" aria-modal="true" aria-label={outputTitle}>
      <h3 class="dialog-title">{outputTitle}</h3>
      {#if outputKind === 'diagnostics'}
        <p class="dialog-body">{$messages.diagnosticsJsonHint}</p>
      {/if}
      <pre class="dialog-pre">{outputText || $messages.noLog}</pre>
      <div class="dialog-actions">
        <button class="btn btn-small btn-text" disabled={!outputText} onclick={copyOutput}>
          {outputKind === 'diagnostics' ? $messages.copyFullJson : $messages.copy}
        </button>
        <button class="btn btn-small btn-tonal" onclick={() => { outputOpen = false; }}>{$messages.close}</button>
      </div>
    </div>
  </div>
{/if}

{#if forceConfirmOpen}
  <div class="dialog-overlay" role="presentation">
    <div class="dialog" role="alertdialog" aria-modal="true" aria-label={$messages.forceStop}>
      <h3 class="dialog-title">{$messages.forceStop}</h3>
      <p class="dialog-body">{$messages.forceStopConfirm}</p>
      <div class="dialog-actions">
        <button class="btn btn-small btn-text" onclick={() => { forceConfirmOpen = false; }}>{$messages.cancel}</button>
        <button class="btn btn-small btn-danger" onclick={confirmForceStop}>{$messages.confirm}</button>
      </div>
    </div>
  </div>
{/if}

{#if runtimeOpen}
  <div
    class="dialog-overlay"
    role="presentation"
    onclick={(event) => { if (event.target === event.currentTarget) runtimeOpen = false; }}
  >
    <div class="dialog dialog-runtime" role="dialog" aria-modal="true" aria-label={$messages.runningStatus}>
      <div class="runtime-dialog-header">
        <div class="runtime-dialog-heading">
          <h3 class="dialog-title">{$messages.runningStatus}</h3>
          <p class="field-hint runtime-hint">{$messages.runtimeHint}</p>
        </div>
        <span class="state-chip tone-{$serviceState.tone} runtime-state">
          <span class="state-dot"></span>{$serviceState.text}
        </span>
      </div>
      <div class="runtime-dialog-body">
        <section class="runtime-group">
          <h4 class="runtime-group-title">{$messages.runtimeOverview}</h4>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.serviceAddressLabel}</span></div>
            <span class="row-value mono">{runtimePrimaryAddress}</span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.port}</span></div>
            <span class="row-value mono">{$status?.port || '-'}</span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.protocol}</span></div>
            <span class="row-value mono">{$status?.minProtocol || '-'} – {$status?.maxProtocol || '-'}</span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.listenScope}</span></div>
            <span class="row-value">{runtimeListenScope}</span>
          </div>
        </section>

        <section class="runtime-group">
          <h4 class="runtime-group-title">{$messages.runtimeNetwork}</h4>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.interfaceList}</span></div>
            <span class="row-value mono diagnostics-interface-list">
              {#if runtimeInterfaces.length}
                {#each runtimeInterfaces as line (line)}
                  <span class="diagnostics-interface-line">{line}</span>
                {/each}
              {:else}
                <span>-</span>
              {/if}
            </span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.networkWatchLabel}</span></div>
            <span class="row-value mono">{$status?.networkWatchMode ? runtimeNetworkWatch : '-'}</span>
          </div>
        </section>

        <section class="runtime-group">
          <h4 class="runtime-group-title">{$messages.runtimeSharing}</h4>
          <div class="row runtime-share-row">
            <div class="row-copy"><span class="row-title">{$messages.shareLabel}</span></div>
            <div class="row-value runtime-share-value">
              <span>{$messages.sharesEnabled} {runtimeShareActive}/{runtimeShareTotal}</span>
              {#if runtimeShares.length}
                {#each runtimeShares as share, index (index)}
                  <div class="runtime-share-item">
                    <span class="runtime-share-name mono">{share.name || '-'}</span>
                    <span class="runtime-share-state">
                      {share.enabled === '0' ? $messages.shareDisabled : $messages.shareEnabled} · {share.readOnly === '1' ? $messages.readOnlyValue : $messages.readWrite}
                    </span>
                  </div>
                {/each}
              {/if}
            </div>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.auth}</span></div>
            <span class="row-value">{$status ? runtimeAuth : '-'}</span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.usernameShort}</span></div>
            <span class="row-value mono">{$status?.smbUsername || '-'}</span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.passwordStatusLabel}</span></div>
            <span class="row-value">
              {$status?.passwordSet ? $messages.passwordSet : $messages.passwordNotSet}
            </span>
          </div>
        </section>

        <section class="runtime-group">
          <h4 class="runtime-group-title">{$messages.runtimeDiscovery}</h4>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.wsdLabel}</span></div>
            <span class="row-value">
              {$status?.wsdEnabled === false ? $messages.shareDisabled : $status?.wsdRunning ? $messages.running : $messages.stopped}
            </span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.wsdInterfacesLabel}</span></div>
            <span class="row-value mono">{$status?.wsdInterfaces?.length ? $status.wsdInterfaces.join(' ') : '-'}</span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.wsdLockLabel}</span></div>
            <span class="row-value">
              {$status?.wsdLockRunning ? $messages.running : $messages.stopped}
            </span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.netbiosLabel}</span></div>
            <span class="row-value">
              {$status?.netbiosEnabled === false ? $messages.shareDisabled : $status?.netbiosRunning ? $messages.running : $messages.stopped}
            </span>
          </div>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.netbiosName}</span></div>
            <span class="row-value mono">{$status?.netbiosName || '-'}</span>
          </div>
        </section>

        <section class="runtime-group">
          <h4 class="runtime-group-title">{$messages.runtimeConfig}</h4>
          <div class="row">
            <div class="row-copy"><span class="row-title">{$messages.configFileLabel}</span></div>
            <span class="row-value mono">{$status?.configPath || '-'}</span>
          </div>
        </section>
      </div>
      <div class="dialog-actions">
        <button class="btn btn-small btn-tonal" onclick={() => { runtimeOpen = false; }}>{$messages.close}</button>
      </div>
    </div>
  </div>
{/if}
