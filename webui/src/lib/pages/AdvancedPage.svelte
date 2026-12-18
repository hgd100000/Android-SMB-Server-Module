<script lang="ts">
  import { onMount } from 'svelte';
  import SwitchRow from '../components/SwitchRow.svelte';
  import { messages } from '../i18n';
  import { friendlyError } from '../utils';
  import { status } from '../stores/status';
  import {
    applyState,
    config,
    configError,
    configLoading,
    loadConfig,
    queueField,
    setFieldAndQueue,
    setFieldValue,
  } from '../stores/config';

  const protocols = [
    'SMB2_02', 'SMB2_10', 'SMB3', 'SMB3_00', 'SMB3_02', 'SMB3_10', 'SMB3_11',
  ];
  const maxProtocols = [...protocols].reverse();

  let helpOpen = false;

  $: current = $config;

  onMount(() => {
    void loadConfig();
  });

  function onTextInput(key: string, event: Event) {
    setFieldValue(key, (event.currentTarget as HTMLInputElement).value);
  }

  function onTextChange(key: string) {
    queueField(key, 300);
  }

  function onTextKeydown(key: string, event: KeyboardEvent) {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    queueField(key, 0);
    (event.currentTarget as HTMLInputElement).blur();
  }

  function onSwitch(key: string, value: boolean) {
    setFieldAndQueue(key, value ? '1' : '0', 500);
  }

  function onSelect(key: string, event: Event) {
    setFieldAndQueue(key, (event.currentTarget as HTMLSelectElement).value, 500);
  }
</script>

