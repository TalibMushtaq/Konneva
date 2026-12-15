import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  scanWifi: vi.fn(),
  currentWifi: vi.fn(),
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
import type { CurrentWifi, ProviderInfo, Status, WifiNetwork } from "../types";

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

const freshWifi: CurrentWifi = {
  ssid: "Fresh Campus",
  ipv4: "192.168.45.20",
  gateway: "192.168.45.1",
  interface: "wlan0",
  isDefaultRoute: true,
  vpnActive: false,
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

  it("fills the current Wi-Fi name and details from the fresh snapshot", async () => {
    mocks.scanWifi.mockResolvedValue([]);
    mocks.getStatus.mockResolvedValue(status);
    mocks.currentWifi.mockResolvedValue({
      ssid: "Campus 5G",
      ipv4: "192.168.150.20",
      gateway: "192.168.150.1",
      interface: "wlan0",
      isDefaultRoute: true,
      vpnActive: false,
    });

    const user = userEvent.setup();
    render(<Wizard providers={[provider]} status={null} onDone={() => {}} />);
    await user.click(screen.getByRole("button", { name: "Continue" }));
    await user.click(await screen.findByRole("button", { name: "Use current Wi-Fi" }));

    expect(await screen.findByDisplayValue("Campus 5G")).toBeInTheDocument();
    expect(screen.getByText(/Confirmed: connected to Campus 5G/)).toBeInTheDocument();
    expect(screen.getAllByText(/interface wlan0/)).not.toHaveLength(0);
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

  it("keeps fresh Wi-Fi details when the background scan returns cached data later", async () => {
    let completeScan!: (networks: WifiNetwork[]) => void;
    mocks.scanWifi.mockReturnValueOnce(new Promise<WifiNetwork[]>((resolve) => {
      completeScan = resolve;
    }));
    mocks.getStatus.mockResolvedValue(status);
    mocks.currentWifi.mockResolvedValue(freshWifi);

    const user = userEvent.setup();
    render(<Wizard providers={[provider]} status={null} onDone={() => {}} />);
    await user.click(screen.getByRole("button", { name: "Continue" }));
    await user.click(screen.getByRole("button", { name: "Use current Wi-Fi" }));
    expect(await screen.findByDisplayValue("Fresh Campus")).toBeInTheDocument();
    await act(async () => {
      completeScan([{ ssid: "Campus", connected: true, signal: null, security: null }]);
    });
    expect(screen.getByLabelText(/Wi-Fi name/)).toHaveValue("Fresh Campus");
    expect(screen.queryByLabelText("Detected Wi-Fi networks")).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Continue" }));
    await user.click(screen.getByRole("button", { name: "Continue" }));
    expect(screen.getByLabelText(/Portal host/)).toHaveValue("192.168.45.1");
  });

  it("ignores a Wi-Fi lookup that finishes after the user leaves the network step", async () => {
    let completeLookup!: (wifi: CurrentWifi) => void;
    mocks.scanWifi.mockResolvedValue([]);
    mocks.getStatus.mockResolvedValue(status);
    mocks.currentWifi.mockReturnValueOnce(new Promise<CurrentWifi>((resolve) => {
      completeLookup = resolve;
    }));

    const user = userEvent.setup();
    render(<Wizard providers={[provider]} status={status} onDone={() => {}} />);
    await user.click(screen.getByRole("button", { name: "Continue" }));
    await user.click(screen.getByRole("button", { name: "Use current Wi-Fi" }));
    await user.click(screen.getByRole("button", { name: "Continue" }));
    await user.click(screen.getByRole("button", { name: "Continue" }));
    await user.click(screen.getByRole("checkbox", { name: /current Wi-Fi gateway/ }));
    const host = screen.getByLabelText(/Portal host/);
    await user.clear(host);
    await user.type(host, "192.168.12.1");

    await act(async () => {
      completeLookup(freshWifi);
    });
    expect(host).toHaveValue("192.168.12.1");
    expect(screen.queryByText(/Using Fresh Campus/)).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Back" }));
    await user.click(screen.getByRole("button", { name: "Back" }));
    expect(screen.getByLabelText(/Wi-Fi name/)).toHaveValue("Campus");
  });
});
