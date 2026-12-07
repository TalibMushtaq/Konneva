import { useEffect, useState } from "react";
import { api } from "../api";
import type { ProviderInfo, Status } from "../types";
import { Banner, Button, Section } from "../components/ui";

export function Help({
  status,
  providers,
}: {
  status: Status | null;
  providers: ProviderInfo[];
}) {
  const [snippet, setSnippet] = useState("");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    api
      .hyprlandSnippet()
      .then(setSnippet)
      .catch(() => setSnippet(""));
  }, []);

  return (
    <div className="stack">
      <header className="page-head">
        <div>
          <p className="eyebrow">Help</p>
          <h1>Troubleshooting</h1>
        </div>
      </header>

      <Banner tone="warning" title="HTTP warning">
        This Sophos portal uses unencrypted HTTP. Your username and password can be read by
        someone on the same network. Konneva shows this warning during setup for a reason.
      </Banner>

      <Section title="Tray icon missing">
        <p>
          Your desktop is not showing StatusNotifier items. GNOME needs the AppIndicator
          extension; KDE and Quickshell normally work. If no tray watcher exists, keep the
          dashboard window open — Konneva never runs silently headless.
        </p>
        <p className="muted small">
          Current tray status: {status?.trayAvailable ? "available" : "unavailable"}.
        </p>
      </Section>

      <Section title="Keyring locked or missing">
        <p>
          Konneva uses Windows Credential Manager or Linux Secret Service. If the keyring is
          locked, unlock it and press Retry in Settings. If no Secret Service exists, use
          session-only credentials; they are never written to disk and disappear on restart.
        </p>
        <p className="muted small">
          Backend: {status?.keyring.backend ?? "unknown"} · status:{" "}
          {status?.keyring.status ?? "unknown"}
        </p>
      </Section>

      <Section title="Autostart on Hyprland / Omarchy">
        <p>
          XDG autostart is not always honoured by a bare Hyprland session. Add this line to your
          compositor config:
        </p>
        <pre className="snippet">{snippet || "exec-once = /path/to/konneva --autostart"}</pre>
        <div className="inline-actions">
          <Button
            onClick={() => {
              navigator.clipboard?.writeText(snippet);
              setCopied(true);
            }}
            disabled={!snippet}
          >
            {copied ? "Copied" : "Copy snippet"}
          </Button>
        </div>
      </Section>

      <Section title="Windows SmartScreen">
        <p>
          Until the release is signed, Windows may show “Windows protected your PC”. Only
          run a build whose SHA-256 matches the published checksum; the release notes state
          the signing status honestly.
        </p>
      </Section>

      <Section title="Supported providers">
        <table className="table">
          <thead>
            <tr>
              <th>Provider</th>
              <th>HTTPS</th>
              <th>Session expiry</th>
              <th>Session limit</th>
            </tr>
          </thead>
          <tbody>
            {providers.map((provider) => (
              <tr key={provider.id}>
                <td>{provider.displayName}</td>
                <td>{provider.capabilities.usesHttps ? "yes" : "no"}</td>
                <td>{provider.capabilities.reportsSessionExpiry ? "yes" : "no"}</td>
                <td>{provider.capabilities.reportsSessionLimit ? "yes" : "no"}</td>
              </tr>
            ))}
          </tbody>
        </table>
        <p className="muted small">
          Only providers compiled into this build appear here. v1 ships Sophos only.
        </p>
      </Section>

      <Section title="Privacy">
        <p>
          Konneva has no account and never sends credentials to the cloud. Connectivity
          probes contact the configured third-party endpoints without credentials; the
          default list is in Settings. Anonymous presence sends only a random install ID,
          platform and version while connected; disable it in Settings. Logs stay on this
          machine and are redacted.
        </p>
      </Section>
    </div>
  );
}
