import { derived, get, writable } from 'svelte/store';

export type ThemeMode = 'light' | 'dark' | 'oled';

const FOLLOW_KEY = 'android_smb_server_theme_follow';
const THEME_KEY = 'android_smb_server_theme';
const media = window.matchMedia('(prefers-color-scheme: dark)');

function stored(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function store(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Ignore storage failures; the theme still applies for this session.
  }
}

function validTheme(value: string | null): value is ThemeMode {
  return value === 'light' || value === 'dark' || value === 'oled';
}

const savedFollow = stored(FOLLOW_KEY);
const savedTheme = stored(THEME_KEY);
let initialFollow = true;
let initialManual: ThemeMode = media.matches ? 'dark' : 'light';

if (savedFollow === '1' || savedFollow === '0') {
  initialFollow = savedFollow === '1';
  if (validTheme(savedTheme)) initialManual = savedTheme;
} else if (validTheme(savedTheme)) {
  initialFollow = false;
  initialManual = savedTheme;
}

export const themeFollow = writable(initialFollow);
export const themeManual = writable<ThemeMode>(initialManual);
export const systemDark = writable(media.matches);

media.addEventListener('change', event => {
  systemDark.set(event.matches);
});

export const resolvedTheme = derived(
  [themeFollow, themeManual, systemDark],
  ([follow, manual, dark]) => (follow ? (dark ? 'dark' : 'light') : manual),
);

resolvedTheme.subscribe(value => {
  if (typeof document === 'undefined') return;
  document.documentElement.dataset.theme = value;
  document.documentElement.style.colorScheme = value === 'oled' ? 'dark' : value;
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) {
    meta.setAttribute('content', value === 'oled' ? '#000000' : value === 'dark' ? '#0f1416' : '#f6f9fb');
  }
});

themeFollow.subscribe(value => store(FOLLOW_KEY, value ? '1' : '0'));
themeManual.subscribe(value => store(THEME_KEY, value));

export function setThemeFollow(value: boolean) {
  themeFollow.set(value);
}

export function setThemeManual(value: ThemeMode) {
  if (!validTheme(value)) return;
  themeManual.set(value);
  themeFollow.set(false);
}

export function currentResolvedTheme(): ThemeMode {
  return get(resolvedTheme);
}
