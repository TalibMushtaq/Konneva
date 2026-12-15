import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  saveProfile: vi.fn(),
  deleteProfile: vi.fn(),
  currentWifi: vi.fn(),
}));

vi.mock("../api", () => ({ api: mocks }));

import { Networks } from "../screens/Networks";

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
  settingsSchema: {
    fields: [
      {
        key: "portalHost",
        label: "Portal host",
        kind: "text" as const,
        required: true,
      },
      {
        key: "portalPort",
        label: "Portal port",
        kind: "number" as const,
        required: false,
        default: 8090,
      },
    ],
  },
};

describe("Networks", () => {
  it("renders provider schema fields when adding a profile", async () => {
    const user = userEvent.setup();
    render(
      <Networks
        profiles={[]}
        providers={[provider]}
        status={null}
        onSaved={() => {}}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Add profile" }));

    expect(screen.getByLabelText(/Portal host/)).toBeInTheDocument();
    expect(screen.getByLabelText(/Portal port/)).toBeInTheDocument();
    expect(screen.getByLabelText(/SSID/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Use current Wi-Fi" })).toBeInTheDocument();
  });

  it("fills SSID and details from the current connection", async () => {
    mocks.currentWifi.mockResolvedValue({
      ssid: "Campus 5G",
      ipv4: "192.168.150.20",
      gateway: "192.168.150.1",
      interface: "wlan0",
      isDefaultRoute: true,
      vpnActive: false,
    });
    const user = userEvent.setup();
    render(
      <Networks
        profiles={[]}
        providers={[provider]}
        status={null}
        onSaved={() => {}}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Add profile" }));
    await user.click(screen.getByRole("button", { name: "Use current Wi-Fi" }));

    expect(await screen.findByDisplayValue("Campus 5G")).toBeInTheDocument();
    expect(screen.getByText(/IPv4 192\.168\.150\.20/)).toBeInTheDocument();
    expect(screen.getByText(/gateway 192\.168\.150\.1/)).toBeInTheDocument();
  });

  it("keeps the typed SSID when current Wi-Fi cannot be read", async () => {
    mocks.currentWifi.mockResolvedValue({
      ssid: null,
      ipv4: null,
      gateway: null,
      interface: "wlan0",
      isDefaultRoute: false,
      vpnActive: false,
    });
    const user = userEvent.setup();
    render(
      <Networks
        profiles={[]}
        providers={[provider]}
        status={null}
        onSaved={() => {}}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Add profile" }));
    const input = screen.getByLabelText(/SSID/);
    await user.type(input, "My Campus");
    await user.click(screen.getByRole("button", { name: "Use current Wi-Fi" }));

    expect(await screen.findByText(/No readable Wi-Fi connection/)).toBeInTheDocument();
    expect(input).toHaveValue("My Campus");
  });

  const currentWifi = {
    ssid: "Fresh Campus",
    ipv4: "192.168.45.20",
    gateway: "192.168.45.1",
    interface: "wlan0",
    isDefaultRoute: true,
    vpnActive: false,
  };

  function pendingLookup() {
    let complete!: (value: typeof currentWifi) => void;
    mocks.currentWifi.mockReturnValueOnce(new Promise<typeof currentWifi>((resolve) => {
      complete = resolve;
    }));
    return () => act(async () => {
      complete(currentWifi);
    });
  }

  it("applies a delayed lookup without losing newer display-name and host edits", async () => {
    const resolve = pendingLookup();
    const user = userEvent.setup();
    render(<Networks profiles={[]} providers={[provider]} status={null} onSaved={() => {}} />);

    await user.click(screen.getByRole("button", { name: "Add profile" }));
    await user.click(screen.getByRole("button", { name: "Use current Wi-Fi" }));
    const name = screen.getByLabelText("Display name");
    const host = screen.getByLabelText("Portal host");
    await user.clear(name);
    await user.type(name, "My profile");
    await user.clear(host);
    await user.type(host, "192.168.12.1");
    await resolve();

    expect(screen.getByLabelText(/SSID/)).toHaveValue("Fresh Campus");
    expect(name).toHaveValue("My profile");
    expect(host).toHaveValue("192.168.12.1");
  });

  it("discards a delayed lookup after the editor is canceled", async () => {
    const resolve = pendingLookup();
    const user = userEvent.setup();
    render(<Networks profiles={[]} providers={[provider]} status={null} onSaved={() => {}} />);

    await user.click(screen.getByRole("button", { name: "Add profile" }));
    await user.click(screen.getByRole("button", { name: "Use current Wi-Fi" }));
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    await resolve();

    expect(screen.queryByLabelText(/SSID/)).not.toBeInTheDocument();
  });
});
