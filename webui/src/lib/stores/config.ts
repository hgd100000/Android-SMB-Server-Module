import { get, writable } from 'svelte/store';
import { control, kvArg, setPasswordHex, utf8Hex } from '../api';
import { t } from '../i18n';
import { notify } from '../snackbar';
import { refreshStatus, status } from './status';
import type { Config, ShareEditor } from '../types';

export interface ApplyState {
  text: string;
  type: 'info' | 'ok' | 'warn' | 'error';
}

export const config = writable<Config | null>(null);
export const shares = writable<ShareEditor[]>([]);
export const configLoading = writable(false);
export const configError = writable<string | null>(null);
export const applyState = writable<ApplyState>({ text: '', type: 'info' });

const restartRequiredKeys = new Set([
  'SHARE_LIST',
  'MIN_PROTOCOL', 'MAX_PROTOCOL', 'BIND_INTERFACES',
  'INTERFACES_AUTO', 'EXTRA_INTERFACES', 'PORT',
  'NETBIOS_NAME', 'WORKGROUP', 'WSD_ENABLED', 'NETBIOS_ENABLED',
  'AUTH_MODE', 'SMB_USERNAME',
]);

let configInFlight: Promise<void> | null = null;
let pendingKeys = new Set<string>();
let applyTimer: number | null = null;
let applyQueue: Promise<void> = Promise.resolve();
let applyStateTimer: number | null = null;

function showApplyState(next: ApplyState) {
  if (applyStateTimer !== null) {
    clearTimeout(applyStateTimer);
    applyStateTimer = null;
  }
  applyState.set(next);
  if (next.type === 'ok') {
    applyStateTimer = window.setTimeout(() => {
      applyStateTimer = null;
      applyState.set({ text: '', type: 'info' });
    }, 3000);
  }
}

export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function normalizeConfig(raw: Record<string, unknown>): Config {
  const result: Config = {};
  for (const [key, value] of Object.entries(raw)) result[key] = String(value ?? '');
  return result;
}

function extractShares(c: Config): ShareEditor[] {
  const count = Math.max(1, Number.parseInt(c.SHARE_COUNT ?? '1', 10) || 1);
  const result: ShareEditor[] = [];
  for (let i = 1; i <= count; i += 1) {
    const name = c[`SHARE_${i}_NAME`];
    const path = c[`SHARE_${i}_PATH`];
    if (name === undefined && path === undefined) continue;
    result.push({
      name: name ?? '',
      path: path ?? '',
      readOnly: c[`SHARE_${i}_READ_ONLY`] === '1',
      enabled: c[`SHARE_${i}_ENABLED`] !== '0',
    });
  }
  if (result.length) return result;
  return [{
    name: c.SHARE_NAME ?? '',
    path: c.SHARE_PATH ?? '',
    readOnly: c.READ_ONLY === '1',
    enabled: true,
  }];
}

export function loadConfig(force = false): Promise<void> {
  if (!force && get(config) && !get(configError)) return Promise.resolve();
  if (configInFlight) return configInFlight;
  configLoading.set(true);
  configInFlight = (async () => {
    try {
      const result = await control(['get_config']);
      if (result.code !== 0) throw new Error(result.err || result.out || 'get_config');
      const parsed = normalizeConfig(JSON.parse(result.out) as Record<string, unknown>);
      config.set(parsed);
      shares.set(extractShares(parsed));
      configError.set(null);
    } catch (error) {
      configError.set(errorText(error));
    } finally {
      configLoading.set(false);
      configInFlight = null;
    }
  })();
  return configInFlight;
}

export function setFieldValue(key: string, value: string) {
  config.update(current => (current ? { ...current, [key]: value } : current));
}

function scheduleApply(delay: number) {
  if (applyTimer !== null) clearTimeout(applyTimer);
  applyTimer = window.setTimeout(() => {
    applyTimer = null;
    void flushPending();
  }, delay);
}

export function queueField(key: string, delay = 300) {
  pendingKeys.add(key);
  scheduleApply(delay);
}

export function setFieldAndQueue(key: string, value: string, delay = 500) {
  setFieldValue(key, value);
  queueField(key, delay);
}

export function setFieldsAndQueue(values: Record<string, string>, delay = 500) {
  const current = get(config);
  if (!current) return;
  config.set({ ...current, ...values });
  for (const key of Object.keys(values)) pendingKeys.add(key);
  scheduleApply(delay);
}

export function updateShare(index: number, patch: Partial<ShareEditor>) {
  shares.update(list => list.map((share, i) => (i === index ? { ...share, ...patch } : share)));
}

export function queueShares(delay = 300) {
  pendingKeys.add('SHARE_LIST');
  scheduleApply(delay);
}

export function addShare() {
  shares.update(list => {
    if (list.length >= 32) return list;
    return [...list, { name: '', path: '', readOnly: false, enabled: true }];
  });
  queueShares(0);
}

