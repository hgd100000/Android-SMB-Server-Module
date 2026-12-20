<script lang="ts">
  import { onMount } from 'svelte';
  import SwitchRow from '../components/SwitchRow.svelte';
  import { messages } from '../i18n';
  import { friendlyError } from '../utils';
  import { refreshStatus, status } from '../stores/status';
  import {
    applyState,
    config,
    configError,
    configLoading,
    loadConfig,
    queueField,
    setFieldAndQueue,
    setFieldValue,
    setFieldsAndQueue,
  } from '../stores/config';

  const protocols = [
    'SMB2_02', 'SMB2_10', 'SMB3', 'SMB3_00', 'SMB3_02', 'SMB3_11',
  ];
  const maxProtocols = [...protocols].reverse();

  let helpOpen = false;
  let refreshingInterfaces = false;

  $: current = $config;
  $: networkMode = !current
    ? 'lan'
    : current.BIND_INTERFACES !== '1'
      ? 'all'
      : current.INTERFACES_AUTO === '1'
        ? 'lan'
        : 'custom';
  $: trustedInterfaces = $status?.interfaceDetails?.length
    ? $status.interfaceDetails
      .filter(item => item.kind !== 'loopback')
      .map(item => ({
        name: item.name,
        cidr: item.address,
        address: item.address.split('/')[0],
      }))
    : parseTrustedInterfaces($status?.trustedLanInterfaces);
  $: extraTokens = splitTokens(current?.EXTRA_INTERFACES ?? '');
  $: listeningAddresses = formatAddresses($status?.interfaces);
  $: hasSelectedInterface = trustedInterfaces.some(item => interfaceSelected(item.name, item.cidr, item.address, extraTokens));

  onMount(() => {
    void loadConfig();
    void refreshStatus();
  });

  type NetworkMode = 'lan' | 'all' | 'custom';

  function splitTokens(value: string): string[] {
    return value.trim().split(/\s+/).filter(Boolean);
  }

  function parseTrustedInterfaces(value?: string): Array<{ name: string; cidr: string; address: string }> {
    const tokens = splitTokens(value ?? '');
    const result: Array<{ name: string; cidr: string; address: string }> = [];
    for (let index = 0; index + 1 < tokens.length; index += 2) {
      const name = tokens[index];
      const cidr = tokens[index + 1];
      result.push({ name, cidr, address: cidr.split('/')[0] });
    }
    return result;
  }

  function formatAddresses(value?: string): string {
    const addresses = splitTokens(value ?? '').map(address => address.replace(/\/\d+$/, ''));
    return addresses.join(', ');
  }

  function interfaceSelected(name: string, cidr: string, address: string, tokens: string[]): boolean {
    return tokens.some(token => token === name || token === cidr || token === address);
  }

  function setNetworkMode(mode: NetworkMode) {
    if (!current || networkMode === mode) return;
    if (mode === 'all') {
      setFieldsAndQueue({ BIND_INTERFACES: '0', INTERFACES_AUTO: '1', EXTRA_INTERFACES: '' }, 500);
    } else if (mode === 'lan') {
      setFieldsAndQueue({ BIND_INTERFACES: '1', INTERFACES_AUTO: '1', EXTRA_INTERFACES: '' }, 500);
    } else {
      const selected = current.EXTRA_INTERFACES?.trim() || trustedInterfaces.map(item => item.name).join(' ');
      setFieldsAndQueue({ BIND_INTERFACES: '1', INTERFACES_AUTO: '0', EXTRA_INTERFACES: selected }, 500);
    }
  }

  function toggleInterface(name: string, cidr: string, address: string, checked: boolean) {
    const next = extraTokens.filter(token => token !== name && token !== cidr && token !== address);
    if (checked) next.push(name);
    setFieldAndQueue('EXTRA_INTERFACES', next.join(' '), 500);
  }

  async function refreshInterfaceData() {
    refreshingInterfaces = true;
    try {
      await refreshStatus();
    } finally {
      refreshingInterfaces = false;
    }
  }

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
        <div class="field" style="margin-top: 4px; margin-bottom: 0;">
          <span class="field-label">{$messages.networkAccessQuestion}</span>
          <div class="access-mode" role="radiogroup" aria-label={$messages.networkAccessQuestion}>
            <button
              type="button"
              class="access-option"
              class:active={networkMode === 'lan'}
              role="radio"
              aria-checked={networkMode === 'lan'}
              onclick={() => setNetworkMode('lan')}
            >
              <span class="radio-dot" aria-hidden="true"></span>
              <span class="access-copy">
                <span class="access-title">{$messages.listenTrusted}</span>
                <span class="access-desc">{$messages.listenTrustedDesc}</span>
              </span>
            </button>
            <button
              type="button"
              class="access-option"
              class:active={networkMode === 'all'}
              role="radio"
              aria-checked={networkMode === 'all'}
              onclick={() => setNetworkMode('all')}
            >
              <span class="radio-dot" aria-hidden="true"></span>
              <span class="access-copy">
                <span class="access-title">{$messages.listenAll}</span>
                <span class="access-desc">{$messages.listenAllDesc}</span>
              </span>
            </button>
            <button
              type="button"
              class="access-option"
              class:active={networkMode === 'custom'}
              role="radio"
              aria-checked={networkMode === 'custom'}
              onclick={() => setNetworkMode('custom')}
            >
              <span class="radio-dot" aria-hidden="true"></span>
              <span class="access-copy">
                <span class="access-title">{$messages.customInterfacesTitle}</span>
                <span class="access-desc">{$messages.customInterfacesDesc}</span>
              </span>
            </button>
          </div>
        </div>

        {#if networkMode === 'custom'}
          <div class="interface-picker" role="group" aria-label={$messages.customInterfacesTitle}>
            {#if trustedInterfaces.length}
              {#each trustedInterfaces as iface (iface.name + ' ' + iface.cidr)}
                <label class="interface-choice">
                  <input
                    type="checkbox"
                    checked={interfaceSelected(iface.name, iface.cidr, iface.address, extraTokens)}
                    onchange={(event) => toggleInterface(iface.name, iface.cidr, iface.address, (event.currentTarget as HTMLInputElement).checked)}
                  />
                  <span class="interface-choice-copy">
                    <span class="interface-name">{iface.name}</span>
                    <span class="mono">{iface.cidr}</span>
                  </span>
                </label>
              {/each}
            {:else}
              <div class="field-hint">{$messages.currentNetworkEmpty}</div>
            {/if}
            <details class="interface-manual">
              <summary>{$messages.manualInterfaces}</summary>
              <label class="field">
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
            </details>
            <button
              type="button"
              class="btn btn-small btn-text interface-picker-refresh"
              disabled={refreshingInterfaces}
              onclick={refreshInterfaceData}
            >{$messages.refreshInterfaces}</button>
          </div>
        {/if}

        <div class="network-summary">
          <div class="summary-header">
            <span class="summary-label">{$messages.currentNetwork}</span>
            <button
              type="button"
              class="btn btn-small btn-tonal"
              disabled={refreshingInterfaces}
              onclick={refreshInterfaceData}
            >{$messages.refreshInterfaces}</button>
          </div>
          {#if trustedInterfaces.length}
            <div class="interface-list">
              {#each trustedInterfaces as iface (iface.name + ' ' + iface.cidr)}
                <span class="interface-pill">
                  <span class="interface-name">{iface.name}</span>
                  <span class="mono">{iface.cidr}</span>
                </span>
              {/each}
            </div>
          {:else}
            <span class="field-hint">{$messages.currentNetworkEmpty}</span>
          {/if}
          <div class="summary-row">
            <span class="summary-label">{$messages.actualListen}</span>
            <span class="mono">{networkMode === 'all' ? $messages.actualListenAll : (listeningAddresses || '-')}</span>
          </div>
        </div>

        {#if networkMode === 'all'}
          <div class="banner banner-warn" style="margin-top: 12px;">{$messages.listenAllWarning}</div>
        {/if}
        {#if networkMode === 'custom' && !hasSelectedInterface}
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
      <p class="dialog-body">{$messages.interfaceHelpIntro}</p>
      <p class="dialog-body">{$messages.interfaceHelpCustom}</p>
      <div class="dialog-actions">
        <button class="btn btn-small btn-tonal" onclick={() => { helpOpen = false; }}>
          {$messages.close}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .access-mode {
    display: grid;
    gap: 8px;
    margin-top: 8px;
  }

  .access-option {
    width: 100%;
    display: flex;
    gap: 12px;
    align-items: flex-start;
    text-align: left;
    padding: 12px 14px;
    border: 1px solid var(--outline);
    border-radius: 14px;
    background: var(--surface);
    color: var(--on-surface);
    cursor: pointer;
  }

  .access-option.active {
    border-color: var(--primary);
    background: var(--primary-container);
    color: var(--on-primary-container);
  }

  .access-option:focus-visible {
    outline: 2px solid var(--primary);
    outline-offset: 2px;
  }

  .radio-dot {
    width: 18px;
    height: 18px;
    border: 2px solid var(--outline);
    border-radius: 50%;
    flex: 0 0 auto;
    margin-top: 2px;
    position: relative;
  }

  .access-option.active .radio-dot {
    border-color: var(--primary);
  }

  .access-option.active .radio-dot::after {
    content: '';
    position: absolute;
    inset: 3px;
    border-radius: 50%;
    background: var(--primary);
  }

  .access-copy {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .access-title {
    font-weight: 600;
  }

  .access-desc {
    font-size: 13px;
    line-height: 1.45;
    color: var(--on-surface-2);
  }

  .access-option.active .access-desc {
    color: var(--on-primary-container);
    opacity: 0.85;
  }

  .interface-picker {
    display: grid;
    gap: 6px;
    margin-top: 10px;
  }

  .interface-choice {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid var(--outline-soft);
    background: var(--surface);
    cursor: pointer;
  }

  .interface-choice input {
    margin-top: 3px;
    accent-color: var(--primary);
  }

  .interface-choice-copy {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 8px;
    align-items: baseline;
    min-width: 0;
  }

  .interface-name {
    font-weight: 600;
  }

  .interface-manual {
    margin-top: 10px;
    color: var(--on-surface-2);
    font-size: 13px;
  }

  .interface-manual summary {
    cursor: pointer;
  }

  .interface-manual .field {
    margin-top: 8px;
  }

  .network-summary {
    margin-top: 14px;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--surface-2);
    display: grid;
    gap: 8px;
  }

  .summary-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }

  .summary-label {
    color: var(--on-surface-2);
    font-size: 13px;
  }

  .interface-list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 4px;
  }

  .interface-pill {
    display: inline-flex;
    gap: 6px;
    align-items: baseline;
    padding: 4px 8px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--outline-soft);
    font-size: 13px;
  }

  .summary-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    align-items: baseline;
  }
</style>
