import { describe, expect, it } from "vitest";
import { guidance, stateLabel, stateTone } from "../lib/guidance";

const base = {
  state: "Connected",
  vpnActive: false,
  trayAvailable: true,
  trayState: "connected",
  keyring: { backend: "secret-service", status: "ok" as const },
};

describe("guidance", () => {
  it("maps known states to labels and tones", () => {
    expect(stateLabel("AuthFailed")).toBe("Sign-in failed");
    expect(stateTone("Connected")).toBe("ok");
    expect(stateTone("AuthFailed")).toBe("bad");
  });

  it("keeps the HTTP/VPN safety message explicit", () => {
    const hint = guidance({ ...base, vpnActive: true });
    expect(hint?.title).toBe("VPN is active");
    expect(hint?.tone).toBe("warning");
  });

  it("explains invalid credentials without blaming the network", () => {
    const hint = guidance({ ...base, state: "AuthFailed" });
    expect(hint?.title).toBe("The portal rejected the credentials");
    expect(hint?.body).toContain("will not retry automatically");
  });
});
