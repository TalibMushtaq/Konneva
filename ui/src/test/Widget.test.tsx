import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  getLog: vi.fn(),
  getAutostart: vi.fn(),
  setAutostart: vi.fn(),
  getSettings: vi.fn(),
  setSettings: vi.fn(),
}));

vi.mock("../api", () => ({ api: mocks }));

import { Widget } from "../Widget";
import type { Profile, Status } from "../types";

const profile: Profile = {
  id: "college",
  name: "College Wi-Fi",
  ssid: "COLLEGE_SSID",
  provider: "sophos",
  providerConfig: {},
  credentialRef: "college",
  recheckSeconds: 60,
  enabled: true,
};

const connected: Status = {
  state: "Connected",
  profileId: "college",
  profileName: "College Wi-Fi",
  ssid: "COLLEGE_SSID",
  ipv4: "192.168.1.20",
  gateway: "192.168.1.1",
  vpnActive: false,
  probe: "internet",
  lastLoginMs: Date.parse("2026-12-07T09:42:00"),
  trayAvailable: true,
  trayState: "connected",
  keyring: { backend: "secret-service", status: "ok" },
};

function props(status: Status | null = connected, profiles: Profile[] = [profile]) {
  return {
    status,
    profiles,
    onExpand: vi.fn(),
    onHide: vi.fn(),
    onLogin: vi.fn(),
    onStart: vi.fn(),
    onStop: vi.fn(),
    onOpenPortal: vi.fn(),
    onCredentials: vi.fn(),
    onSetup: vi.fn(),
    onKeyring: vi.fn(),
    onSettingsChanged: vi.fn(),
  };
}

describe("Widget", () => {
  it("shows the compact connected state and logs in again", async () => {
    const handlers = props();
    render(<Widget {...handlers} />);

    expect(screen.getByRole("heading", { name: "Connected" })).toBeInTheDocument();
    expect(screen.getAllByText("College Wi-Fi").length).toBeGreaterThan(0);
    expect(screen.getByText("COLLEGE_SSID")).toBeInTheDocument();
    expect(screen.getByText("192.168.1.20")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: /log in again/i }));
    expect(handlers.onLogin).toHaveBeenCalledOnce();
  });

  it("sends a rejected login to the credential editor", async () => {
    const handlers = props({
      ...connected,
      state: "AuthFailed",
      message: "The portal rejected the credentials",
    });
    render(<Widget {...handlers} />);

    expect(screen.getByRole("heading", { name: "Login rejected" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: /update login/i }));
    expect(handlers.onCredentials).toHaveBeenCalledOnce();
  });

  it("offers setup when no profile exists", async () => {
    const handlers = props(null, []);
    render(<Widget {...handlers} />);

    await userEvent.click(screen.getByRole("button", { name: /set up a network/i }));
    expect(handlers.onSetup).toHaveBeenCalledOnce();
  });

  it("opens the networks panel without leaving the widget", async () => {
    mocks.getLog.mockResolvedValue([]);
    mocks.getAutostart.mockResolvedValue(false);
    const handlers = props();
    render(<Widget {...handlers} />);

    await userEvent.click(screen.getByRole("tab", { name: "Networks" }));
    expect(screen.getByRole("button", { name: /add network/i })).toBeInTheDocument();
    expect(screen.getByText("Active")).toBeInTheDocument();
    expect(handlers.onExpand).not.toHaveBeenCalled();
  });
});
