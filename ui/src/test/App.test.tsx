import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  getStatus: vi.fn(),
  startMonitoring: vi.fn(),
  stopMonitoring: vi.fn(),
  loginNow: vi.fn(),
  testLogin: vi.fn(),
  saveCredentials: vi.fn(),
  clearCredentials: vi.fn(),
  credentialStatus: vi.fn(),
  listProfiles: vi.fn(),
  saveProfile: vi.fn(),
  deleteProfile: vi.fn(),
  listProviders: vi.fn(),
  getSettings: vi.fn(),
  setSettings: vi.fn(),
  getAutostart: vi.fn(),
  setAutostart: vi.fn(),
  hyprlandSnippet: vi.fn(),
  getLog: vi.fn(),
  clearLog: vi.fn(),
  retryKeyring: vi.fn(),
  openPortal: vi.fn(),
  quit: vi.fn(),
  setWindowMode: vi.fn(),
  hideWindow: vi.fn(),
  minimizeWindow: vi.fn(),
  checkForUpdate: vi.fn(() => Promise.resolve(null)),
  openReleasePage: vi.fn(),
}));

vi.mock("../api", () => ({
  api: mocks,
  events: {
    onStatus: vi.fn(() => Promise.resolve(() => {})),
    onNotification: vi.fn(() => Promise.resolve(() => {})),
    onNavigate: vi.fn(() => Promise.resolve(() => {})),
    onExpand: vi.fn(() => Promise.resolve(() => {})),
  },
}));

import App from "../App";

const profile = {
  id: "college",
  name: "College Wi-Fi",
  ssid: "COLLEGE_SSID",
  provider: "sophos",
  providerConfig: { portalHost: "192.168.1.1", portalPort: 8090 },
  credentialRef: "college",
  recheckSeconds: 60,
  enabled: true,
};

const provider = {
  id: "sophos",
  displayName: "Sophos Captive Portal",
  capabilities: {
    supportsLogout: false,
    reportsSessionExpiry: false,
    reportsSessionLimit: false,
    needsExtraFields: true,
    usesHttps: false,
  },
  settingsSchema: { fields: [] },
};

const settings = {
  startAtLogin: false,
  startMinimized: true,
  notifications: true,
  logLevel: "info",
  redactSsid: false,
  recheckSeconds: 60,
  probeEndpoints: ["https://a.example/204", "https://b.example/ok"],
  sharePresence: true,
};

describe("App", () => {
  it("renders the dashboard state and network for a configured profile", async () => {
    mocks.getStatus.mockResolvedValue({
      state: "Connected",
      profileId: "college",
      profileName: "College Wi-Fi",
      ssid: "COLLEGE_SSID",
      ipv4: "192.168.1.20",
      gateway: "192.168.1.1",
      vpnActive: false,
      probe: "internet",
      lastLoginMs: Date.now(),
      nextCheckMs: Date.now() + 60000,
      trayAvailable: true,
      trayState: "connected",
      keyring: { backend: "secret-service", status: "ok" },
      setupReason: null,
      message: null,
    });
    mocks.listProfiles.mockResolvedValue([profile]);
    mocks.listProviders.mockResolvedValue([provider]);
    mocks.getSettings.mockResolvedValue(settings);

    render(<App />);

    expect(await screen.findAllByText("COLLEGE_SSID")).not.toHaveLength(0);
    expect(await screen.findAllByText("Connected")).not.toHaveLength(0);
    expect(await screen.findByText("192.168.1.20")).toBeInTheDocument();
  });

  it("shows the invalid-credentials guidance without exposing a password", async () => {
    mocks.getStatus.mockResolvedValue({
      state: "AuthFailed",
      profileId: "college",
      profileName: "College Wi-Fi",
      ssid: "COLLEGE_SSID",
      ipv4: "192.168.1.20",
      gateway: "192.168.1.1",
      vpnActive: false,
      probe: "portal",
      trayAvailable: true,
      trayState: "error",
      keyring: { backend: "secret-service", status: "ok" },
      setupReason: null,
      message: null,
    });
    mocks.listProfiles.mockResolvedValue([profile]);
    mocks.listProviders.mockResolvedValue([provider]);
    mocks.getSettings.mockResolvedValue(settings);

    render(<App />);

    expect(
      await screen.findByText(/will not retry automatically/i),
    ).toBeInTheDocument();
    expect(screen.queryByText(/hunter2/)).toBeNull();
  });
});
