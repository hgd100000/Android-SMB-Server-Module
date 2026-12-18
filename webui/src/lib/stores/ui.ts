import { writable } from 'svelte/store';

export type Tab = 'status' | 'settings' | 'advanced' | 'more';

export const activeTab = writable<Tab>('status');
