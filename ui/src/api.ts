import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  CredentialStatus,
  CurrentWifi,
  KeyringStatus,
  Profile,
  ProviderInfo,
  Settings,
  Status,
  UpdateInfo,
  WifiNetwork,
} from "./types";

export const api = {
  getStatus: () => invoke<Status>("get_status"),
  currentWifi: () => invoke<CurrentWifi | null>("current_wifi"),
  scanWifi: () => invoke<WifiNetwork[]>("scan_wifi"),
  checkForUpdate: () => invoke<UpdateInfo | null>("check_for_update"),
  openReleasePage: (version: string) =>
    invoke<void>("open_release_page", { version }),
  startMonitoring: () => invoke<void>("start_monitoring"),
  stopMonitoring: () => invoke<void>("stop_monitoring"),
  loginNow: () => invoke<void>("login_now"),
  testLogin: () => invoke<void>("test_login"),
  saveCredentials: (profileId: string, username: string, password: string) =>
    invoke<void>("save_credentials", { profileId, username, password }),
  clearCredentials: (profileId: string) =>
    invoke<void>("clear_credentials", { profileId }),
  credentialStatus: (profileId: string) =>
    invoke<CredentialStatus>("get_credential_status", { profileId }),
  listProfiles: () => invoke<Profile[]>("list_profiles"),
  saveProfile: (profile: Profile) => invoke<Profile[]>("save_profile", { profile }),
  deleteProfile: (profileId: string) =>
    invoke<Profile[]>("delete_profile", { profileId }),
  listProviders: () => invoke<ProviderInfo[]>("list_providers"),
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (settings: Settings) => invoke<Settings>("set_settings", { settings }),
  getAutostart: () => invoke<boolean>("get_autostart"),
  setAutostart: (enabled: boolean) =>
    invoke<boolean>("set_autostart", { enabled }),
  hyprlandSnippet: () => invoke<string>("get_hyprland_snippet"),
  getLog: () => invoke<string[]>("get_log"),
  clearLog: () => invoke<void>("clear_log"),
  retryKeyring: () => invoke<KeyringStatus>("retry_keyring"),
  openPortal: (profileId: string) => invoke<void>("open_portal", { profileId }),
  quit: () => invoke<void>("quit"),
  setWindowMode: (expanded: boolean) =>
    invoke<void>("set_window_mode", { expanded }),
  hideWindow: () => invoke<void>("hide_window"),
  minimizeWindow: () => invoke<void>("minimize_window"),
};

export const events = {
  onStatus: (handler: (status: Status) => void) =>
    listen<Status>("konneva://status", (event) => handler(event.payload)),
  onNotification: (handler: (message: string) => void) =>
    listen<string>("konneva://notification", (event) => handler(event.payload)),
  onNavigate: (handler: (screen: string) => void) =>
    listen<string>("konneva://navigate", (event) => handler(event.payload)),
  onExpand: (handler: (expanded: boolean) => void) =>
    listen<boolean>("konneva://expand", (event) => handler(event.payload)),
};
