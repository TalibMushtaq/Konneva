import { useEffect, useState } from "react";
import { api } from "../api";
import { Banner, Button, Section } from "../components/ui";

export function Activity() {
  const [lines, setLines] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [filter, setFilter] = useState("");

  const load = async () => {
    setError(null);
    try {
      setLines(await api.getLog());
    } catch (reason) {
      setError(String(reason));
    }
  };

  useEffect(() => {
    load();
  }, []);

  const shown = lines.filter((line) =>
    filter.trim() ? line.toLowerCase().includes(filter.toLowerCase()) : true,
  );

  return (
    <div className="stack">
      <header className="page-head">
        <div>
          <p className="eyebrow">Activity</p>
          <h1>Sanitized log</h1>
        </div>
        <div className="inline-actions">
          <Button onClick={load}>Refresh</Button>
          <Button
            onClick={async () => {
              setMessage(null);
              setError(null);
              try {
                await api.clearLog();
                await load();
                setMessage("Log cleared.");
              } catch (reason) {
                setError(String(reason));
              }
            }}
          >
            Clear
          </Button>
        </div>
      </header>

      {error ? <Banner tone="error">{error}</Banner> : null}
      {message ? <Banner tone="success">{message}</Banner> : null}

      <Section
        title="Recent entries"
        subtitle="Newest last. Passwords, cookies, tokens and query strings are redacted."
      >
        <div className="inline-actions">
          <input
            type="search"
            value={filter}
            onChange={(event) => setFilter(event.target.value)}
            placeholder="Filter log lines"
            aria-label="Filter log lines"
          />
          <Button
            onClick={() => {
              navigator.clipboard?.writeText(shown.join("\n"));
              setMessage("Visible lines copied.");
            }}
          >
            Copy visible
          </Button>
        </div>

        {shown.length === 0 ? (
          <p className="muted">No log lines yet.</p>
        ) : (
          <pre className="log" aria-label="Konneva log">
            {shown.join("\n")}
          </pre>
        )}
      </Section>
    </div>
  );
}
