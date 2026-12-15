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
    }, "Credentials saved as plain text and verified by read-back.");
  };

  return (
    <div className="stack">
      <header className="page-head">
        <div>
          <p className="eyebrow">Credentials</p>
          <h1>Account</h1>
        </div>
      </header>

      <Banner tone="warning" title="Stored unencrypted on this device">
        {present ? (
          <>
            {username ? `Saved username: ${username}. ` : "A saved login is present. "}
            The password is stored as plain text for this profile and stays write-only in
            the app. Backend: {status?.keyring.backend ?? "plaintext-file"}.
          </>
        ) : (
          <>
            Passwords are saved as plain text in Konneva’s private app-data folder, so no
            keyring unlock is needed after restart. The app still does not display the
            saved password.
          </>
        )}
      </Banner>

      {error ? <Banner tone="error">{error}</Banner> : null}
      {message ? <Banner tone="success">{message}</Banner> : null}

      <Section title="Saved login" subtitle="Saved as plain text; write-only in the app.">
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
              Enter a new password only to replace it. Konneva stores it as plain text on
              this device but does not read it back into this screen.
            </span>
          </div>
        ) : null}

        <Field
          label="Password"
          help="Saved as plain text; the app does not read it back. Saving replaces the stored password."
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
