<script lang="ts">
  import { getLogText, getSmbConfText, getStatusText } from '../api';
  import { messages } from '../i18n';
  import { notify } from '../snackbar';
  import { action, refreshModuleCard, runServiceAction } from '../stores/actions';
  import { status } from '../stores/status';
  import { copyText } from '../utils';

  type OutputKind = 'log' | 'status' | 'config';

  let outputOpen = false;
  let outputTitle = '';
  let outputText = '';
  let outputLoading: OutputKind | null = null;
  let forceConfirmOpen = false;
  let diagnosticsOpen = false;

  $: busy = $action !== null || outputLoading !== null;
  $: diagnosticsListenScope = $status?.bindInterfaces === '1'
    ? $messages.listenTrusted
    : $messages.listenAll;
  $: diagnosticsInterfaces = ($status?.interfaceDetails ?? [])
    .filter(item => item.included !== false)
    .map(item => `${item.name} · ${item.address}`);
  $: diagnosticsNetworkWatch = $status?.networkWatchMode === 'rust-rtnetlink-inotify-pidfd'
    ? 'rtnetlink + inotify + pidfd'
    : ($status?.networkWatchMode || '-');

  async function showOutput(kind: OutputKind) {
    if (outputLoading) return;
    outputLoading = kind;
    try {
      const text = kind === 'log'
        ? await getLogText()
        : kind === 'config'
          ? await getSmbConfText()
          : await getStatusText();
      outputTitle = kind === 'log'
        ? $messages.logModeModule
        : kind === 'config'
          ? $messages.logModeConfig
          : $messages.runningStatus;
      outputText = text;
      outputOpen = true;
    } catch (error) {
      notify(`${$messages.operationFailed}: ${error instanceof Error ? error.message : String(error)}`, 'error', 5000);
    } finally {
      outputLoading = null;
    }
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

  async function copyDiagnostics() {
    try {
      const text = await getStatusText();
      const ok = await copyText(text);
      notify(ok ? $messages.copied : $messages.operationFailed, ok ? 'ok' : 'warn');
    } catch (error) {
      notify(`${$messages.operationFailed}: ${error instanceof Error ? error.message : String(error)}`, 'error', 5000);
    }
  }
</script>

<section class="card">
  <h3 class="section-heading">{$messages.maintenanceCenter}</h3>
  <div class="page-stack">
    <div>
      <h4 class="subsection-heading">{$messages.logsAndStatus}</h4>
      <div class="action-grid">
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
          onclick={() => showOutput('status')}
        >
          {#if outputLoading === 'status'}<span class="spinner"></span>{/if}
          {$messages.runningStatus}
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
          disabled={busy || !$status}
          onclick={() => { diagnosticsOpen = true; }}
        >{$messages.diagnostics}</button>
      </div>
      <div class="field-hint">{$messages.logsAndStatusHint}</div>
    </div>
    <div>
      <button class="btn btn-outline" disabled={busy} onclick={() => refreshModuleCard()}>
        {$messages.refreshCard}
      </button>
      <div class="field-hint">{$messages.cacheHint}</div>
    </div>
    <div>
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
    <div class="dialog" role="dialog" aria-modal="true" aria-label={outputTitle}>
      <h3 class="dialog-title">{outputTitle}</h3>
      <pre class="dialog-pre">{outputText || $messages.noLog}</pre>
      <div class="dialog-actions">
        <button class="btn btn-small btn-text" disabled={!outputText} onclick={copyOutput}>{$messages.copy}</button>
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

{#if diagnosticsOpen}
  <div
    class="dialog-overlay"
    role="presentation"
    onclick={(event) => { if (event.target === event.currentTarget) diagnosticsOpen = false; }}
  >
    <div class="dialog dialog-scroll" role="dialog" aria-modal="true" aria-label={$messages.diagnostics}>
      <h3 class="dialog-title">{$messages.diagnostics}</h3>
      <div class="diagnostics-list">
        <div class="row">
          <div class="row-copy"><span class="row-title">PID</span></div>
          <span class="row-value mono">{$status?.pid || '-'}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.sambaVersion}</span></div>
          <span class="row-value mono">{$status?.version || '-'}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.smbctlVersion}</span></div>
          <span class="row-value mono">{$status?.netwatchVersion || '-'}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.protocol}</span></div>
          <span class="row-value mono">{$status?.minProtocol || '-'} – {$status?.maxProtocol || '-'}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.listenScope}</span></div>
          <span class="row-value">{diagnosticsListenScope}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.interfaceList}</span></div>
          <span class="row-value mono diagnostics-interface-list">
            {#if diagnosticsInterfaces.length}
              {#each diagnosticsInterfaces as line (line)}
                <span class="diagnostics-interface-line">{line}</span>
              {/each}
            {:else}
              <span>-</span>
            {/if}
          </span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.networkWatchLabel}</span></div>
          <span class="row-value mono">{diagnosticsNetworkWatch}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.wsdLabel}</span></div>
          <span class="row-value">{$status?.wsdRunning ? $messages.running : $messages.stopped}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.wsdInterfacesLabel}</span></div>
          <span class="row-value mono">{$status?.wsdInterfaces?.length ? $status.wsdInterfaces.join(' ') : '-'}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.netbiosLabel}</span></div>
          <span class="row-value">{$status?.netbiosRunning ? $messages.running : $messages.stopped}</span>
        </div>
        <div class="row">
          <div class="row-copy"><span class="row-title">{$messages.passwordStatusLabel}</span></div>
          <span class="row-value">
            {$status?.passwordSet ? $messages.passwordSet : $messages.passwordNotSet}
          </span>
        </div>
      </div>
      <div class="dialog-actions">
        <button class="btn btn-small btn-text" onclick={copyDiagnostics}>
          {$messages.copyDiagnostics}
        </button>
        <button class="btn btn-small btn-tonal" onclick={() => { diagnosticsOpen = false; }}>
          {$messages.close}
        </button>
      </div>
    </div>
  </div>
{/if}
