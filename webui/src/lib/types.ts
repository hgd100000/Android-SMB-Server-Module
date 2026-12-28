export interface ShareStatus {
  name?: string;
  path?: string;
  readOnly?: string;
  enabled?: string;
  addresses?: string;
}

export interface InterfaceStatus {
  name: string;
  address: string;
  kind?: string;
  included?: boolean;
}

export interface Status {
  running: boolean;
  waitingNetwork?: boolean;
  waitingStorage?: boolean;
  pid?: string;
  version?: string;
  smbctlVersion?: string;
  addresses?: string;
  interfaces?: string;
  bindInterfaces?: string;
  configPath?: string;
  interfaceDetails?: InterfaceStatus[];
  shareCount?: number;
  activeShareCount?: number;
  shares?: ShareStatus[];
  port?: string;
  minProtocol?: string;
  maxProtocol?: string;
  authMode?: string;
  authLabel?: string;
  smbUsername?: string;
  passwordSet?: boolean;
  wsdEnabled?: boolean;
  wsdRunning?: boolean;
  wsdInterfaces?: string[];
  wsdLockRunning?: boolean;
  netbiosEnabled?: boolean;
  netbiosRunning?: boolean;
  netbiosName?: string;
  [key: string]: unknown;
}

export interface ShareEditor {
  name: string;
  path: string;
  readOnly: boolean;
  enabled: boolean;
}

export type Config = Record<string, string>;

export interface ModuleInfo {
  version?: string;
  versionCode?: string;
  author?: string;
}