export function removeShare(index: number) {
  shares.update(list => (list.length <= 1 ? list : list.filter((_, i) => i !== index)));
  queueShares(0);
}

export function sharesAreValid(list: ShareEditor[] = get(shares)): boolean {
  if (!list.length) return false;
  const seen = new Set<string>();
  for (const share of list) {
    const name = String(share.name || '').trim();
    const path = String(share.path || '').trim();
    if (!name || !path || !path.startsWith('/')) return false;
    const key = name.toLowerCase();
    if (seen.has(key)) return false;
    seen.add(key);
  }
  return true;
}

function buildArgs(keys: string[], current: Config, shareList: ShareEditor[]): string[] {
  const args: string[] = [];
  for (const key of keys) {
    if (key === 'SHARE_LIST') {
      args.push(kvArg('SHARE_COUNT', String(shareList.length)));
      shareList.forEach((share, index) => {
        const n = index + 1;
        args.push(kvArg(`SHARE_${n}_NAME`, String(share.name || '').trim()));
        args.push(kvArg(`SHARE_${n}_PATH`, String(share.path || '').trim()));
        args.push(kvArg(`SHARE_${n}_READ_ONLY`, share.readOnly ? '1' : '0'));
        args.push(kvArg(`SHARE_${n}_ENABLED`, share.enabled ? '1' : '0'));
      });
      continue;
    }
    args.push(kvArg(key, current[key] ?? ''));
  }
  return args;
}

async function applyKeys(keys: string[]) {
  const current = get(config);
  if (!current) return;
  let effectiveKeys = keys;
  if (effectiveKeys.includes('SHARE_LIST') && !sharesAreValid()) {
    showApplyState({ text: t('shareInvalid'), type: 'warn' });
    effectiveKeys = effectiveKeys.filter(key => key !== 'SHARE_LIST');
    if (!effectiveKeys.length) return;
  }

  const running = get(status)?.running === true;
  const mustRestart = running && effectiveKeys.some(key => restartRequiredKeys.has(key));
  showApplyState({ text: t('applying'), type: 'info' });
  const args = buildArgs(effectiveKeys, current, get(shares));
  const command = mustRestart ? 'save_restart' : 'set_config';
  const result = await control([command, ...args]);
  if (result.code !== 0) {
    throw new Error(result.err || result.out || t('applyFailed'));
  }
  const output = result.out || '';
  if (output.includes('AUTH_PASSWORD_REQUIRED')) {
    showApplyState({ text: t('authPasswordRequired'), type: 'warn' });
    notify(t('authPasswordRequired'), 'warn', 5000);
  } else if (output.includes('DEVICE_NAME_SYNCED')) {
    showApplyState({ text: t('deviceNameSynced'), type: 'ok' });
    notify(t('deviceNameSynced'), 'ok', 5000);
  } else if (output.includes('DEVICE_NAME_INVALID')) {
    showApplyState({ text: t('deviceNameInvalid'), type: 'warn' });
    notify(t('deviceNameInvalid'), 'warn', 5000);
  } else if (output.includes('DEVICE_NAME_SYNC_FAILED')) {
    showApplyState({ text: t('deviceNameSyncFailed'), type: 'warn' });
    notify(t('deviceNameSyncFailed'), 'warn', 5000);
  } else {
    showApplyState({
      text: mustRestart ? t('appliedRestarted') : t('applied'),
      type: 'ok',
    });
  }
  await refreshStatus();
}

export function flushPending(): Promise<void> {
  if (applyTimer !== null) {
    clearTimeout(applyTimer);
    applyTimer = null;
  }
  if (!pendingKeys.size) return applyQueue;
  const keys = Array.from(pendingKeys);
  pendingKeys.clear();
  applyQueue = applyQueue
    .then(() => applyKeys(keys))
    .catch(error => {
      showApplyState({ text: t('applyFailed'), type: 'error' });
      notify(`${t('applyFailed')}: ${errorText(error)}`, 'error', 5000);
    });
  return applyQueue;
}

export async function flushAllPending(): Promise<void> {
  for (;;) {
    await flushPending();
    if (!pendingKeys.size && applyTimer === null) break;
  }
}

export async function setPassword(value: string): Promise<boolean> {
  if (!value) return false;
  showApplyState({ text: t('passwordApplying'), type: 'info' });
  await flushAllPending();
  try {
    await setPasswordHex(utf8Hex(value));
    showApplyState({ text: t('passwordApplied'), type: 'ok' });
    notify(t('passwordApplied'), 'ok');
    await refreshStatus();
    return true;
  } catch (error) {
    showApplyState({ text: t('passwordFailed'), type: 'error' });
    notify(`${t('passwordFailed')}: ${errorText(error)}`, 'error', 5000);
    return false;
  }
}
