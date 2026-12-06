// Phase 0.4 only proves the window and build pipeline. Dashboard screens,
// IPC state and the first-run wizard are Phase 5 work; keep this placeholder
// honest instead of implying the app is functional yet.

function App() {
  return (
    <main className="shell">
      <header className="masthead">
        <div>
          <p className="eyebrow">Konneva</p>
          <h1>Desktop shell scaffold</h1>
        </div>
        <span className="pill">Phase 0.4</span>
      </header>

      <section className="panel" aria-labelledby="status-heading">
        <h2 id="status-heading">What exists</h2>
        <ul>
          <li>Rust core workspace with the Sophos provider and guarded HTTP client.</li>
          <li>Tauri 2.13 shell with a hidden-by-default window and strict CSP.</li>
          <li>Vite + React + TypeScript dashboard build.</li>
        </ul>
      </section>

      <section className="panel muted" aria-labelledby="next-heading">
        <h2 id="next-heading">What is next</h2>
        <p>
          Tray, supervisor, autostart and the real dashboard arrive in later
          phases. No credentials are read or sent by this scaffold.
        </p>
      </section>

      <footer>
        <span>v1 provider: Sophos</span>
        <span>No telemetry · MIT</span>
      </footer>
    </main>
  );
}

export default App;
