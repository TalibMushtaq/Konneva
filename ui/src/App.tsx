import { useEffect, useState } from "react";
import { api, events } from "./api";
import type {
  Profile,
  ProviderInfo,
  Settings as AppSettings,
  Status,
  UpdateInfo,
} from "./types";
import { Banner, Button, StateChip } from "./components/ui";
import { Dashboard } from "./screens/Dashboard";
import { Credentials } from "./screens/Credentials";
import { Networks } from "./screens/Networks";
import { Settings } from "./screens/Settings";
import { Activity } from "./screens/Activity";
import { Help } from "./screens/Help";
import { Wizard } from "./screens/Wizard";
import { Widget } from "./Widget";

type Screen = "dashboard" | "credentials" | "networks" | "settings" | "activity" | "help";

const NAV: { id: Screen; label: string }[] = [
  { id: "dashboard", label: "Dashboard" },
  { id: "credentials", label: "Credentials" },
  { id: "networks", label: "Networks" },
  { id: "settings", label: "Settings" },
  { id: "activity", label: "Activity" },
  { id: "help", label: "Help" },
];

function App() {
  const isWindows =
    typeof navigator !== "undefined" && /Windows/i.test(navigator.userAgent);
  const [status, setStatus] = useState<Status | null>(null);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [screen, setScreen] = useState<Screen>("dashboard");
  const [wizard, setWizard] = useState(false);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [expanded, setExpanded] = useState(false);
  const [startupDismissed, setStartupDismissed] = useState(() => {
    try {
      return localStorage.getItem("konneva.startupPromptDismissed") === "1";
    } catch {
      return false;
    }
  });
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [updateDismissedVersion, setUpdateDismissedVersion] = useState<string | null>(null);

  const setMode = async (next: boolean) => {
    setExpanded(next);
    try {
      await api.setWindowMode(next);
    } catch (reason) {
      // The view still switches, but the window would stay at the old size.
      setError(`Could not resize the window: ${reason}`);
    }
  };

  const openExpanded = (target?: Screen) => {
    if (target) setScreen(target);
    setMode(true);
  };

  const refresh = async () => {
    try {
      const [nextStatus, nextProfiles, nextProviders, nextSettings] = await Promise.all([
        api.getStatus(),
        api.listProfiles(),
        api.listProviders(),
        api.getSettings(),
      ]);
      setStatus(nextStatus);
      setProfiles(nextProfiles);
      setProviders(nextProviders);
      setSettings(nextSettings);
      setError(null);
      if (nextProfiles.length === 0) {
        setWizard(true);
        setMode(true);
      }
    } catch (reason) {
      setError(String(reason));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    refresh();
    const disposers: Array<() => void> = [];
    events
      .onStatus((next) => setStatus(next))
      .then((unlisten) => disposers.push(unlisten))
      .catch((reason: unknown) => setError(String(reason)));
    events
      .onNotification((message) => setToast(message))
      .then((unlisten) => disposers.push(unlisten))
      .catch(() => {});
    events
      .onNavigate((target) => {
        if (NAV.some((item) => item.id === target)) {
          setScreen(target as Screen);
          setMode(true);
        }
      })
      .then((unlisten) => disposers.push(unlisten))
      .catch(() => {});
    events
      .onExpand((next) => setExpanded(next))
      .then((unlisten) => disposers.push(unlisten))
      .catch(() => {});
    return () => disposers.forEach((dispose) => dispose());
  }, []);

  useEffect(() => {
    let cancelled = false;
    const check = api.checkForUpdate;
    if (!check) return;
    check()
      .then((info) => {
        if (cancelled || !info) return;
        setUpdate(info);
        try {
          if (localStorage.getItem(`konneva.updateDismissed.${info.version}`) === "1") {
            setUpdateDismissedVersion(info.version);
          }
        } catch {
          // Dismissal is a convenience; ignore storage failures.
        }
      })
      .catch(() => {
        // Update checks are best-effort and must never interrupt login.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const act = async (action: () => Promise<unknown>) => {
    setBusy(true);
    setError(null);
    try {
      await action();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  const enableStartup = async () => {
    if (!settings) return;
    try {
      await api.setSettings({ ...settings, startAtLogin: true });
      setStartupDismissed(true);
      try {
        localStorage.setItem("konneva.startupPromptDismissed", "1");
      } catch {
        // The prompt can reappear if storage is unavailable; the setting still applies.
      }
      await refresh();
    } catch (reason) {
      setError(String(reason));
    }
  };

  const dismissStartup = () => {
    setStartupDismissed(true);
    try {
      localStorage.setItem("konneva.startupPromptDismissed", "1");
    } catch {
      // Ignore storage errors; this is only a UI hint.
    }
  };

  const openUpdate = async () => {
    if (!update) return;
    try {
      await api.openReleasePage(update.version);
    } catch (reason) {
      setError(String(reason));
    }
  };

  const dismissUpdate = () => {
    if (!update) return;
    setUpdateDismissedVersion(update.version);
    try {
      localStorage.setItem(`konneva.updateDismissed.${update.version}`, "1");
    } catch {
      // Ignore storage errors; the banner can reappear next launch.
    }
  };

  const profileId = status?.profileId ?? profiles[0]?.id;
  const title = providers.find((provider) => provider.id === profiles[0]?.provider)?.displayName;

  if (!expanded) {
    return (
      <Widget
        status={status}
        profiles={profiles}
        onExpand={(target) => openExpanded(target)}
        onHide={() => act(() => api.hideWindow())}
        onLogin={() => act(() => api.loginNow())}
        onStart={() => act(() => api.startMonitoring())}
        onStop={() => act(() => api.stopMonitoring())}
        onOpenPortal={() => profileId && act(() => api.openPortal(profileId))}
        onCredentials={() => openExpanded("credentials")}
        onSetup={() => {
          setWizard(true);
          setMode(true);
        }}
        onKeyring={() =>
          act(async () => {
            const keyring = await api.retryKeyring();
            setStatus((current) => (current ? { ...current, keyring } : current));
          })
        }
        onSettingsChanged={refresh}
        update={update && update.version !== updateDismissedVersion ? update : null}
        onOpenUpdate={openUpdate}
        onDismissUpdate={dismissUpdate}
        onMinimize={() => act(() => api.minimizeWindow())}
      />
    );
  }

  return (
    <div className="app">
      <aside className="sidebar">
        <div className="brand" data-tauri-drag-region>
          <img className="brand-icon" src="/konneva-icon.png" alt="" />
          <div>
            <strong>Konneva</strong>
            <span className="muted small">by Talib Mushtaq</span>
          </div>
        </div>

        <nav aria-label="Main">
          {NAV.map((item) => (
            <button
              key={item.id}
              type="button"
              className={screen === item.id ? "nav active" : "nav"}
              onClick={() => setScreen(item.id)}
              aria-current={screen === item.id ? "page" : undefined}
            >
              {item.label}
            </button>
          ))}
        </nav>

        <div className="sidebar-foot">
          {status ? <StateChip state={status.state} /> : null}
          <span className="muted small">
            {status?.trayAvailable ? "Tray active" : "No tray watcher"}
          </span>
          <button type="button" className="link-button" onClick={() => setMode(false)}>
            Widget mode
          </button>
          <button type="button" className="link-button" onClick={() => act(() => api.hideWindow())}>
            Hide to tray
          </button>
          <button type="button" className="link-button" onClick={() => act(() => api.quit())}>
            Quit
          </button>
        </div>
      </aside>

      <main className="main">
        <header className="topbar" data-tauri-drag-region>
          <div>
            <p className="eyebrow">Konneva</p>
            <strong>{status?.profileName ?? title ?? "Not configured"}</strong>
          </div>
          <div className="topbar-meta">
            <span className="muted small">{status?.ssid ?? "no SSID"}</span>
            {status ? <StateChip state={status.state} /> : null}
            {isWindows ? (
              <button
                type="button"
                className="icon-button"
                aria-label="Minimize window"
                title="Minimize"
                onClick={() => act(() => api.minimizeWindow())}
              >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M5 12h14" />
                </svg>
              </button>
            ) : null}
          </div>
        </header>

        {settings && !settings.startAtLogin && !startupDismissed && profiles.length > 0 ? (
          <Banner
            tone="info"
            title="Start Konneva automatically?"
            action={
              <div className="inline-actions">
                <Button variant="primary" onClick={enableStartup}>
                  Enable at login
                </Button>
                <Button onClick={dismissStartup}>Not now</Button>
              </div>
            }
          >
            Launch the widget when you sign in, so the campus Wi-Fi is handled without
            opening the app manually.
          </Banner>
        ) : null}

        {update && update.version !== updateDismissedVersion ? (
          <Banner
            tone="info"
            title={`Konneva ${update.version} is available`}
            action={
              <div className="inline-actions">
                <Button variant="primary" onClick={openUpdate}>
                  Open release page
                </Button>
                <Button onClick={dismissUpdate}>Later</Button>
              </div>
            }
          >
            A newer build is available on GitHub. Konneva will not download or install it
            automatically.
          </Banner>
        ) : null}

        {error ? (
          <div className="toast error" role="alert">
            {error}
            <button type="button" className="link-button" onClick={() => setError(null)}>
              Dismiss
            </button>
          </div>
        ) : null}
        {toast ? (
          <div className="toast" role="status">
            {toast}
            <button type="button" className="link-button" onClick={() => setToast(null)}>
              Dismiss
            </button>
          </div>
        ) : null}

        {loading ? <p className="muted">Loading…</p> : null}

        {!loading && wizard ? (
          <Wizard
            providers={providers}
            status={status}
            onDone={async () => {
              setWizard(false);
              await refresh();
            }}
            onCancel={() => {
              setWizard(false);
              if (profiles.length === 0) setMode(false);
            }}
          />
        ) : null}

        {!loading && !wizard && screen === "dashboard" ? (
          <Dashboard
            status={status}
            profiles={profiles}
            busy={busy}
            onStart={() => act(() => api.startMonitoring())}
            onStop={() => act(() => api.stopMonitoring())}
            onLogin={() => act(() => api.loginNow())}
            onOpenPortal={() => profileId && act(() => api.openPortal(profileId))}
            onSetup={() => setWizard(true)}
            onCredentials={() => setScreen("credentials")}
          />
        ) : null}

        {!loading && !wizard && screen === "credentials" ? (
          <Credentials profiles={profiles} status={status} onChanged={refresh} />
        ) : null}

        {!loading && !wizard && screen === "networks" ? (
          <Networks profiles={profiles} providers={providers} status={status} onSaved={refresh} />
        ) : null}

        {!loading && !wizard && screen === "settings" ? (
          <Settings
            settings={settings}
            keyring={status?.keyring ?? null}
            onSaved={refresh}
            onKeyring={(keyring) =>
              setStatus((current) => (current ? { ...current, keyring } : current))
            }
          />
        ) : null}

        {!loading && !wizard && screen === "activity" ? <Activity /> : null}

        {!loading && !wizard && screen === "help" ? (
          <Help status={status} providers={providers} />
        ) : null}
      </main>
    </div>
  );
}

export default App;
