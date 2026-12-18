import { derived } from 'svelte/store';
import { action } from './stores/actions';
import { status, statusError, statusLoading } from './stores/status';
import { messages } from './i18n';

export type ServiceTone = 'running' | 'waiting' | 'stopped' | 'busy' | 'error' | 'loading';

export const serviceState = derived(
  [status, statusLoading, statusError, action, messages],
  ([current, loading, error, pending, m]) => {
    if (pending === 'start') return { text: m.starting, tone: 'busy' as ServiceTone, busy: true };
    if (pending === 'stop') return { text: m.stopping, tone: 'busy' as ServiceTone, busy: true };
    if (pending === 'restart') return { text: m.restarting, tone: 'busy' as ServiceTone, busy: true };
    if (pending === 'refresh') return { text: m.refreshing, tone: 'busy' as ServiceTone, busy: true };
    if (!current && error) return { text: m.errorLabel, tone: 'error' as ServiceTone, busy: false };
    if (!current && loading) return { text: m.detecting, tone: 'loading' as ServiceTone, busy: false };
    if (!current) return { text: m.stopped, tone: 'stopped' as ServiceTone, busy: false };
    if (current.running) return { text: m.running, tone: 'running' as ServiceTone, busy: false };
    if (current.waitingNetwork && current.waitingStorage) {
      return { text: m.waitingNetworkAndStorage, tone: 'waiting' as ServiceTone, busy: false };
    }
    if (current.waitingNetwork) return { text: m.waitingNetwork, tone: 'waiting' as ServiceTone, busy: false };
    if (current.waitingStorage) return { text: m.waitingStorage, tone: 'waiting' as ServiceTone, busy: false };
    return { text: m.stopped, tone: 'stopped' as ServiceTone, busy: false };
  },
);
