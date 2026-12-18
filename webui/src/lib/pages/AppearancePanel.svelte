<script lang="ts">
  import SwitchRow from '../components/SwitchRow.svelte';
  import { lang, LANGUAGES, messages, setLang } from '../i18n';
  import {
    resolvedTheme,
    setThemeFollow,
    setThemeManual,
    themeFollow,
    themeManual,
  } from '../theme';
</script>

<section class="card">
  <h3 class="section-heading">{$messages.appearanceTitle}</h3>
  <SwitchRow
    label={$messages.followSystem}
    description={$messages.followSystemDesc}
    checked={$themeFollow}
    onchange={setThemeFollow}
  />
  {#if $themeFollow}
    <div class="theme-system">
      {$resolvedTheme === 'dark' ? $messages.themeSystemDark : $messages.themeSystemLight}
    </div>
  {:else}
    <div class="theme-options">
      <button
        class="theme-option"
        class:active={$themeManual === 'light'}
        onclick={() => setThemeManual('light')}
      >{$messages.themeLight}</button>
      <button
        class="theme-option"
        class:active={$themeManual === 'dark'}
        onclick={() => setThemeManual('dark')}
      >{$messages.themeDark}</button>
      <button
        class="theme-option"
        class:active={$themeManual === 'oled'}
        onclick={() => setThemeManual('oled')}
      >{$messages.themeOled}</button>
    </div>
  {/if}
  <label class="field" style="margin-top: 16px; margin-bottom: 0;">
    <span class="field-label">{$messages.languageTitle}</span>
    <select
      class="select"
      value={$lang}
      onchange={(event) => setLang((event.currentTarget as HTMLSelectElement).value as typeof $lang)}
    >
      {#each LANGUAGES as option}
        <option value={option.code}>{option.label}</option>
      {/each}
    </select>
  </label>
</section>
