import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  scanWifi: vi.fn(),
  getStatus: vi.fn(),
  saveProfile: vi.fn(),
  saveCredentials: vi.fn(),
  getSettings: vi.fn(),
  setSettings: vi.fn(),
  startMonitoring: vi.fn(),
  testLogin: vi.fn(),
}));

vi.mock("../api", () => ({ api: mocks }));

import { Wizard } from "../screens/Wizard";
import type { ProviderInfo, Status } from "../types";

const provider: ProviderInfo = {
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

const status: Status = {
  state: "Connected",
  ssid: "Campus",
  ipv4: "192.168.150.20",
  gateway: "192.168.150.1",
  vpnActive: false,
  trayAvailable: true,
  trayState: "connected",
  keyring: { backend: "windows-native", status: "ok" },
};

describe("Wizard", () => {
  it("scans and pre-selects the connected Wi-Fi network", async () => {
    mocks.scanWifi.mockResolvedValue([
      { ssid: "Campus", signal: 82, security: "WPA2", connected: true },
      { ssid: "Guest", signal: 40, security: "Open", connected: false },
    ]);
    mocks.getStatus.mockResolvedValue(status);

    const user = userEvent.setup();
    render(<Wizard providers={[provider]} status={status} onDone={() => {}} />);

    await user.click(screen.getByRole("button", { name: "Continue" }));

    expect(await screen.findByText("Scan Wi-Fi networks")).toBeInTheDocument();
    expect(await screen.findAllByText("Campus")).not.toHaveLength(0);
    expect(screen.getByText(/Confirmed: connected to Campus/)).toBeInTheDocument();
  });

  it("blocks Continue when the selected network is not connected", async () => {
    mocks.scanWifi.mockResolvedValue([
      { ssid: "Campus", signal: 82, security: "WPA2", connected: false },
    ]);
    mocks.getStatus.mockResolvedValue({ ...status, ssid: "Other" });

    const user = userEvent.setup();
    render(<Wizard providers={[provider]} status={null} onDone={() => {}} />);

    await user.click(screen.getByRole("button", { name: "Continue" }));
    await user.click(await screen.findByRole("button", { name: /Campus/ }));
    await user.click(screen.getByRole("button", { name: "Continue" }));

    expect(
      await screen.findByText(/Connect this computer to Campus first/),
    ).toBeInTheDocument();
  });
});
