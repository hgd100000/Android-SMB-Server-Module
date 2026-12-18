import { writable } from 'svelte/store';

export type SnackType = 'info' | 'ok' | 'warn' | 'error';

export interface SnackbarData {
  id: number;
  message: string;
  type: SnackType;
}

export const snackbar = writable<SnackbarData | null>(null);
let timer: number | null = null;
let sequence = 0;

export function clearSnackbar() {
  if (timer !== null) {
    clearTimeout(timer);
    timer = null;
  }
  snackbar.set(null);
}

export function notify(message: string, type: SnackType = 'info', duration = 3000) {
  clearSnackbar();
  snackbar.set({ id: ++sequence, message, type });
  timer = window.setTimeout(() => {
    timer = null;
    snackbar.set(null);
  }, duration);
}
