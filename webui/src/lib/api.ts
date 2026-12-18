import type { Config, ModuleInfo, Status } from './types';

export interface ExecResult {
  code: number;
  out: string;
  err: string;
}

interface Bridge {
  enableInsets?: (enable: boolean) => void;
  enableEdgeToEdge?: (enable: boolean) => void;
  exec(
    command: string,
    options: string,
    callback: string,
  ): void;
  spawn?(
    command: string,
    args: string,
    options: string | null,
    callback: string,
  ): void;
}

declare global {
  interface Window {
    ksu?: Bridge;
    ap?: Bridge;
    __ANDROID_SMB_MODULE_DIR__?: string;
    __ANDROID_SMB_DATA_DIR__?: string;
    ksu_download?: {
      openExternal?: (url: string) => void;
    };
  }
}

const MODULE_DIR = window.__ANDROID_SMB_MODULE_DIR__ ?? '/data/adb/modules/android-smb-server';
const CONTROL_SCRIPT = `${MODULE_DIR}/control.sh`;
let callbackSequence = 0;

function bridge(): Bridge | null {
  const candidate = window.ksu ?? window.ap;
  return candidate && typeof candidate.exec === 'function' ? candidate : null;
}

export function shQuote(value: string): string {
  return `'${String(value).replace(/'/g, `'\\''`)}'`;
}

export function kvArg(key: string, value: string): string {
  return shQuote(`${key}=${value}`);
}

export function utf8Hex(value: string): string {
  const bytes = new TextEncoder().encode(value);
  return Array.from(bytes, byte => byte.toString(16).padStart(2, '0')).join('');
}

export function execRaw(command: string): Promise<ExecResult> {
  return new Promise(resolve => {
    const api = bridge();
    if (!api) {
      resolve({ code: -1, out: '', err: 'NO_BRIDGE' });
      return;
    }
    const callbackName = `__smbui_cb_${++callbackSequence}`;
    let settled = false;
    const finish = (result: ExecResult) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      delete (window as unknown as Record<string, unknown>)[callbackName];
      resolve(result);
    };
    const timer = window.setTimeout(
      () => finish({ code: -2, out: '', err: 'TIMEOUT' }),
      30000,
    );
    (window as unknown as Record<string, unknown>)[callbackName] = (
      code: number,
      out: string,
      err: string,
    ) => finish({
      code: Number(code) || 0,
      out: String(out ?? ''),
      err: String(err ?? ''),
    });
    try {
      api.exec(command, '{}', callbackName);
    } catch (error) {
      finish({ code: -3, out: '', err: String(error) });
    }
  });
}

export function control(args: string[]): Promise<ExecResult> {
  const suffix = args.length ? ` ${args.join(' ')}` : '';
  const command = `sh ${shQuote(CONTROL_SCRIPT)}${suffix}`;
  // The APatch/KernelSU exec() bridge runs the command synchronously before
  // posting its callback. Rapid settings changes or restarts therefore block
  // the WebView while the shell command is running. spawn() is asynchronous
  // and streams callbacks instead, keeping the UI responsive.
  const api = bridge();
  const action = args[0] ?? '';
  if (api?.spawn && action !== 'log' && action !== 'conf') {
    return spawnCommand(command);
  }
  return execRaw(command);
}

function spawnCommand(command: string): Promise<ExecResult> {
  const api = bridge();
  if (!api || !api.spawn) return execRaw(command);
  return new Promise(resolve => {
    const callbackName = `__smbui_spawn_${++callbackSequence}`;
    const stdout: string[] = [];
    const stderr: string[] = [];
    let errorMessage = '';
    let settled = false;
    let timer: number | null = null;
    const cleanup = () => {
      window.setTimeout(() => {
        if ((window as unknown as Record<string, unknown>)[callbackName] === callback) {
          delete (window as unknown as Record<string, unknown>)[callbackName];
        }
      }, 1500);
    };
    const finish = (code: number) => {
      if (settled) return;
      settled = true;
      if (timer !== null) clearTimeout(timer);
      cleanup();
      resolve({
        code: Number(code) || 0,
        out: stdout.join('\n'),
        err: stderr.join('\n') || errorMessage,
      });
    };
    timer = window.setTimeout(() => {
      errorMessage = 'TIMEOUT';
      finish(-2);
    }, 30000);

    const callback = {
      emit: (event: string, payload: unknown) => {
        if (event === 'exit') {
          finish(Number(payload) || 0);
        } else if (event === 'error') {
          errorMessage = payload instanceof Error
            ? payload.message
            : String((payload as { message?: unknown } | null)?.message ?? payload ?? '');
        }
      },
      stdout: {
        emit: (_event: string, data: unknown) => {
          stdout.push(String(data ?? ''));
        },
      },
      stderr: {
        emit: (_event: string, data: unknown) => {
          stderr.push(String(data ?? ''));
        },
      },
      exit: {
        emit: (_event: string, code: unknown) => finish(Number(code) || 0),
      },
      error: {
        emit: (_event: string, error: unknown) => {
          errorMessage = error instanceof Error
            ? error.message
            : String((error as { message?: unknown } | null)?.message ?? error ?? '');
        },
      },
    };
    (window as unknown as Record<string, unknown>)[callbackName] = callback;
    try {
      api.spawn!(
        'sh',
        JSON.stringify(['-c', shQuote(command)]),
        null,
        `window.${callbackName}`,
      );
    } catch (error) {
      errorMessage = String(error);
      finish(-3);
    }
  });
}

function parseJson<T>(result: ExecResult, label: string): T {
  if (result.code !== 0) {
    throw new Error(result.err || result.out || `${label}: exit ${result.code}`);
  }
  try {
    return JSON.parse(result.out) as T;
  } catch (error) {
    throw new Error(`${label}: ${String(error)}`);
  }
}

export async function getStatus(): Promise<Status> {
  return parseJson<Status>(await control(['status']), 'status');
}

export async function getConfig(): Promise<Config> {
  return parseJson<Config>(await control(['get_config']), 'get_config');
}

export async function getLogText(): Promise<string> {
  const result = await control(['log']);
  if (result.code !== 0) throw new Error(result.err || result.out || 'log');
  return result.out;
}

export async function getSmbConfText(): Promise<string> {
  const result = await control(['conf']);
  if (result.code !== 0) throw new Error(result.err || result.out || 'conf');
  return result.out;
}

export async function getStatusText(): Promise<string> {
  const result = await control(['status_text']);
  if (result.code !== 0) throw new Error(result.err || result.out || 'status_text');
  return result.out;
}

export async function setPasswordHex(hex: string): Promise<void> {
  const result = await control(['set_password_hex', hex]);
  if (result.code !== 0) throw new Error(result.err || result.out || 'set_password_hex');
}

export async function refreshCard(): Promise<void> {
  const result = await control(['refresh_card']);
  if (result.code !== 0) throw new Error(result.err || result.out || 'refresh_card');
}

export async function readModuleInfo(): Promise<ModuleInfo> {
  const result = await execRaw(`cat ${shQuote(`${MODULE_DIR}/module.prop`)}`);
  if (result.code !== 0) {
    throw new Error(result.err || result.out || 'module.prop');
  }
  const info: ModuleInfo = {};
  for (const line of result.out.split(/\r?\n/)) {
    const cut = line.indexOf('=');
    if (cut <= 0) continue;
    const key = line.slice(0, cut);
    const value = line.slice(cut + 1);
    if (key === 'version') info.version = value;
    if (key === 'versionCode') info.versionCode = value;
    if (key === 'author') info.author = value;
  }
  return info;
}