{#if $configLoading && !$config}
  <div class="page page-loading">
    <div class="skeleton">
      <div class="skeleton-block"></div>
      <div class="skeleton-line medium"></div>
      <div class="skeleton-line short"></div>
      <div class="skeleton-block"></div>
    </div>
  </div>
{:else if $configError && !$config}
  <div class="page page-stack">
    <div class="banner banner-error">
      <div class="banner-copy">
        <span class="banner-title">{$messages.configLoadFail}</span>
        <span>{friendlyError($configError, $messages)}</span>
      </div>
      <button class="btn btn-small btn-text" onclick={() => loadConfig(true)}>{$messages.retry}</button>
    </div>
  </div>
{:else if $config}
  <div class="page page-stack">
    {#if $configError}
      <div class="banner banner-error">
        <div class="banner-copy">
          <span class="banner-title">{$messages.configLoadFail}</span>
          <span>{friendlyError($configError, $messages)}</span>
        </div>
        <button class="btn btn-small btn-text" onclick={() => loadConfig(true)}>{$messages.retry}</button>
      </div>
    {/if}
    {#if $status?.running}
      <p class="page-note">{$messages.advancedHint}</p>
    {/if}
    {#if $applyState.text}
      <div class="banner banner-{$applyState.type}" aria-live="polite">{$applyState.text}</div>
    {/if}

    <div class="page-grid">
      <section class="card">
        <h3 class="section-heading">{$messages.protocolPort}</h3>
        <label class="field">
          <span class="field-label">{$messages.minProtocol}</span>
          <select
            class="select"
            value={$config.MIN_PROTOCOL}
            onchange={(event) => onSelect('MIN_PROTOCOL', event)}
          >
            {#each protocols as protocol}
              <option value={protocol}>{protocol}</option>
            {/each}
          </select>
        </label>
        <label class="field">
          <span class="field-label">{$messages.maxProtocol}</span>
          <select
            class="select"
            value={$config.MAX_PROTOCOL}
            onchange={(event) => onSelect('MAX_PROTOCOL', event)}
          >
            {#each maxProtocols as protocol}
              <option value={protocol}>{protocol}</option>
            {/each}
          </select>
        </label>
        <label class="field">
          <span class="field-label">{$messages.port}</span>
          <input
            class="input"
            value={$config.PORT ?? ''}
            inputmode="numeric"
            placeholder="445"
            oninput={(event) => onTextInput('PORT', event)}
            onchange={() => onTextChange('PORT')}
            onkeydown={(event) => onTextKeydown('PORT', event)}
          />
        </label>
        <div class="small muted">{$messages.protocolHint}</div>
      </section>

      <section class="card full-span">
        <h3 class="section-heading">{$messages.networkDiscovery}</h3>
        <div class="two-col">
          <label class="field">
            <span class="field-label">{$messages.netbiosName}</span>
            <input
              class="input"
              value={$config.NETBIOS_NAME ?? ''}
              placeholder="ANDROIDSMB"
              oninput={(event) => onTextInput('NETBIOS_NAME', event)}
              onchange={() => onTextChange('NETBIOS_NAME')}
              onkeydown={(event) => onTextKeydown('NETBIOS_NAME', event)}
            />
          </label>
          <label class="field">
            <span class="field-label">{$messages.workgroup}</span>
            <input
              class="input"
              value={$config.WORKGROUP ?? ''}
              placeholder="WORKGROUP"
              oninput={(event) => onTextInput('WORKGROUP', event)}
              onchange={() => onTextChange('WORKGROUP')}
              onkeydown={(event) => onTextKeydown('WORKGROUP', event)}
            />
          </label>
        </div>
        <SwitchRow
          label={$messages.wsdDiscovery}
          description={$messages.wsdDiscoveryDesc}
          checked={$config.WSD_ENABLED === '1'}
          onchange={(value) => onSwitch('WSD_ENABLED', value)}
        />
        <SwitchRow
          label={$messages.netbiosEnabled}
          description={$messages.netbiosEnabledDesc}
          checked={$config.NETBIOS_ENABLED === '1'}
          onchange={(value) => onSwitch('NETBIOS_ENABLED', value)}
        />
        <SwitchRow
          label={$messages.deviceNameSync}
          description={$messages.deviceNameSyncDesc}
          checked={$config.DEVICE_NAME_SYNC === '1'}
          onchange={(value) => onSwitch('DEVICE_NAME_SYNC', value)}
        />
      </section>

      <section class="card full-span">
        <div class="section-heading-row">
          <h3 class="section-heading">{$messages.networkInterfaces}</h3>
          <button
            type="button"
            class="icon-btn"
            aria-label={$messages.interfaceHelpButton}
            title={$messages.interfaceHelpButton}
            onclick={() => { helpOpen = true; }}
          >?</button>
        </div>
        <SwitchRow
          label={$messages.autoInterfaces}
          description={$messages.autoInterfacesDesc}
          checked={$config.INTERFACES_AUTO === '1'}
          onchange={(value) => onSwitch('INTERFACES_AUTO', value)}
        />
        <label class="field" style="margin-top: 14px; margin-bottom: 0;">
          <span class="field-label">{$messages.extraInterfaces}</span>
          <input
            class="input"
            value={$config.EXTRA_INTERFACES ?? ''}
            placeholder="wlan0 eth0"
            oninput={(event) => onTextInput('EXTRA_INTERFACES', event)}
            onchange={() => onTextChange('EXTRA_INTERFACES')}
            onkeydown={(event) => onTextKeydown('EXTRA_INTERFACES', event)}
          />
          <span class="field-hint">{$messages.extraInterfacesShortHint}</span>
        </label>
        <div class="field" style="margin-top: 12px; margin-bottom: 0;">
          <span class="field-label">{$messages.listenScope}</span>
          <div class="segmented" role="radiogroup" aria-label={$messages.listenScope}>
            <button
              type="button"
              class="segment"
              class:active={$config.BIND_INTERFACES === '1'}
              role="radio"
              aria-checked={$config.BIND_INTERFACES === '1'}
              onclick={() => onSwitch('BIND_INTERFACES', true)}
            >{$messages.listenTrusted}</button>
            <button
              type="button"
              class="segment"
              class:active={$config.BIND_INTERFACES !== '1'}
              role="radio"
              aria-checked={$config.BIND_INTERFACES !== '1'}
              onclick={() => onSwitch('BIND_INTERFACES', false)}
            >{$messages.listenAll}</button>
          </div>
          <span class="field-hint">
            {$config.BIND_INTERFACES === '1' ? $messages.listenTrustedDesc : $messages.listenAllDesc}
          </span>
        </div>
        {#if $status?.interfaces}
          <div class="field-hint mono" style="margin-top: 10px;">
            {$messages.effectiveInterfaces}: {$status.interfaces}
          </div>
        {/if}
        {#if $config.BIND_INTERFACES !== '1'}
          <div class="banner banner-warn" style="margin-top: 12px;">{$messages.listenAllWarning}</div>
        {/if}
        {#if $config.BIND_INTERFACES === '1' && $config.INTERFACES_AUTO !== '1' && !($config.EXTRA_INTERFACES ?? '').trim()}
          <div class="banner banner-warn" style="margin-top: 12px;">{$messages.interfaceEmptyWarning}</div>
        {/if}
      </section>
    </div>
  </div>
{/if}

{#if helpOpen}
  <div
    class="dialog-overlay"
    role="presentation"
    onclick={(event) => { if (event.target === event.currentTarget) helpOpen = false; }}
  >
    <div class="dialog dialog-scroll" role="dialog" aria-modal="true" aria-label={$messages.interfaceHelp}>
      <h3 class="dialog-title">{$messages.interfaceHelp}</h3>
      <p class="dialog-body">{$messages.interfaceListRelation}</p>
      <p class="dialog-body">{$messages.extraInterfacesHint}</p>
      <p class="dialog-body">{$messages.extraInterfacesAddressHint}</p>
      <p class="dialog-body">{$messages.interfaceHelpScope}</p>
      <div class="dialog-actions">
        <button class="btn btn-small btn-tonal" onclick={() => { helpOpen = false; }}>
          {$messages.close}
        </button>
      </div>
    </div>
  </div>
{/if}
