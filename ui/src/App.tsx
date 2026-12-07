import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type Status = {
  state: string;
  profileName?: string;
  ssid?: string;
  ipv4?: string;
  gateway?: string;
  probe?: string;
  trayAvailable: boolean;
  trayState: string;
  setupReason?: string;
  message?: string;
  keyring: {
    backend: string;
    status: string;
    detail?: string;
  };
};

function App() {
  const [status, setStatus] = useState<Status | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let dispose: (() => void) | undefined;

    invoke<Status>("get_status")
      .then(setStatus)
      .catch((reason: unknown) => setError(String(reason)));

    listen<Status>("konneva://status", (event) => setStatus(event.payload))
      .then((unlisten) => {
        dispose = unlisten;
      })
      .catch((reason: unknown) => setError(String(reason)));

    return () => dispose?.();
  }, []);

  const call = (command: string) => {
    invoke(command).catch((reason: unknown) => setError(String(reason)));
  };

  return (
    <main className="shell">
      <header className="masthead">
        <div>
          <p className="eyebrow">Konneva</p>
          <h1>{status?.state ?? "Starting"}</h1>
        </div>
        <span className="pill">{status?.trayState ?? "loading"}</span>
      </header>

      {error ? <p className="banner error">UI bridge: {error}</p> : null}
      {status && !status.trayAvailable ? (
        <p className="banner">
          No system tray watcher was detected. Keep this window open, or install a
          StatusNotifier host (GNOME AppIndicator, KDE, or Quickshell).
        </p>
      ) : null}
      {status?.message ? <p className="banner">{status.message}</p> : null}

      <section className="panel" aria-labelledby="status-heading">
        <h2 id="status-heading">Network</h2>
        <dl className="facts">
          <dt>Profile</dt>
          <dd>{status?.profileName ?? "none"}</dd>
          <dt>SSID</dt>
          <dd>{status?.ssid ?? "not connected"}</dd>
          <dt>IPv4</dt>
          <dd>{status?.ipv4 ?? "—"}</dd>
          <dt>Gateway</dt>
          <dd>{status?.gateway ?? "—"}</dd>
          <dt>Probe</dt>
          <dd>{status?.probe ?? "not run"}</dd>
          <dt>Keyring</dt>
          <dd>
            {status ? `${status.keyring.backend} · ${status.keyring.status}` : "checking"}
          </dd>
          <dt>Tray</dt>
          <dd>{status?.trayAvailable ? "available" : "unavailable"}</dd>
          <dt>Setup</dt>
          <dd>{status?.setupReason ?? "—"}</dd>
        </dl>
      </section>

      <section className="panel actions" aria-label="Actions">
        <button type="button" onClick={() => call("start_monitoring")}>
          Start
        </button>
        <button type="button" onClick={() => call("stop_monitoring")}>
          Stop
        </button>
        <button type="button" onClick={() => call("login_now")}>
          Log in now
        </button>
      </section>

      <footer>
        <span>v1 provider: Sophos</span>
        <span>No telemetry · MIT</span>
      </footer>
    </main>
  );
}

export default App;
