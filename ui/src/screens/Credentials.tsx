import { useEffect, useState } from "react";
import { api } from "../api";
import type { Profile, Status } from "../types";
import { Banner, Button, Field, Section } from "../components/ui";

export function Credentials({
  profiles,
  status,
  onChanged,
}: {
  profiles: Profile[];
  status: Status | null;
  onChanged: () => void;
}) {
  const [profileId, setProfileId] = useState(profiles[0]?.id ?? "");
  const [present, setPresent] = useState(false);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    if (!profileId && profiles[0]) setProfileId(profiles[0].id);
  }, [profiles, profileId]);

  useEffect(() => {
    if (!profileId) return;
    let cancelled = false;
    api
      .credentialStatus(profileId)
      .then((result) => {
        if (cancelled) return;
        setPresent(result.present);
        setUsername(result.username ?? "");
        setPassword("");
      })
      .catch((reason: unknown) => setError(String(reason)));
    return () => {
      cancelled = true;
    };
  }, [profileId]);

  const selected = profiles.find((profile) => profile.id === profileId);
  const sessionOnly =
    status?.keyring.backend === "session-memory" || status?.keyring.status !== "ok";

  const run = async (action: () => Promise<unknown>, success: string) => {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      await action();
      setMessage(success);
      onChanged();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  const save = async () => {
    if (!selected) {
      setError("Choose a profile first.");
      return;
    }
    if (!username.trim()) {
      setError("Username is required.");
      return;
    }
    if (!password) {
      setError("Enter the password to save it.");
      return;
    }
    await run(async () => {
      await api.saveCredentials(profileId, username.trim(), password);
      setPresent(true);
      // The password is deliberately not read back or retained in state.
      setPassword("");
      setShowPassword(false);
    }, "Credentials saved and verified by read-back.");
  };

  return (
    <div className="stack">
      <header className="page-head">
        <div>
          <p className="eyebrow">Credentials</p>
          <h1>Account</h1>
        </div>
      </header>

      {sessionOnly ? (
        <Banner tone="warning" title="Session-only mode">
          The system keyring is not available ({status?.keyring.backend ?? "unknown"}). You can
          still save for this session, but the password must be entered again after a restart.
        </Banner>
      ) : present ? (
        <Banner tone="success" title="Login saved">
          {username ? `Saved username: ${username}. ` : "A saved login is present. "}
          The password is stored in {status?.keyring.backend ?? "the OS keyring"} and is
          write-only, so it is never displayed here.
        </Banner>
      ) : (
        <Banner tone="success" title="System keyring active">
          {status?.keyring.backend ?? "OS keyring"} stores the credential. Saves are verified by
          reading the entry back.
        </Banner>
      )}

      {error ? <Banner tone="error">{error}</Banner> : null}
      {message ? <Banner tone="success">{message}</Banner> : null}

      <Section title="Saved login" subtitle="The password is write-only.">
        <Field label="Profile">
          <select value={profileId} onChange={(event) => setProfileId(event.target.value)}>
            {profiles.length === 0 ? <option value="">No profiles</option> : null}
            {profiles.map((profile) => (
              <option key={profile.id} value={profile.id}>
                {profile.name} ({profile.ssid})
              </option>
            ))}
          </select>
        </Field>

        <Field label="Username">
          <input
            type="text"
            value={username}
            autoComplete="username"
            onChange={(event) => setUsername(event.target.value)}
            placeholder="student id or email"
          />
        </Field>

        {present ? (
          <div className="credential-saved">
            <span className="saved-badge">Password saved</span>
            <span className="muted small">
              {username ? `Stored for ${username}. ` : ""}
              Enter a new password only to replace it. Konneva cannot read the saved password
              back; showing it would require plaintext storage.
            </span>
          </div>
        ) : null}

        <Field
          label="Password"
          help="Konneva never reads this value back. Saving replaces the stored password."
        >
          <div className="input-row">
            <input
              type={showPassword ? "text" : "password"}
              value={password}
              autoComplete="current-password"
              onChange={(event) => setPassword(event.target.value)}
              placeholder="password"
            />
            <Button
              onClick={() => setShowPassword((value) => !value)}
              ariaLabel={showPassword ? "Hide password" : "Show password"}
            >
              {showPassword ? "Hide" : "Show"}
            </Button>
          </div>
        </Field>

        <p className="muted small">
          Status: {present ? "credential stored" : "no credential stored"}.
        </p>

        <div className="inline-actions">
          <Button variant="primary" onClick={save} disabled={busy || !profileId}>
            Save credentials
          </Button>
          <Button
            onClick={() =>
              run(() => api.testLogin(), "One test attempt started. Watch the dashboard state.")
            }
            disabled={busy || !present}
          >
            Test login
          </Button>
          <Button
            variant="danger"
            onClick={() =>
              run(async () => {
                await api.clearCredentials(profileId);
                setPresent(false);
                setUsername("");
                setPassword("");
              }, "Stored credential removed.")
            }
            disabled={busy || !profileId}
          >
            Clear
          </Button>
        </div>

        <p className="muted small">
          A test login sends one real attempt to the portal and may end an existing session.
        </p>
      </Section>
    </div>
  );
}
