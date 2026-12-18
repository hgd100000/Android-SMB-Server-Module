import { writable } from 'svelte/store';
import { readModuleInfo } from '../api';
import type { ModuleInfo } from '../types';

export const moduleInfo = writable<ModuleInfo | null>(null);
export const moduleInfoError = writable<string | null>(null);

let inFlight: Promise<void> | null = null;

export function loadModuleInfo(): Promise<void> {
  if (inFlight) return inFlight;
  inFlight = (async () => {
    try {
      moduleInfo.set(await readModuleInfo());
      moduleInfoError.set(null);
    } catch (error) {
      moduleInfoError.set(error instanceof Error ? error.message : String(error));
    } finally {
      inFlight = null;
    }
  })();
  return inFlight;
}
