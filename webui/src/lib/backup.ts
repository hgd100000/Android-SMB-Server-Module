import { t } from './i18n';
import type { Config } from './types';

export const BACKUP_FORMAT = 'smbwebui-config';
export const BACKUP_VERSION = 1;

const GLOBAL_KEYS = [
  'AUTO_START',
  'AUTO_RECONNECT',
  'ENABLED',
  'NOTIFY_ENABLED',
  'MIN_PROTOCOL',
  'MAX_PROTOCOL',
  'BIND_INTERFACES',
  'INTERFACES_AUTO',
  'EXTRA_INTERFACES',
  'PORT',
  'NETBIOS_NAME',
  'WORKGROUP',
  'WSD_ENABLED',
  'NETBIOS_ENABLED',
  'DEVICE_NAME_SYNC',
  'AUTH_MODE',
  'SMB_USERNAME',
] as const;

const GLOBAL_KEY_SET = new Set<string>(GLOBAL_KEYS);
const BOOLEAN_KEYS = new Set([
  'AUTO_START',
  'AUTO_RECONNECT',
  'ENABLED',
  'NOTIFY_ENABLED',
  'BIND_INTERFACES',
  'INTERFACES_AUTO',
  'WSD_ENABLED',
  'NETBIOS_ENABLED',
  'DEVICE_NAME_SYNC',
]);
const PROTOCOLS = new Set([
  'NT1',
  'SMB2',
  'SMB2_02',
  'SMB2_10',
  'SMB3',
  'SMB3_00',
  'SMB3_02',
  'SMB3_11',
]);
const SHARE_KEY = /^SHARE_(\d+)_(NAME|PATH|READ_ONLY|ENABLED)$/;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isAllowedKey(key: string): boolean {
  return GLOBAL_KEY_SET.has(key) || key === 'SHARE_COUNT' || SHARE_KEY.test(key);
}

function invalid(key?: string): never {
  const base = t('backupInvalidConfig');
  throw new Error(key ? `${base}: ${key}` : base);
}

function hasControlCharacter(value: string): boolean {
  return Array.from(value).some((char) => {
    const code = char.charCodeAt(0);
    return code < 32 || code === 127;
  });
}

export function exportableConfig(raw: Config): Config {
  const result: Config = {};
  for (const key of GLOBAL_KEYS) {
    if (raw[key] !== undefined) result[key] = String(raw[key]);
  }
  if (raw.SHARE_COUNT !== undefined) result.SHARE_COUNT = String(raw.SHARE_COUNT);
  for (const [key, value] of Object.entries(raw)) {
    if (SHARE_KEY.test(key)) result[key] = String(value);
  }
  return result;
}

export function buildConfigBackup(raw: Config): string {
  return JSON.stringify({
    format: BACKUP_FORMAT,
    version: BACKUP_VERSION,
    exportedAt: new Date().toISOString(),
    config: exportableConfig(raw),
  }, null, 2);
}

export function parseConfigBackup(text: string): Config {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text.replace(/^\uFEFF/, '').trim());
  } catch {
    throw new Error(t('backupInvalidJson'));
  }
  if (!isRecord(parsed) || parsed.format !== BACKUP_FORMAT) {
    throw new Error(t('backupInvalidFormat'));
  }
  if (parsed.version !== BACKUP_VERSION) {
    throw new Error(t('backupUnsupportedVersion'));
  }
  if (!isRecord(parsed.config)) invalid();

  const source = parsed.config;
  const config: Config = {};
  for (const [key, value] of Object.entries(source)) {
    if (!isAllowedKey(key)) invalid(key);
    if (typeof value !== 'string' || hasControlCharacter(value)) invalid(key);
    config[key] = value;
  }

  for (const key of GLOBAL_KEYS) {
    if (config[key] === undefined) invalid(key);
  }
  // Keep older backups importable after the unsupported dialect was removed.
  if (config.MIN_PROTOCOL === 'SMB3_10') config.MIN_PROTOCOL = 'SMB3_11';
  if (config.MAX_PROTOCOL === 'SMB3_10') config.MAX_PROTOCOL = 'SMB3_11';
  for (const key of BOOLEAN_KEYS) {
    if (!['0', '1'].includes(config[key])) invalid(key);
  }
  if (!/^\d+$/.test(config.PORT) || Number(config.PORT) < 1 || Number(config.PORT) > 65535) {
    invalid('PORT');
  }
  if (!PROTOCOLS.has(config.MIN_PROTOCOL) || !PROTOCOLS.has(config.MAX_PROTOCOL)) {
    invalid('MIN_PROTOCOL');
  }
  if (!['guest', 'user'].includes(config.AUTH_MODE)) invalid('AUTH_MODE');
  if (!/^[A-Za-z0-9._-]{1,32}$/.test(config.SMB_USERNAME)) invalid('SMB_USERNAME');

  const shareCount = Number(config.SHARE_COUNT);
  if (!/^\d+$/.test(config.SHARE_COUNT ?? '') || shareCount < 1 || shareCount > 32) {
    invalid('SHARE_COUNT');
  }
  const names = new Set<string>();
  for (let index = 1; index <= shareCount; index += 1) {
    const prefix = `SHARE_${index}_`;
    for (const field of ['NAME', 'PATH', 'READ_ONLY', 'ENABLED']) {
      if (config[prefix + field] === undefined) invalid(prefix + field);
    }
    if (!config[prefix + 'NAME'] || !config[prefix + 'PATH'].startsWith('/')) {
      invalid(prefix + 'NAME');
    }
    const name = config[prefix + 'NAME'].toLowerCase();
    if (names.has(name)) invalid(prefix + 'NAME');
    names.add(name);
    if (!['0', '1'].includes(config[prefix + 'READ_ONLY'])
      || !['0', '1'].includes(config[prefix + 'ENABLED'])) {
      invalid(prefix + 'ENABLED');
    }
  }
  for (const key of Object.keys(config)) {
    const match = key.match(SHARE_KEY);
    if (match && Number(match[1]) > shareCount) invalid(key);
  }
  return config;
}
