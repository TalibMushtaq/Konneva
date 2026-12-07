import { useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { api } from "../api";
import type { KeyringStatus, Settings as AppSettings } from "../types";
import { Banner, Button, Field, Section } from "../components/ui";

export function Settings({
  settings,
  keyring,
  onSaved,
  onKeyring,
}: {
  settings: AppSettings | null;
  keyring: KeyringStatus | null;
  onSaved: () => void;
  onKeyring: (status: KeyringStatus) => void;
}) {
  const [draft, setDraft] = useState<AppSettings | null>(settings);
  const [endpoints, setEndpoints] = useState(
    (settings?.probeEndpoints ?? []).join("\n"),
  );
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [version, setVersion] = useState("");

  useEffect(() => {
    getVersion().then(setVersion).catch(() => {});
  }, []);

  useEffect(() => {
    if (settings && !draft) {
      setDraft(settings);
      setEndpoints(settings.probeEndpoints.join("\n"));
    }
  }, [settings, draft]);

  const validate = (candidate: AppSettings): string | null => {
    if (candidate.recheckSeconds < 30) return "Recheck interval must be at least 30 seconds.";
    if (candidate.probeEndpoints.length < 2) return "Use at least two probe endpoints.";
    for (const endpoint of candidate.probeEndpoints) {
      try {
        const url = new URL(endpoint);
        if (!["http:", "https:"].includes(url.protocol)) {
          return `Probe endpoint must use http or https: ${endpoint}`;
        }
      } catch {
        return `Invalid probe endpoint: ${endpoint}`;
      }
    }
    return null;
  };

  const save = async () => {
    if (!draft) return;
    const candidate = {
      ...draft,
      probeEndpoints: endpoints
        .split("\n")
        .map((line) => line.trim())
        .filter(Boolean),
    };
    const invalid = validate(candidate);
    if (invalid) {
      setError(invalid);
      return;
    }

    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      await api.setSettings(candidate);
      const actual = await api.setAutostart(candidate.startAtLogin);
      if (actual !== candidate.startAtLogin) {
        throw new Error("Autostart read-back did not match the requested state.");
      }
      setDraft(candidate);
      setMessage("Settings saved.");
      onSaved();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  if (!draft) {
    return <p className="muted">Loading settings…</p>;
  }

  return (
    <div className="stack">
      <header className="page-head">
        <div>
          <p className="eyebrow">Settings</p>
          <h1>Behaviour</h1>
        </div>
        <div className="inline-actions">
          <Button variant="primary" onClick={save} disabled={busy}>
            Save changes
          </Button>
        </div>
      </header>

      {error ? <Banner tone="error">{error}</Banner> : null}
      {message ? <Banner tone="success">{message}</Banner> : null}

      <Section title="Monitoring">
        <div className="grid-2">
          <Field label="Recheck interval (seconds)" help="Minimum 30 seconds.">
            <input
              type="number"
              min={30}
              value={draft.recheckSeconds}
              onChange={(event) =>
                setDraft({ ...draft, recheckSeconds: Number(event.target.value) })
              }
            />
          </Field>
          <Field label="Start at login">
            <label className="check">
              <input
                type="checkbox"
                checked={draft.startAtLogin}
                onChange={(event) =>
                  setDraft({ ...draft, startAtLogin: event.target.checked })
                }
              />
              Launch Konneva when you sign in
            </label>
          </Field>
          <Field label="Start minimized">
            <label className="check">
              <input
                type="checkbox"
                checked={draft.startMinimized}
                onChange={(event) =>
                  setDraft({ ...draft, startMinimized: event.target.checked })
                }
              />
              Begin in the tray
            </label>
          </Field>
          <Field label="Notifications">
            <label className="check">
              <input
                type="checkbox"
                checked={draft.notifications}
                onChange={(event) =>
                  setDraft({ ...draft, notifications: event.target.checked })
                }
              />
              Show state-change notifications
            </label>
          </Field>
        </div>
      </Section>

      <Section
        title="Probe endpoints"
        subtitle="Credential-free GETs used to distinguish internet from a captive portal."
      >
        <Field label="One URL per line" help="At least two endpoints; http or https only.">
          <textarea
            rows={5}
            value={endpoints}
            onChange={(event) => setEndpoints(event.target.value)}
          />
        </Field>
      </Section>

      <Section title="Logging">
        <div className="grid-2">
          <Field label="Log level">
            <select
              value={draft.logLevel}
              onChange={(event) => setDraft({ ...draft, logLevel: event.target.value })}
            >
              {["error", "warn", "info", "debug", "trace"].map((level) => (
                <option key={level} value={level}>
                  {level}
                </option>
              ))}
            </select>
          </Field>
          <Field label="Redact SSID">
            <label className="check">
              <input
                type="checkbox"
                checked={draft.redactSsid}
                onChange={(event) =>
                  setDraft({ ...draft, redactSsid: event.target.checked })
                }
              />
              Hide the SSID from logs
            </label>
          </Field>
        </div>
      </Section>

      <Section
        title="Privacy"
        subtitle="Anonymous counts only; credentials, SSIDs and portal data are never sent."
      >
        <Field label="Anonymous usage count">
          <label className="check">
            <input
              type="checkbox"
              checked={draft.sharePresence}
              onChange={(event) =>
                setDraft({ ...draft, sharePresence: event.target.checked })
              }
            />
            Send a random install ID and a heartbeat while connected
          </label>
        </Field>
        <p className="muted small">
          This only powers the public “active now” count. Unchecking it stops future heartbeats;
          your saved login is never included.
        </p>
      </Section>

      <Section title="Keyring" subtitle="The password is never read back.">
        <dl className="facts">
          <dt>Backend</dt>
          <dd>{keyring?.backend ?? "unknown"}</dd>
          <dt>Status</dt>
          <dd>{keyring?.status ?? "unknown"}</dd>
          <dt>D-Bus name</dt>
          <dd>{keyring?.dbusName ?? "—"}</dd>
          <dt>Detail</dt>
          <dd>{keyring?.detail ?? "—"}</dd>
        </dl>
        <div className="inline-actions">
          <Button
            onClick={async () => {
              setBusy(true);
              setError(null);
              try {
                onKeyring(await api.retryKeyring());
              } catch (reason) {
                setError(String(reason));
              } finally {
                setBusy(false);
              }
            }}
            disabled={busy}
          >
            Retry keyring
          </Button>
        </div>
      </Section>

      <Section title="About">
        <div className="about-block">
          <strong>Konneva {version ? `v${version}` : "v1.0.0"}</strong>
          <span className="muted small">by Talib Mushtaq</span>
        </div>
      </Section>

      <div className="settings-save-bar">
        <span className="muted small">
          Changes apply after you save. Unsaved edits are not written to disk.
        </span>
        <Button variant="primary" onClick={save} disabled={busy}>
          Save settings
        </Button>
      </div>
    </div>
  );
}
