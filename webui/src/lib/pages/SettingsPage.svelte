<script lang="ts">
  import { onMount } from 'svelte';
  import SwitchRow from '../components/SwitchRow.svelte';
  import { messages } from '../i18n';
  import { friendlyError } from '../utils';
  import { status } from '../stores/status';
  import {
    addShare,
    applyState,
    config,
    configError,
    configLoading,
    loadConfig,
    queueField,
    queueShares,
    removeShare,
    setFieldAndQueue,
    setFieldValue,
    setPassword,
    shares,
    sharesAreValid,
    updateShare,
  } from '../stores/config';
  import type { ShareEditor } from '../types';

  let passwordDraft = '';
  let passwordFocused = false;
  let passwordApplying = false;

  $: current = $config;
  $: passwordSet = !!$status?.passwordSet;

  onMount(() => {
    void loadConfig();
  });

  function inputValue(event: Event): string {
    return (event.currentTarget as HTMLInputElement).value;
  }

  function onTextInput(key: string, event: Event) {
    setFieldValue(key, inputValue(event));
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

  function setShare(index: number, patch: Partial<ShareEditor>, commit = true) {
    updateShare(index, patch);
    if (commit) queueShares(300);
  }

  async function applyPasswordValue() {
    if (passwordApplying) return;
    const value = passwordDraft;
    if (!value) {
      passwordDraft = '';
      return;
    }
    passwordApplying = true;
    const ok = await setPassword(value);
    if (ok) passwordDraft = '';
    passwordApplying = false;
  }

  function onPasswordFocus() {
    passwordFocused = true;
    if (passwordSet) passwordDraft = '';
  }

  function onPasswordBlur() {
    if (!passwordFocused) return;
    passwordFocused = false;
    if (passwordDraft) {
      void applyPasswordValue();
    } else {
      passwordDraft = '';
    }
  }

  function onPasswordKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      event.preventDefault();
      (event.currentTarget as HTMLInputElement).blur();
    }
    if (event.key === 'Escape') {
      passwordDraft = '';
      (event.currentTarget as HTMLInputElement).blur();
    }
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
        <h3 class="section-heading">{$messages.authSettings}</h3>
        <label class="field">
          <span class="field-label">{$messages.authMode}</span>
          <select
            class="select"
            value={$config.AUTH_MODE}
            onchange={(event) => onSelect('AUTH_MODE', event)}
          >
            <option value="guest">{$messages.authGuest}</option>
            <option value="user">{$messages.authUser}</option>
          </select>
        </label>

        {#if $config.AUTH_MODE === 'user'}
          <label class="field">
            <span class="field-label">{$messages.username}</span>
            <input
              class="input"
              value={$config.SMB_USERNAME ?? ''}
              autocomplete="username"
              oninput={(event) => onTextInput('SMB_USERNAME', event)}
              onchange={() => onTextChange('SMB_USERNAME')}
              onkeydown={(event) => onTextKeydown('SMB_USERNAME', event)}
            />
            <span class="field-hint">{$messages.usernameHint}</span>
          </label>
          <label class="field">
            <span class="field-label">{$messages.password}</span>
            <input
              class="input"
              type="password"
              autocomplete="new-password"
              value={passwordFocused ? passwordDraft : (passwordSet ? '••••••••' : '')}
              disabled={passwordApplying}
              oninput={(event) => { passwordDraft = (event.currentTarget as HTMLInputElement).value; }}
              onfocus={onPasswordFocus}
              onblur={onPasswordBlur}
              onkeydown={onPasswordKeydown}
            />
            <span class="field-hint">{$messages.passwordPlaceholder}</span>
            <span class="field-hint">
              {passwordSet ? $messages.passwordSet : $messages.passwordNotSet}
              · {$messages.passwordMaskHint}
            </span>
          </label>
        {:else}
          <div class="banner banner-info">{$messages.guestWarning}</div>
        {/if}
        <div class="small muted" style="margin-top: 10px;">{$messages.authHint}</div>
      </section>

      <section class="card">
        <h3 class="section-heading">{$messages.shareSettings}</h3>
        <div class="share-editor">
          {#each $shares as share, index (index)}
            <div class="share-edit-item">
              <div class="share-edit-head">
                <span class="share-edit-title">{$messages.shareLabel} {index + 1}</span>
                <button
                  class="btn btn-small btn-text"
                  disabled={$shares.length <= 1}
                  onclick={() => removeShare(index)}
                >{$messages.removeShare}</button>
              </div>
              <label class="field">
                <span class="field-label">{$messages.shareName}</span>
                <input
                  class="input"
                  value={share.name}
                  placeholder="InternalStorage"
                  oninput={(event) => setShare(index, { name: inputValue(event) }, false)}
                  onchange={() => queueShares(300)}
                  onkeydown={(event) => {
                    if (event.key === 'Enter') {
                      event.preventDefault();
                      queueShares(0);
                      (event.currentTarget as HTMLInputElement).blur();
                    }
                  }}
                />
              </label>
              <label class="field">
                <span class="field-label">{$messages.sharePath}</span>
                <input
                  class="input"
                  value={share.path}
                  placeholder="/storage/emulated/0"
                  oninput={(event) => setShare(index, { path: inputValue(event) }, false)}
                  onchange={() => queueShares(300)}
                  onkeydown={(event) => {
                    if (event.key === 'Enter') {
                      event.preventDefault();
                      queueShares(0);
                      (event.currentTarget as HTMLInputElement).blur();
                    }
                  }}
                />
              </label>
              <SwitchRow
                label={$messages.shareEnabled}
                description={$messages.shareEnabledDesc}
                checked={share.enabled}
                onchange={(value) => setShare(index, { enabled: value })}
              />
              <SwitchRow
                label={$messages.readOnly}
                description={$messages.readOnlyDesc}
                checked={share.readOnly}
                onchange={(value) => setShare(index, { readOnly: value })}
              />
            </div>
          {/each}
        </div>
        {#if !sharesAreValid($shares)}
          <div class="banner banner-warn" style="margin-top: 10px;">{$messages.shareInvalid}</div>
        {/if}
        <div class="inline-actions">
          <button
            class="btn btn-outline btn-small"
            disabled={$shares.length >= 32}
            onclick={addShare}
          >{$messages.addShare}</button>
        </div>
      </section>

      <section class="card">
        <h3 class="section-heading">{$messages.autoStart}</h3>
        <SwitchRow
          label={$messages.autoStart}
          description={$messages.autoStartDesc}
          checked={$config.AUTO_START === '1'}
          onchange={(value) => onSwitch('AUTO_START', value)}
        />
        <SwitchRow
          label={$messages.autoReconnect}
          description={$messages.autoReconnectDesc}
          checked={$config.AUTO_RECONNECT === '1'}
          onchange={(value) => onSwitch('AUTO_RECONNECT', value)}
        />
      </section>

      <section class="card">
        <h3 class="section-heading">{$messages.notifySettings}</h3>
        <SwitchRow
          label={$messages.notifyEnabled}
          description={$messages.notifyEnabledDesc}
          checked={$config.NOTIFY_ENABLED === '1'}
          onchange={(value) => onSwitch('NOTIFY_ENABLED', value)}
        />
      </section>
    </div>
  </div>
{/if}
