import { useEffect, useState } from "react";
import { api } from "../api";
import type { FieldSchema, Profile, ProviderInfo, Status } from "../types";
import { Banner, Button, Field, Section } from "../components/ui";

function defaultConfig(provider: ProviderInfo | undefined): Record<string, unknown> {
  const config: Record<string, unknown> = {};
  for (const field of provider?.settingsSchema.fields ?? []) {
    config[field.key] =
      field.default ??
      (field.kind === "boolean" ? false : field.kind === "number" ? 0 : "");
  }
  return config;
}

function newProfile(providers: ProviderInfo[], status: Status | null): Profile {
  const provider = providers[0];
  const id = `profile-${Date.now()}`;
  const config = defaultConfig(provider);
  config.useGateway = true;
  config.portalHost = status?.gateway || "192.168.150.1";
  return {
    id,
    name: status?.ssid ? `${status.ssid} login` : "College Wi-Fi",
    ssid: status?.ssid ?? "",
    provider: provider?.id ?? "sophos",
    providerConfig: config,
    credentialRef: id,
    recheckSeconds: 300,
    enabled: true,
  };
}

export function Networks({
  profiles,
  providers,
  status,
  onSaved,
}: {
  profiles: Profile[];
  providers: ProviderInfo[];
  status: Status | null;
  onSaved: () => void;
}) {
  const [draft, setDraft] = useState<Profile | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    if (draft && !providers.some((provider) => provider.id === draft.provider)) {
      setDraft({ ...draft, provider: providers[0]?.id ?? draft.provider });
    }
  }, [providers, draft]);

  const selectedProvider = providers.find((provider) => provider.id === draft?.provider);

  const save = async () => {
    if (!draft) return;
    if (!draft.id.trim() || !draft.ssid.trim()) {
      setError("Profile id and SSID are required.");
      return;
    }
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      await api.saveProfile({ ...draft, credentialRef: draft.credentialRef || draft.id });
      setDraft(null);
      setMessage("Profile saved.");
      onSaved();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  const remove = async (profile: Profile) => {
    if (!window.confirm(`Delete the profile “${profile.name}”?`)) return;
    setBusy(true);
    setError(null);
    try {
      await api.deleteProfile(profile.id);
      onSaved();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="stack">
      <header className="page-head">
        <div>
          <p className="eyebrow">Networks</p>
          <h1>Profiles</h1>
        </div>
        <Button
          variant="primary"
          onClick={() => {
            setDraft(newProfile(providers, status));
            setError(null);
            setMessage(null);
          }}
        >
          Add profile
        </Button>
      </header>

      {error ? <Banner tone="error">{error}</Banner> : null}
      {message ? <Banner tone="success">{message}</Banner> : null}
      <Banner tone="info" title="Credentials follow the profile">
        Konneva sends credentials only when the SSID and gateway match an enabled profile.
        Detection may suggest a provider, but it never auto-picks one.
      </Banner>

      <Section title="Saved profiles">
        {profiles.length === 0 ? (
          <p className="muted">No profiles yet. Add one to start.</p>
        ) : (
          <ul className="profile-list">
            {profiles.map((profile) => (
              <li key={profile.id}>
                <div>
                  <strong>{profile.name}</strong>
                  <span className="muted small">
                    {profile.ssid} · {profile.provider} ·{" "}
                    {profile.enabled ? "enabled" : "disabled"}
                  </span>
                </div>
                <div className="inline-actions">
                  <Button
                    onClick={() => {
                      setDraft(structuredClone(profile));
                      setError(null);
                      setMessage(null);
                    }}
                  >
                    Edit
                  </Button>
                  <Button variant="danger" onClick={() => remove(profile)} disabled={busy}>
                    Delete
                  </Button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </Section>

      {draft ? (
        <Section title={profiles.some((profile) => profile.id === draft.id) ? "Edit profile" : "New profile"}>
          <div className="grid-2">
            <Field label="Profile id">
              <input
                value={draft.id}
                onChange={(event) => setDraft({ ...draft, id: event.target.value })}
              />
            </Field>
            <Field label="Display name">
              <input
                value={draft.name}
                onChange={(event) => setDraft({ ...draft, name: event.target.value })}
              />
            </Field>
            <Field
              label="SSID"
              help="Band variants such as “5G” or “(T)” match automatically."
            >
              <input
                value={draft.ssid}
                onChange={(event) => setDraft({ ...draft, ssid: event.target.value })}
              />
            </Field>
            <Field label="Provider">
              <select
                value={draft.provider}
                onChange={(event) => {
                  const provider = providers.find((item) => item.id === event.target.value);
                  setDraft({
                    ...draft,
                    provider: event.target.value,
                    providerConfig: defaultConfig(provider),
                  });
                }}
              >
                {providers.map((provider) => (
                  <option key={provider.id} value={provider.id}>
                    {provider.displayName}
                  </option>
                ))}
              </select>
            </Field>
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
            <Field label="Enabled">
              <label className="check">
                <input
                  type="checkbox"
                  checked={draft.enabled}
                  onChange={(event) => setDraft({ ...draft, enabled: event.target.checked })}
                />
                Monitor this network
              </label>
            </Field>
          </div>

          <h3>Portal fields</h3>
          <Field
            label="Portal follows current gateway"
            help="Recommended on campus Wi-Fi where DHCP hands out a different gateway per connection."
          >
            <label className="check">
              <input
                type="checkbox"
                checked={Boolean(draft.providerConfig.useGateway)}
                onChange={(event) =>
                  setDraft({
                    ...draft,
                    providerConfig: {
                      ...draft.providerConfig,
                      useGateway: event.target.checked,
                    },
                  })
                }
              />
              Use the current Wi-Fi gateway as the portal host
            </label>
          </Field>
          <div className="grid-2">
            {(selectedProvider?.settingsSchema.fields ?? []).map((field) => (
              <ProviderField
                key={field.key}
                field={field}
                value={draft.providerConfig[field.key]}
                onChange={(value) =>
                  setDraft({
                    ...draft,
                    providerConfig: { ...draft.providerConfig, [field.key]: value },
                  })
                }
              />
            ))}
          </div>

          <div className="inline-actions">
            <Button variant="primary" onClick={save} disabled={busy}>
              Save profile
            </Button>
            <Button onClick={() => setDraft(null)}>Cancel</Button>
          </div>
        </Section>
      ) : null}
    </div>
  );
}

function ProviderField({
  field,
  value,
  onChange,
}: {
  field: FieldSchema;
  value: unknown;
  onChange: (value: unknown) => void;
}) {
  if (field.kind === "boolean") {
    return (
      <Field label={field.label} help={field.help ?? undefined}>
        <label className="check">
          <input
            type="checkbox"
            checked={Boolean(value)}
            onChange={(event) => onChange(event.target.checked)}
          />
          Enabled
        </label>
      </Field>
    );
  }

  if (typeof field.kind === "object" && "select" in field.kind) {
    return (
      <Field label={field.label} help={field.help ?? undefined}>
        <select value={String(value ?? "")} onChange={(event) => onChange(event.target.value)}>
          {field.kind.select.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </Field>
    );
  }

  return (
    <Field label={field.label} help={field.help ?? undefined}>
      <input
        type={field.kind === "number" ? "number" : field.kind === "password" ? "password" : "text"}
        value={String(value ?? "")}
        onChange={(event) =>
          onChange(field.kind === "number" ? Number(event.target.value) : event.target.value)
        }
      />
    </Field>
  );
}
