import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  setSettings: vi.fn(),
  setAutostart: vi.fn(),
  retryKeyring: vi.fn(),
}));

vi.mock("../api", () => ({ api: mocks }));

import { Settings } from "../screens/Settings";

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

describe("Settings", () => {
  it("rejects a recheck interval below 30 seconds without saving", async () => {
    const user = userEvent.setup();
    render(<Settings settings={settings} keyring={null} onSaved={() => {}} onKeyring={() => {}} />);

    const recheck = screen.getByLabelText(/Recheck interval/);
    await user.clear(recheck);
    await user.type(recheck, "5");
    await user.click(screen.getByRole("button", { name: "Save settings" }));

    expect(
      await screen.findByText("Recheck interval must be at least 30 seconds."),
    ).toBeInTheDocument();
    expect(mocks.setSettings).not.toHaveBeenCalled();
  });

  it("rejects fewer than two probe endpoints", async () => {
    const user = userEvent.setup();
    render(<Settings settings={settings} keyring={null} onSaved={() => {}} onKeyring={() => {}} />);

    const endpoints = screen.getByLabelText(/One URL per line/);
    await user.clear(endpoints);
    await user.type(endpoints, "https://only.example/204");
    await user.click(screen.getByRole("button", { name: "Save settings" }));

    expect(await screen.findByText("Use at least two probe endpoints.")).toBeInTheDocument();
    expect(mocks.setSettings).not.toHaveBeenCalled();
  });
});
