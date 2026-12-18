import { writable } from 'svelte/store';
import { getStatus } from '../api';
import type { Status } from '../types';

export const status = writable<Status | null>(null);
export const statusLoading = writable(true);
export const statusError = writable<string | null>(null);

let inFlight: Promise<void> | null = null;

export function refreshStatus(): Promise<void> {
  if (inFlight) return inFlight;
  inFlight = (async () => {
    try {
      const next = await getStatus();
      if (typeof next.running !== 'boolean') throw new Error('invalid status payload');
      status.set(next);
      statusError.set(null);
    } catch (error) {
      statusError.set(error instanceof Error ? error.message : String(error));
    } finally {
      statusLoading.set(false);
      inFlight = null;
    }
  })();
  return inFlight;
}
