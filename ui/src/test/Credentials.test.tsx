import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  saveCredentials: vi.fn(),
  clearCredentials: vi.fn(),
  credentialStatus: vi.fn(),
  testLogin: vi.fn(),
}));

vi.mock("../api", () => ({ api: mocks }));

import { Credentials } from "../screens/Credentials";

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

const status = {
  state: "Connected",
  vpnActive: false,
  trayAvailable: true,
  trayState: "connected",
  keyring: { backend: "secret-service", status: "ok" as const },
};

describe("Credentials", () => {
  it("masks the password, shows it on request, and clears it after save", async () => {
    mocks.credentialStatus.mockResolvedValue({ present: true, username: "student" });
    mocks.saveCredentials.mockResolvedValue(undefined);

    const user = userEvent.setup();
    render(<Credentials profiles={[profile]} status={status} onChanged={() => {}} />);

    const username = await screen.findByDisplayValue("student");
    expect(username).toBeInTheDocument();

    const password = screen.getByPlaceholderText("password");
    expect(password).toHaveAttribute("type", "password");

    await user.click(screen.getByRole("button", { name: "Show password" }));
    expect(screen.getByPlaceholderText("password")).toHaveAttribute("type", "text");
    await user.click(screen.getByRole("button", { name: "Hide password" }));

    await user.type(screen.getByPlaceholderText("password"), "hunter2");
    await user.click(screen.getByRole("button", { name: "Save credentials" }));

    await waitFor(() =>
      expect(mocks.saveCredentials).toHaveBeenCalledWith("college", "student", "hunter2"),
    );
    expect(screen.getByPlaceholderText("password")).toHaveValue("");
    expect(screen.queryByDisplayValue("hunter2")).toBeNull();
  });
});
