export function friendlyError(error: string | null, m: Record<string, string>): string {
  if (!error) return m.operationFailed;
  if (error.includes('NO_BRIDGE')) return m.noBridge;
  if (error.includes('TIMEOUT')) return m.operationFailed;
  return error;
}

export async function copyText(value: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(value);
      return true;
    }
  } catch {
    // Fall through to the WebView-compatible path.
  }
  try {
    const area = document.createElement('textarea');
    area.value = value;
    area.style.position = 'fixed';
    area.style.opacity = '0';
    document.body.appendChild(area);
    area.focus();
    area.select();
    const ok = document.execCommand('copy');
    area.remove();
    return ok;
  } catch {
    return false;
  }
}
