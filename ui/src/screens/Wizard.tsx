import { useEffect, useMemo, useState } from "react";
import { api } from "../api";
import { ssidMatches } from "../lib/ssid";
import type { Profile, ProviderInfo, Status, WifiNetwork } from "../types";
import { Banner, Button, Field, Section } from "../components/ui";

const DEFAULT_PORTAL_HOST = "192.168.150.1";
const DEFAULT_RECHECK_SECONDS = 300;

const STEPS = [
  "Welcome",
  "Network",
  "Provider",
  "Portal",
  "Credentials",
  "HTTP warning",
  "Test login",
  "Start at login",
  "Done",
];

function configFromProvider(provider: ProviderInfo | undefined): Record<string, unknown> {
  const config: Record<string, unknown> = {};
  for (const field of provider?.settingsSchema.fields ?? []) {
    config[field.key] =
      field.default ?? (field.kind === "boolean" ? false : field.kind === "number" ? 0 : "");
  }
  return config;
}

export function Wizard({
  providers,
  status,
  onDone,
  onCancel,
}: {
  providers: ProviderInfo[];
  status: Status | null;
  onDone: () => void;
  onCancel?: () => void;
}) {
  const [step, setStep] = useState(0);
  const [ssid, setSsid] = useState(status?.ssid ?? "");
  const [name, setName] = useState(status?.ssid ? `${status.ssid} login` : "College Wi-Fi");
  const [providerId, setProviderId] = useState(providers[0]?.id ?? "sophos");
  const [host, setHost] = useState(status?.gateway || DEFAULT_PORTAL_HOST);
  const [port, setPort] = useState(8090);
  const [followGateway, setFollowGateway] = useState(true);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [httpAccepted, setHttpAccepted] = useState(false);
  const [startAtLogin, setStartAtLogin] = useState(false);
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [gateway, setGateway] = useState(status?.gateway ?? "");
  const [networks, setNetworks] = useState<WifiNetwork[]>([]);
  const [scanning, setScanning] = useState(false);
  const [scanError, setScanError] = useState<string | null>(null);
  const [connectionChecked, setConnectionChecked] = useState(Boolean(status?.ssid));
  const [hostTouched, setHostTouched] = useState(false);

  useEffect(() => {
    if (!hostTouched) {
      setHost(status?.gateway || DEFAULT_PORTAL_HOST);
      setGateway(status?.gateway ?? "");
    }
  }, [status?.gateway, hostTouched]);

  const refreshScan = async () => {
    setScanning(true);
    setScanError(null);
    try {
      const [found, latest] = await Promise.all([api.scanWifi(), api.getStatus()]);
      setNetworks(found);
      setGateway(latest.gateway ?? "");
      if (!hostTouched) setHost(latest.gateway || DEFAULT_PORTAL_HOST);

      const current = found.find((network) => network.connected);
      if (current && !ssid.trim()) {
        setSsid(current.ssid);
        setName(`${current.ssid} login`);
        setConnectionChecked(true);
      } else if (current && ssidMatches(ssid.trim(), current.ssid)) {
        setConnectionChecked(true);
      }
    } catch (reason) {
      setScanError(String(reason));
    } finally {
      setScanning(false);
    }
  };

  useEffect(() => {
    if (step === 1) {
      void refreshScan();
    }
    // Refresh only when the network step is opened.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [step]);

  const selectNetwork = (network: WifiNetwork) => {
    setSsid(network.ssid);
    setName(`${network.ssid} login`);
    setConnectionChecked(network.connected);
    setError(null);
    setMessage(null);
  };

  const checkConnection = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const latest = await api.getStatus();
      let found: WifiNetwork[] = [];
      try {
        found = await api.scanWifi();
        setNetworks(found);
      } catch (reason) {
        // The status snapshot is still authoritative if the scan command fails.
        setScanError(String(reason));
      }
      setGateway(latest.gateway ?? "");
      if (!hostTouched) setHost(latest.gateway || DEFAULT_PORTAL_HOST);

      const target = ssid.trim();
      const current = found.find((network) => network.connected);
      const connected =
        (latest.ssid !== null && latest.ssid !== undefined && ssidMatches(target, latest.ssid)) ||
        (current !== undefined && ssidMatches(target, current.ssid));
      if (!connected) {
        setConnectionChecked(false);
        throw new Error(
          `Not connected to ${target || "the selected network"}. You are on ${
            latest.ssid ?? current?.ssid ?? "no Wi-Fi network"
          }. Join it from your system Wi-Fi menu, then check again.`,
        );
      }
      setConnectionChecked(true);
      setMessage(
        `Connected to ${target}. Portal host ${
          latest.gateway || host || DEFAULT_PORTAL_HOST
        }.`,
      );
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  const connectedNetwork = networks.find((network) => network.connected);
  const currentSsid = status?.ssid || connectedNetwork?.ssid || "";
  const currentGateway = gateway || status?.gateway || "";

  const provider = useMemo(
    () => providers.find((item) => item.id === providerId),
    [providers, providerId],
  );
  const profileId = useMemo(() => {
    const base = ssid.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
    return base || "college";
  }, [ssid]);

  const profile = (): Profile => {
    const config = configFromProvider(provider);
    config.portalHost = followGateway
      ? gateway || status?.gateway || host.trim() || DEFAULT_PORTAL_HOST
      : host.trim() || DEFAULT_PORTAL_HOST;
    config.portalPort = port;
    config.useGateway = followGateway;
    return {
      id: profileId,
      name: name.trim() || "College Wi-Fi",
      ssid: ssid.trim(),
      provider: providerId,
      providerConfig: config,
      credentialRef: profileId,
      recheckSeconds: DEFAULT_RECHECK_SECONDS,
      enabled: true,
    };
  };

  const applyStartAtLogin = async () => {
    const current = await api.getSettings();
    await api.setSettings({ ...current, startAtLogin });
  };

  const saveSetup = async () => {
    if (!username.trim() || !password) {
      throw new Error("Enter the username and password.");
    }
    await api.saveProfile(profile());
    await api.saveCredentials(profileId, username.trim(), password);
    await applyStartAtLogin();
    setSaved(true);
    setPassword("");
  };

  const finish = async () => {
    setBusy(true);
    setError(null);
    try {
      if (!saved) {
        await saveSetup();
      } else {
        // The optional test step may have saved before the start-at-login choice.
        await applyStartAtLogin();
      }
      await api.startMonitoring();
      onDone();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  const test = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      if (!saved) await saveSetup();
      await api.startMonitoring();
      await api.testLogin();
      setMessage("One test attempt started. Watch the state on the dashboard.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  const next = () => {
    setError(null);
    if (step === 1 && !ssid.trim()) {
      setError("Choose or enter the Wi-Fi SSID.");
      return;
    }
    if (step === 1 && !connectionChecked) {
      setError(
        `Connect this computer to ${ssid.trim()} first, then click “Check connection”.`,
      );
      return;
    }
    if (step === 3 && !host.trim() && !followGateway) {
      setError("Enter the portal host (usually the gateway).");
      return;
    }
    if (step === 4 && (!username.trim() || !password)) {
      setError("Enter the username and password.");
      return;
    }
    if (step === 5 && !httpAccepted) {
      setError("You must accept the HTTP warning to continue.");
      return;
    }
    setStep((value) => Math.min(value + 1, STEPS.length - 1));
  };

  return (
    <div className="wizard">
      <header className="wizard-head">
        <p className="eyebrow">Setup · step {step + 1} of {STEPS.length}</p>
        <h1>{STEPS[step]}</h1>
        <div className="wizard-progress" aria-hidden="true">
          {STEPS.map((label, index) => (
            <span key={label} className={index <= step ? "done" : ""} />
          ))}
        </div>
      </header>

      {error ? <Banner tone="error">{error}</Banner> : null}
      {message ? <Banner tone="success">{message}</Banner> : null}

      <Section title={STEPS[step]}>
        {step === 0 ? (
          <div className="stack">
            <p>
              Konneva keeps this computer signed in to a captive-portal Wi-Fi network. It
              detects the configured SSID, checks whether real internet access exists, and
              sends exactly one login attempt when the portal asks.
            </p>
            <p className="muted">
              It never bypasses the firewall, keeps a session alive artificially, or sends
              credentials to a network you did not configure.
            </p>
            <Banner tone="warning" title="HTTP risk">
              The Sophos portal on this network uses unencrypted HTTP. Credentials can be read
              by someone on the same network. You will be asked to accept this explicitly.
            </Banner>
          </div>
        ) : null}

        {step === 1 ? (
          <div className="stack">
            <Banner tone="info" title="Current connection">
              {currentSsid
                ? `Connected to ${currentSsid} · gateway ${currentGateway || "unknown"}.`
                : "No Wi-Fi connection detected. Join a network from your system Wi-Fi menu."}
            </Banner>

            <div className="inline-actions">
              <Button onClick={refreshScan} disabled={scanning || busy}>
                {scanning ? "Scanning…" : "Scan Wi-Fi networks"}
              </Button>
              <Button onClick={checkConnection} disabled={busy || !ssid.trim()}>
                Check connection
              </Button>
            </div>

            {scanError ? (
              <Banner tone="warning" title="Scan failed">
                {scanError}. Enter the SSID manually if you already know it.
              </Banner>
            ) : null}

            {networks.length > 0 ? (
              <div className="wifi-scan" aria-label="Detected Wi-Fi networks">
                {networks.map((network) => (
                  <button
                    key={network.ssid}
                    type="button"
                    className={`wifi-scan-row${network.ssid === ssid ? " selected" : ""}`}
                    onClick={() => selectNetwork(network)}
                  >
                    <span>
                      <strong>{network.ssid}</strong>
                      {network.connected ? <em>Connected</em> : null}
                    </span>
                    <span className="muted small">
                      {network.security ?? "Open"}
                      {network.signal != null ? ` · ${network.signal}%` : ""}
                    </span>
                  </button>
                ))}
              </div>
            ) : (
              <p className="muted small">
                {scanning ? "Looking for networks…" : "No networks listed yet. Scan again."}
              </p>
            )}

            <div className="grid-2">
              <Field
                label="Wi-Fi SSID"
                help="Band variants such as “5G” or “(T)” match automatically. The computer must be connected to it."
              >
                <input
                  value={ssid}
                  onChange={(event) => {
                    setSsid(event.target.value);
                    setConnectionChecked(false);
                  }}
                />
              </Field>
              <Field label="Profile name">
                <input value={name} onChange={(event) => setName(event.target.value)} />
              </Field>
            </div>

            <Banner tone={connectionChecked ? "success" : "warning"}>
              {connectionChecked
                ? `Confirmed: connected to ${ssid}.`
                : `Join ${ssid || "the selected network"} from your system Wi-Fi menu, then click “Check connection”. Konneva cannot enter your Wi-Fi password.`}
            </Banner>
          </div>
        ) : null}

        {step === 2 ? (
          <div className="stack">
            <Field label="Provider">
              <select
                value={providerId}
                onChange={(event) => setProviderId(event.target.value)}
              >
                {providers.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.displayName}
                  </option>
                ))}
              </select>
            </Field>
            <p className="muted small">
              Detection may suggest a provider, but Konneva never auto-picks one. v1 ships
              Sophos only.
            </p>
          </div>
        ) : null}

        {step === 3 ? (
          <div className="stack">
            <label className="check">
              <input
                type="checkbox"
                checked={followGateway}
                onChange={(event) => {
                  setFollowGateway(event.target.checked);
                  if (event.target.checked) {
                    setHost(gateway || status?.gateway || DEFAULT_PORTAL_HOST);
                  }
                }}
              />
              The portal is the current Wi-Fi gateway (recommended)
            </label>
            <div className="grid-2">
              <Field
                label="Portal host"
                help={`Default: ${DEFAULT_PORTAL_HOST}. Usually the current Wi-Fi gateway.`}
              >
                <input
                  value={host}
                  disabled={followGateway}
                  onChange={(event) => {
                    setHostTouched(true);
                    setHost(event.target.value);
                  }}
                />
              </Field>
              <Field label="Portal port">
                <input
                  type="number"
                  value={port}
                  onChange={(event) => setPort(Number(event.target.value))}
                />
              </Field>
            </div>
            <figure className="portal-guide">
              <img
                src="/wifi-portal-host-guide.png"
                alt="Browser address bar on the campus sign-in page. The portal host is the address after http://, for example 192.168.150.1:8090."
              />
              <figcaption>
                On the sign-in page, the portal host is the address shown after{" "}
                <code>http://</code> — for example <code>192.168.150.1:8090</code>. The host
                is the part before the colon. Your campus address may differ; keep
                “current gateway” enabled unless you know it is fixed.
              </figcaption>
            </figure>
            <p className="muted small">
              The campus hands out a different gateway per connection. Following the current
              gateway keeps the profile working after roaming; the SSID must still match.
            </p>
          </div>
        ) : null}

        {step === 4 ? (
          <div className="grid-2">
            <Field label="Username">
              <input
                value={username}
                autoComplete="username"
                onChange={(event) => setUsername(event.target.value)}
              />
            </Field>
            <Field label="Password" help="Write-only; never read back.">
              <input
                type="password"
                value={password}
                autoComplete="current-password"
                onChange={(event) => setPassword(event.target.value)}
              />
            </Field>
            <p className="muted small span-2">
              The OS keyring is preferred. If it is locked or missing, use session-only
              credentials and re-enter them after a restart.
            </p>
          </div>
        ) : null}

        {step === 5 ? (
          <div className="stack">
            <Banner tone="warning" title="Unencrypted HTTP">
              This portal uses HTTP, not HTTPS. Your username and password can be read by
              someone on the same network. Continue only if you accept that risk.
            </Banner>
            <label className="check">
              <input
                type="checkbox"
                checked={httpAccepted}
                onChange={(event) => setHttpAccepted(event.target.checked)}
              />
              I understand and want to continue over HTTP.
            </label>
          </div>
        ) : null}

        {step === 6 ? (
          <div className="stack">
            <p>
              A test login sends one real attempt and may end an existing session on another
              device. It is optional.
            </p>
            <div className="inline-actions">
              <Button onClick={test} disabled={busy || !httpAccepted}>
                Save and test once
              </Button>
            </div>
            {saved ? <Banner tone="success">Profile and credentials saved.</Banner> : null}
          </div>
        ) : null}

        {step === 7 ? (
          <div className="stack">
            <Banner tone="info" title="Recommended">
              Start Konneva automatically so the widget is ready after you sign in.
            </Banner>
            <label className="check">
              <input
                type="checkbox"
                checked={startAtLogin}
                onChange={(event) => setStartAtLogin(event.target.checked)}
              />
              Start Konneva when I sign in
            </label>
            <p className="muted small">
              On Hyprland/Omarchy you may need an additional `exec-once` line; the Help screen
              has the snippet.
            </p>
          </div>
        ) : null}

        {step === 8 ? (
          <div className="stack">
            <p>Setup is complete. Konneva will start monitoring and use the saved profile.</p>
            <dl className="facts">
              <dt>SSID</dt>
              <dd>{ssid}</dd>
              <dt>Portal</dt>
              <dd>
                http://{host}:{port}/
              </dd>
              <dt>Provider</dt>
              <dd>{provider?.displayName ?? providerId}</dd>
              <dt>Start at login</dt>
              <dd>{startAtLogin ? "yes" : "no"}</dd>
            </dl>
          </div>
        ) : null}
      </Section>

      <div className="wizard-actions">
        {step > 0 ? (
          <Button onClick={() => setStep((value) => Math.max(0, value - 1))} disabled={busy}>
            Back
          </Button>
        ) : (
          <span />
        )}
        <div className="inline-actions">
          {onCancel && step === 0 ? <Button onClick={onCancel}>Cancel</Button> : null}
          {step < STEPS.length - 1 ? (
            <Button variant="primary" onClick={next} disabled={busy}>
              Continue
            </Button>
          ) : (
            <Button variant="primary" onClick={finish} disabled={busy}>
              Finish setup
            </Button>
          )}
        </div>
      </div>
    </div>
  );
}
