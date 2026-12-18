<script lang="ts">
  import { onMount } from 'svelte';
  import packageInfo from '../../../package.json';
  import { messages } from '../i18n';
  import { notify } from '../snackbar';
  import { moduleInfo, moduleInfoError, loadModuleInfo } from '../stores/module';
  import { status } from '../stores/status';
  import { copyText, friendlyError } from '../utils';

  const projectUrl = 'https://github.com/hgd100000/Android-SMB-Server-Module';

  onMount(() => {
    void loadModuleInfo();
  });

  async function openProject() {
    const downloadBridge = window.ksu_download;
    if (downloadBridge && typeof downloadBridge.openExternal === 'function') {
      try {
        downloadBridge.openExternal(projectUrl);
        return;
      } catch {
        // Fall through to clipboard when the host bridge cannot open a browser.
      }
    }
    const ok = await copyText(projectUrl);
    notify(ok ? $messages.linkCopied : $messages.operationFailed, ok ? 'ok' : 'warn');
  }
</script>

<section class="card">
  <h3 class="section-heading">{$messages.aboutCenter}</h3>
  <p class="section-hint">{$messages.aboutDesc}</p>
  {#if $moduleInfoError}
    <div class="banner banner-warn">
      <div class="banner-copy">{$messages.moduleInfo}: {friendlyError($moduleInfoError, $messages)}</div>
    </div>
  {/if}
  <div class="about-list">
    <div class="about-row">
      <span>{$messages.moduleVersion}</span>
      <span class="about-value mono">{$moduleInfo?.version ?? '-'}</span>
    </div>
    <div class="about-row">
      <span>{$messages.versionCode}</span>
      <span class="about-value mono">{$moduleInfo?.versionCode ?? '-'}</span>
    </div>
    <div class="about-row">
      <span>{$messages.sambaVersion}</span>
      <span class="about-value mono">{$status?.version ?? '-'}</span>
    </div>
    <div class="about-row">
      <span>{$messages.rustVersion}</span>
      <span class="about-value mono">{$status?.netwatchVersion ?? '-'}</span>
    </div>
    <div class="about-row">
      <span>{$messages.webuiVersion}</span>
      <span class="about-value mono">{packageInfo.version}</span>
    </div>
    <div class="about-row">
      <span>{$messages.project}</span>
      <button
        class="about-value link-button"
        title={$messages.openProject}
        onclick={openProject}
      >GitHub</button>
    </div>
    <div class="about-row">
      <span>{$messages.license}</span>
      <span class="about-value">GPL-3.0</span>
    </div>
  </div>
</section>
