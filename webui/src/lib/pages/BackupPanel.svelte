<script lang="ts">
  import { get } from 'svelte/store';
  import { control, getConfig, kvArg } from '../api';
  import { buildConfigBackup, parseConfigBackup } from '../backup';
  import { messages } from '../i18n';
  import { notify } from '../snackbar';
  import { copyText } from '../utils';
  import { flushAllPending, loadConfig } from '../stores/config';
  import { refreshStatus, status } from '../stores/status';
  import type { Config } from '../types';

  const fallbackConfigPath = `${window.__ANDROID_SMB_DATA_DIR__ ?? '/data/adb/android-smb-server'}/config.conf`;

  let busy = $state(false);
  let importOpen = $state(false);
  let importText = $state('');
  let importError = $state('');

  function errorMessage(error: unknown): string {
    return error instanceof Error ? error.message : String(error);
  }

  async function exportBackup() {
    if (busy) return;
    busy = true;
    try {
      await flushAllPending();
      const raw = await getConfig();
      const text = buildConfigBackup(raw);
      const ok = await copyText(text);
      notify(ok ? $messages.backupCopied : $messages.operationFailed, ok ? 'ok' : 'warn');
    } catch (error) {
      notify(`${$messages.operationFailed}: ${errorMessage(error)}`, 'error', 5000);
    } finally {
      busy = false;
    }
  }

  function openImport() {
    if (busy) return;
    importText = '';
    importError = '';
    importOpen = true;
  }

  async function readClipboard() {
    try {
      if (!navigator.clipboard?.readText) throw new Error('clipboard unavailable');
      importText = await navigator.clipboard.readText();
      importError = '';
    } catch {
      importError = $messages.clipboardReadFailed;
    }
  }

  async function restoreBackup() {
    if (busy) return;
    let config: Config;
    try {
      config = parseConfigBackup(importText);
    } catch (error) {
      importError = errorMessage(error);
      return;
    }
    const currentStatus = get(status);
    if (config.AUTH_MODE === 'user' && !currentStatus?.passwordSet) {
      importError = $messages.backupPasswordRequired;
      return;
    }
    busy = true;
    importError = '';
    try {
      await flushAllPending();
      const args = Object.entries(config).map(([key, value]) => kvArg(key, value));
      const command = currentStatus?.running ? 'save_restart' : 'set_config';
      const result = await control([command, ...args]);
      if (result.code !== 0) {
        throw new Error(result.err || result.out || $messages.operationFailed);
      }
      if ((result.out || '').includes('AUTH_PASSWORD_REQUIRED')) {
        throw new Error($messages.backupPasswordRequired);
      }
      await loadConfig(true);
      await refreshStatus();
      importOpen = false;
      importText = '';
      notify($messages.backupRestored, 'ok', 5000);
    } catch (error) {
      importError = errorMessage(error);
      notify(`${$messages.operationFailed}: ${importError}`, 'error', 5000);
    } finally {
      busy = false;
    }
  }

  async function copyConfigPath() {
    const path = get(status)?.configPath || fallbackConfigPath;
    const ok = await copyText(path);
    notify(ok ? $messages.copied : $messages.operationFailed, ok ? 'ok' : 'warn');
  }
</script>

<section class="maintenance-section">
  <h4 class="subsection-heading">{$messages.backupTitle}</h4>
  <div class="page-stack">
    <div>
      <div class="action-grid">
        <button class="btn btn-tonal btn-small" disabled={busy} onclick={exportBackup}>
          {$messages.backupExport}
        </button>
        <button class="btn btn-tonal btn-small" disabled={busy} onclick={openImport}>
          {$messages.backupImport}
        </button>
      </div>
      <div class="field-hint">{$messages.backupExportHint}</div>
    </div>
    <div>
      <div class="field-hint">{$messages.backupFileHint}</div>
      <div class="field-hint mono">{$status?.configPath || fallbackConfigPath}</div>
      <button class="btn btn-small btn-text" onclick={copyConfigPath}>
        {$messages.copyPath}
      </button>
    </div>
  </div>
</section>

{#if importOpen}
  <div
    class="dialog-overlay"
    role="presentation"
    onclick={(event) => { if (event.target === event.currentTarget) importOpen = false; }}
  >
    <div class="dialog dialog-scroll" role="dialog" aria-modal="true" aria-label={$messages.backupImport}>
      <h3 class="dialog-title">{$messages.backupImport}</h3>
      <p class="dialog-body">{$messages.backupImportHint}</p>
      <textarea
        class="input textarea"
        rows="10"
        placeholder={$messages.backupPlaceholder}
        bind:value={importText}
        oninput={() => { importError = ''; }}
      ></textarea>
      {#if importError}
        <div class="banner banner-error" style="margin-top: 12px;">{importError}</div>
      {/if}
      <div class="dialog-actions">
        <button class="btn btn-small btn-text" disabled={busy} onclick={readClipboard}>
          {$messages.readClipboard}
        </button>
        <button class="btn btn-small btn-primary" disabled={busy || !importText.trim()} onclick={restoreBackup}>
          {$messages.backupRestore}
        </button>
        <button class="btn btn-small btn-tonal" onclick={() => { importOpen = false; }}>
          {$messages.cancel}
        </button>
      </div>
    </div>
  </div>
{/if}
