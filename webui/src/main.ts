import { mount } from 'svelte';
import './app.css';
import './lib/theme';
import './lib/i18n';
import App from './App.svelte';

declare global {
  interface Window {
    __SMB_WEBVIEW_UNSUPPORTED__?: boolean;
  }
}

if (!window.__SMB_WEBVIEW_UNSUPPORTED__) {
  void prepareHostInsets().then(() => {
    mount(App, { target: document.getElementById('app')! });
  });
}

function hostBridge() {
  return window.ksu ?? window.ap;
}

function loadHostInsets(): Promise<boolean> {
  return new Promise(resolve => {
    const link = document.createElement('link');
    link.rel = 'stylesheet';
    link.href = '/internal/insets.css';
    let settled = false;
    const finish = (loaded: boolean) => {
      if (settled) return;
      settled = true;
      resolve(loaded);
    };
    link.onload = () => finish(true);
    link.onerror = () => finish(false);
    window.setTimeout(() => finish(false), 800);
    document.head.appendChild(link);
  });
}

/**
 * APatch / KernelSU expose WebView safe-area CSS through an internal stylesheet.
 * Request it first, then switch the WebView to edge-to-edge only when the host
 * actually provided inset variables. Other WebUI hosts keep their normal layout.
 */
async function prepareHostInsets(): Promise<void> {
  const bridge = hostBridge();
  if (
    !bridge
    || (typeof bridge.enableInsets !== 'function'
      && typeof bridge.enableEdgeToEdge !== 'function')
  ) return;

  try {
    const loaded = await loadHostInsets();
    if (!loaded) return;
    await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
    const topInset = getComputedStyle(document.documentElement)
      .getPropertyValue('--safe-area-inset-top')
      .trim();
    if (!topInset) return;
    if (typeof bridge.enableEdgeToEdge === 'function') {
      bridge.enableEdgeToEdge(true);
    } else {
      bridge.enableInsets?.(true);
    }
  } catch {
    // Keep the normal inset layout when the host does not support edge-to-edge.
  }
}
