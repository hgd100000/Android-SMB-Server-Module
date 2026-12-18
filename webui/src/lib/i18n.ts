import { derived, get, writable } from 'svelte/store';
import raw from './i18n.json';

export type Lang = 'zh-Hans' | 'zh-Hant' | 'en';

const dictionaries = raw as Record<Lang, Record<string, string>>;
const LANG_KEY = 'android_smb_server_lang';

export const LANGUAGES: { code: Lang; label: string }[] = [
  { code: 'zh-Hans', label: '简体中文' },
  { code: 'zh-Hant', label: '繁體中文' },
  { code: 'en', label: 'English' },
];

function validLang(value: unknown): value is Lang {
  return value === 'zh-Hans' || value === 'zh-Hant' || value === 'en';
}

function storedLang(): string | null {
  try {
    return localStorage.getItem(LANG_KEY);
  } catch {
    return null;
  }
}

function systemLang(): Lang {
  const candidates = navigator.languages?.length
    ? navigator.languages
    : [navigator.language ?? ''];
  for (const candidate of candidates) {
    const code = String(candidate).toLowerCase();
    if (code.startsWith('zh')) {
      return /(hant|tw|hk|mo)/.test(code) ? 'zh-Hant' : 'zh-Hans';
    }
    if (code.startsWith('en')) return 'en';
  }
  return 'zh-Hans';
}

function initialLang(): Lang {
  const saved = storedLang();
  return validLang(saved) ? saved : systemLang();
}

export const lang = writable<Lang>(initialLang());
export const messages = derived(lang, current => dictionaries[current] ?? dictionaries['zh-Hans']);

lang.subscribe(value => {
  try {
    localStorage.setItem(LANG_KEY, value);
  } catch {
    // Storage may be unavailable in a restricted WebView.
  }
  if (typeof document !== 'undefined') document.documentElement.lang = value;
});

export function setLang(value: Lang) {
  if (validLang(value)) lang.set(value);
}

export function t(key: string, current: Lang = get(lang)): string {
  return (dictionaries[current] ?? dictionaries['zh-Hans'])[key] ?? key;
}
