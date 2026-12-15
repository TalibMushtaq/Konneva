import type { Status } from "../types";

export type Guidance = {
  tone: "info" | "warning" | "error" | "success";
  title: string;
  body: string;
};

export function stateLabel(state: string): string {
  const labels: Record<string, string> = {
    Stopped: "Stopped",
    Disconnected: "Not connected",
    ForeignNetwork: "Different network",
    NeedsSetup: "Setup needed",
    Probing: "Checking network",
    PortalDetected: "Sign-in required",
    Authenticating: "Signing in",
    Connected: "Connected",
    AuthFailed: "Sign-in failed",
    Backoff: "Waiting to retry",
    Error: "Needs attention",
  };
  return labels[state] ?? state;
}

export function stateTone(state: string): "ok" | "warn" | "bad" | "idle" {
  switch (state) {
    case "Connected":
      return "ok";
    case "PortalDetected":
    case "Probing":
    case "Authenticating":
    case "Backoff":
      return "warn";
    case "AuthFailed":
    case "Error":
      return "bad";
    default:
      return "idle";
  }
}

export function guidance(status: Status | null): Guidance | null {
  if (!status) return null;

  if (status.vpnActive) {
    return {
      tone: "warning",
      title: "VPN is active",
      body: "Konneva will not send portal credentials while a VPN or WireGuard tunnel is active. Disconnect it, then retry.",
    };
  }

  if (status.keyring.status === "locked") {
    return {
      tone: "warning",
      title: "Credential file is unavailable",
      body: "Open Settings and check credential storage. Konneva will not retry until the store is usable.",
    };
  }
  if (status.keyring.status === "unavailable") {
    return {
      tone: "warning",
      title: "Credential file is unavailable",
      body: "Open Settings and save your login again. Konneva could not access the plaintext credential file.",
    };
  }

  switch (status.setupReason) {
    case "GatewayMismatch":
      return {
        tone: "error",
        title: "The portal address changed",
        body: "You are on the saved SSID, but the gateway no longer matches the profile. Konneva did not send credentials. Review the network profile and retry.",
      };
    case "MissingCredentials":
      return {
        tone: "info",
        title: "Credentials are missing",
        body: "Add a username and password for this profile, then try again.",
      };
    case "MissingProvider":
      return {
        tone: "error",
        title: "Provider not in this build",
        body: "This profile needs a provider that is not compiled in. Update Konneva or choose a different profile.",
      };
    case "VpnActive":
      return {
        tone: "warning",
        title: "VPN is active",
        body: "Konneva did not send credentials because traffic may not use the college Wi-Fi path.",
      };
    case "NetworkUnavailable":
      return {
        tone: "error",
        title: "Could not reach the portal over Wi-Fi",
        body: "Check that Wi-Fi is connected and Ethernet/VPN are not overriding the route, then retry.",
      };
    case "KeyringLocked":
      return {
        tone: "warning",
        title: "Credential file is unavailable",
        body: "Open Settings and check credential storage, then save your login again.",
      };
    case "KeyringUnavailable":
      return {
        tone: "warning",
        title: "Credential file is unavailable",
        body: "Save your login again after checking the app-data folder permissions.",
      };
    default:
      break;
  }

  switch (status.state) {
    case "AuthFailed":
      return {
        tone: "error",
        title: "Login paused",
        body: status.message
          ? `${status.message} Konneva will not retry automatically.`
          : "Konneva will not retry automatically. Edit the saved credentials or log in manually.",
      };
    case "ForeignNetwork":
      return {
        tone: "info",
        title: "This is not a saved network",
        body: "Konneva sends credentials only to profiles that match the SSID and gateway.",
      };
    case "Disconnected":
      return {
        tone: "info",
        title: "Not connected",
        body: "Join the configured Wi-Fi network, then start monitoring.",
      };
    case "Error":
      return {
        tone: "error",
        title: "Needs attention",
        body: status.message ?? "The portal returned something Konneva does not recognize. No credentials were retried.",
      };
    default:
      return status.message
        ? { tone: "info", title: "Status", body: status.message }
        : null;
  }
}

export function formatTime(ms?: number | null): string {
  if (!ms) return "—";
  return new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}
