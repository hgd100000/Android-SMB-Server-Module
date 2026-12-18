import { get, writable } from 'svelte/store';
import { tick } from 'svelte';
import { control, refreshCard as refreshCardCommand } from '../api';
import { flushAllPending } from './config';
import { notify } from '../snackbar';
import { t } from '../i18n';
import { refreshStatus } from './status';

export type ServiceAction = 'start' | 'stop' | 'restart' | 'refresh' | null;

export const action = writable<ServiceAction>(null);

function nextPaint(): Promise<void> {
  return new Promise(resolve => {
    requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
  });
}

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function friendlyActionError(value: string): string {
  if (value.includes('NO_BRIDGE')) return t('noBridge');
  if (value.includes('TIMEOUT')) return t('operationFailed');
  return value;
}

export async function runServiceAction(command: 'start' | 'stop' | 'restart', labelKey: string) {
  if (get(action) !== null) return;
  action.set(command);
  try {
    await flushAllPending();
    await tick();
    await nextPaint();
    const result = await control([command]);
    if (result.code !== 0) {
      notify(`${t('operationFailed')}: ${friendlyActionError(result.err || result.out || labelKey)}`, 'error', 5000);
    }
    await refreshStatus();
  } catch (error) {
    notify(`${t('operationFailed')}: ${friendlyActionError(errorText(error))}`, 'error', 5000);
  } finally {
    action.set(null);
  }
}

export async function refreshModuleCard() {
  if (get(action) !== null) return;
  action.set('refresh');
  try {
    await tick();
    await nextPaint();
    await flushAllPending();
    await refreshCardCommand();
    await refreshStatus();
    notify(t('cardRefreshed'), 'ok');
  } catch (error) {
    notify(`${t('operationFailed')}: ${friendlyActionError(errorText(error))}`, 'error', 5000);
  } finally {
    action.set(null);
  }
}
