export type KeyringStatus = {
  backend: string;
  status: "ok" | "locked" | "unavailable" | "error";
  dbusName?: string | null;
  detail?: string | null;
};

export type Status = {
  state: string;
  profileId?: string | null;
  profileName?: string | null;
  ssid?: string | null;
  ipv4?: string | null;
  gateway?: string | null;
  vpnActive: boolean;
  probe?: string | null;
  lastLoginMs?: number | null;
  nextCheckMs?: number | null;
  trayAvailable: boolean;
  trayState: string;
  keyring: KeyringStatus;
  setupReason?: string | null;
  message?: string | null;
};

export type Profile = {
  id: string;
  name: string;
  ssid: string;
  provider: string;
  providerConfig: Record<string, unknown>;
  credentialRef: string;
  recheckSeconds: number;
  enabled: boolean;
};

export type Settings = {
  startAtLogin: boolean;
  startMinimized: boolean;
  notifications: boolean;
  logLevel: string;
  redactSsid: boolean;
  recheckSeconds: number;
  probeEndpoints: string[];
  sharePresence: boolean;
};

export type FieldKind =
  | "text"
  | "password"
  | "number"
  | "boolean"
  | { select: { value: string; label: string }[] };

export type FieldSchema = {
  key: string;
  label: string;
  kind: FieldKind;
  required: boolean;
  default?: unknown;
  help?: string | null;
};

export type ProviderInfo = {
  id: string;
  displayName: string;
  capabilities: {
    supportsLogout: boolean;
    reportsSessionExpiry: boolean;
    reportsSessionLimit: boolean;
    needsExtraFields: boolean;
    usesHttps: boolean;
  };
  settingsSchema: { fields: FieldSchema[] };
};

export type CredentialStatus = {
  present: boolean;
  username?: string | null;
};

export type WifiNetwork = {
  ssid: string;
  signal?: number | null;
  security?: string | null;
  connected: boolean;
};

export type CurrentWifi = {
  ssid?: string | null;
  ipv4?: string | null;
  gateway?: string | null;
  interface: string;
  isDefaultRoute: boolean;
  vpnActive: boolean;
};

export type UpdateInfo = {
  version: string;
  url: string;
};
