<script lang="ts">
  import SwitchRow from '../components/SwitchRow.svelte';
  import SelectField from '../components/SelectField.svelte';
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
  <div style="margin-top: 16px;">
    <SelectField
      label={$messages.languageTitle}
      value={$lang}
      options={LANGUAGES.map(option => ({ value: option.code, label: option.label }))}
      onchange={(value) => setLang(value as typeof $lang)}
    />
  </div>
</section>
