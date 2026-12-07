import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

vi.mock("../api", () => ({
  api: {
    saveProfile: vi.fn(),
    deleteProfile: vi.fn(),
  },
}));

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
  });
});
