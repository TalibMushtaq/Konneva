import type { Profile, Status } from "../types";
import { formatTime, guidance } from "../lib/guidance";
import { Banner, Button, Section, StateChip } from "../components/ui";

export function Dashboard({
  status,
  profiles,
  busy,
  onStart,
  onStop,
  onLogin,
  onOpenPortal,
  onSetup,
  onCredentials,
}: {
  status: Status | null;
  profiles: Profile[];
  busy: boolean;
  onStart: () => void;
  onStop: () => void;
  onLogin: () => void;
  onOpenPortal: () => void;
  onSetup: () => void;
  onCredentials: () => void;
}) {
  const hint = guidance(status);
  const profileId = status?.profileId ?? profiles[0]?.id;
  const running = status ? status.state !== "Stopped" : false;

  return (
    <div className="stack">
      <header className="page-head">
        <div>
          <p className="eyebrow">Dashboard</p>
          <h1>{status ? status.profileName ?? "Konneva" : "Konneva"}</h1>
        </div>
        {status ? <StateChip state={status.state} /> : null}
      </header>

      {hint ? (
        <Banner tone={hint.tone} title={hint.title}>
          {hint.body}
          <div className="inline-actions">
            {status?.state === "AuthFailed" ? (
              <Button onClick={onCredentials}>Edit credentials</Button>
            ) : null}
            {status?.setupReason === "MissingCredentials" ? (
              <Button onClick={onCredentials}>Add credentials</Button>
            ) : null}
            {profiles.length === 0 ? <Button onClick={onSetup}>Set up a network</Button> : null}
          </div>
        </Banner>
      ) : null}

      {status && status.keyring.status !== "ok" ? (
        <Banner tone="warning" title={`Credential storage: ${status.keyring.status}`}>
          {status.keyring.detail ??
            "Open Settings to check credential storage before the next login."}
        </Banner>
      ) : null}

      <Section title="Network" subtitle="What Konneva currently sees.">
        <dl className="facts">
          <dt>State</dt>
          <dd>{status?.state ?? "loading"}</dd>
          <dt>Profile</dt>
          <dd>{status?.profileName ?? "none"}</dd>
          <dt>Wi-Fi name (SSID)</dt>
          <dd>{status?.ssid ?? "not connected"}</dd>
          <dt>IPv4</dt>
          <dd>{status?.ipv4 ?? "—"}</dd>
          <dt>Gateway</dt>
          <dd>{status?.gateway ?? "—"}</dd>
          <dt>Internet probe</dt>
          <dd>{status?.probe ?? "not run"}</dd>
          <dt>Last login</dt>
          <dd>{formatTime(status?.lastLoginMs)}</dd>
          <dt>Next check</dt>
          <dd>{formatTime(status?.nextCheckMs)}</dd>
          <dt>Credential storage</dt>
          <dd>
            {status ? `${status.keyring.backend} · ${status.keyring.status}` : "checking"}
          </dd>
          <dt>Tray</dt>
          <dd>{status?.trayAvailable ? "available" : "unavailable"}</dd>
        </dl>
      </Section>

      <Section title="Actions" subtitle="One attempt at a time; no hidden retries.">
        <div className="inline-actions">
          {running ? (
            <Button onClick={onStop} disabled={busy}>
              Stop monitoring
            </Button>
          ) : (
            <Button variant="primary" onClick={onStart} disabled={busy}>
              Start monitoring
            </Button>
          )}
          <Button variant="primary" onClick={onLogin} disabled={busy || profiles.length === 0}>
            Log in now
          </Button>
          <Button
            onClick={onOpenPortal}
            disabled={!profileId}
            ariaLabel="Open the portal in the system browser"
          >
            Open portal
          </Button>
          <Button onClick={onCredentials} disabled={!profileId}>
            Credentials
          </Button>
        </div>
        <p className="muted small">
          “Log in now” sends exactly one attempt with the saved credentials. Konneva never
          retries a rejected password automatically.
        </p>
      </Section>

      {profiles.length === 0 ? (
        <Banner tone="info" title="No network profile yet">
          Add the college SSID, portal address and credentials to start monitoring.
          <div className="inline-actions">
            <Button variant="primary" onClick={onSetup}>
              Start setup
            </Button>
          </div>
        </Banner>
      ) : null}
    </div>
  );
}
