import { useEffect, useState } from "react";
import { api } from "./api";
import type { Profile, Status, UpdateInfo } from "./types";
import { formatTime, guidance, stateLabel } from "./lib/guidance";

type Tone = "ok" | "auth" | "busy" | "retry" | "off" | "err" | "lock";
type Tab = "networks" | "activity" | "settings";

function widgetTone(status: Status | null): Tone {
  if (!status) return "off";
  if (
    (status.keyring.status === "locked" || status.keyring.status === "unavailable") &&
    status.state !== "Connected"
  ) {
    return "lock";
  }
  switch (status.state) {
    case "Connected":
      return "ok";
    case "PortalDetected":
      return "auth";
    case "Probing":
    case "Authenticating":
      return "busy";
    case "Backoff":
      return "retry";
    case "AuthFailed":
    case "Error":
      return "err";
    default:
      return "off";
  }
}

function widgetCopy(tone: Tone) {
  switch (tone) {
    case "ok":
      return {
        title: "Connected",
        short: "Connected",
        sub: "Internet is working.",
        action: "Log in again",
      };
    case "auth":
      return {
        title: "Login required",
        short: "Sign-in required",
        sub: "The portal is asking you to sign in.",
        action: "Log in now",
      };
    case "busy":
      return {
        title: "Signing in…",
        short: "Signing in",
        sub: "One attempt is in flight. No retries are hidden.",
        action: "Signing in…",
      };
    case "retry":
      return {
        title: "Retrying…",
        short: "Retrying",
        sub: "Temporary failure. Konneva will try again in a few seconds.",
        action: "Retry now",
      };
    case "err":
      return {
        title: "Login rejected",
        short: "Needs attention",
        sub: "Retries are paused to protect the account.",
        action: "Update login",
      };
    case "lock":
      return {
        title: "Credential storage issue",
        short: "Needs attention",
        sub: "Open Settings to check credential storage.",
        action: "Check storage",
      };
    default:
      return {
        title: "Not connected",
        short: "Not connected",
        sub: "Looking for the saved network. Nothing is sent elsewhere.",
        action: "Check again",
      };
  }
}

/** Decorative SVG motion; hidden entirely when reduced motion is requested. */
function MapFx({ tone }: { tone: Tone }) {
  switch (tone) {
    case "ok":
      return (
        <g className="kw-fx" aria-hidden="true">
          {[0, -1.1].map((begin) => (
            <circle key={begin} r="4.5">
              <animateMotion
                dur="2.2s"
                begin={`${begin}s`}
                repeatCount="indefinite"
                path="M34,85 L294,85"
              />
            </circle>
          ))}
        </g>
      );
    case "auth":
    case "busy":
    case "retry":
    case "err":
      return (
        <g className="kw-fx" aria-hidden="true">
          <circle r="4.5">
            <animateMotion
              dur="2.6s"
              begin="0s"
              repeatCount="indefinite"
              path={tone === "err" ? "M34,85 L192,85 L110,85" : "M34,85 L192,85"}
            />
            <animate
              attributeName="opacity"
              values="0;1;1;0"
              dur="2.6s"
              repeatCount="indefinite"
            />
          </circle>
          <circle cx="208" cy="85" r="6" fill="none" stroke="currentColor">
            <animate
              attributeName="r"
              values="6;26"
              dur="2.4s"
              repeatCount="indefinite"
            />
            <animate
              attributeName="opacity"
              values="0.9;0"
              dur="2.4s"
              repeatCount="indefinite"
            />
          </circle>
          {tone === "err" ? (
            <g transform="translate(208 36)">
              <circle r="11" />
              <path
                d="M-4 -4l8 8M4 -4l-8 8"
                stroke="var(--kw-win)"
                strokeWidth="2.2"
                strokeLinecap="round"
              />
            </g>
          ) : null}
        </g>
      );
    case "off":
      return (
        <g className="kw-fx" aria-hidden="true">
          {[0, 1.2].map((begin) => (
            <circle key={begin} cx="120" cy="85" r="19" fill="none" stroke="currentColor">
              <animate
                attributeName="r"
                values="19;40"
                dur="2.4s"
                begin={`${begin}s`}
                repeatCount="indefinite"
              />
              <animate
                attributeName="opacity"
                values="0.9;0"
                dur="2.4s"
                begin={`${begin}s`}
                repeatCount="indefinite"
              />
            </circle>
          ))}
        </g>
      );
    case "lock":
      return (
        <g className="kw-fx" aria-hidden="true" transform="translate(46 62)">
          <g className="kw-lockb">
            <rect x="-8" y="-1" width="16" height="12" rx="2.5" />
            <path
              d="M-4.5 -1v-3.5a4.5 4.5 0 019 0V-1"
              fill="none"
              stroke="currentColor"
              strokeWidth="2.2"
            />
          </g>
        </g>
      );
    default:
      return null;
  }
}

function logLine(line: string): { time: string; text: string } {
  return {
    time: line.slice(11, 16) || "--:--",
    text: line
      .replace(/^\S+\s+\S+\s+\w+\s+konneva:\s*/, "")
      .replace(/^konneva:\s*/, ""),
  };
}

export function Widget({
  status,
  profiles,
  onExpand,
  onHide,
  onLogin,
  onStart,
  onStop,
  onOpenPortal,
  onCredentials,
  onSetup,
  onKeyring,
  onSettingsChanged,
  update,
  onOpenUpdate,
  onDismissUpdate,
  onMinimize,
}: {
  status: Status | null;
  profiles: Profile[];
  onExpand: (screen?: "dashboard" | "credentials" | "networks" | "settings" | "activity" | "help") => void;
  onHide: () => void;
  onLogin: () => void;
  onStart: () => void;
  onStop: () => void;
  onOpenPortal: () => void;
  onCredentials: () => void;
  onSetup: () => void;
  onKeyring: () => void;
  onSettingsChanged: () => void;
  update?: UpdateInfo | null;
  onOpenUpdate?: () => void;
  onDismissUpdate?: () => void;
  onMinimize?: () => void;
}) {
  const tone = widgetTone(status);
  const copy = widgetCopy(tone);
  const hint = guidance(status);
  const [tab, setTab] = useState<Tab | null>(null);
  const [log, setLog] = useState<string[]>([]);
  const [autostart, setAutostart] = useState(false);
  const profile = profiles.find((item) => item.id === status?.profileId) ?? profiles[0];

  useEffect(() => {
    if (tab === "activity") {
      api
        .getLog()
        .then((lines) => setLog(lines.slice(-5).reverse()))
        .catch(() => setLog([]));
    }
    if (tab === "settings") {
      api.getAutostart().then(setAutostart).catch(() => setAutostart(false));
    }
  }, [tab]);

  const running = status ? status.state !== "Stopped" : false;
  const primary = () => {
    if (tone === "lock") return onKeyring();
    if (tone === "err") return profiles.length ? onCredentials() : onSetup();
    if (tone === "busy") return;
    if (tone === "ok" || tone === "auth") return onLogin();
    return onStart();
  };

  const date = new Date().toLocaleDateString([], {
    weekday: "short",
    day: "numeric",
    month: "short",
  });
  const isWindows =
    typeof navigator !== "undefined" && /Windows/i.test(navigator.userAgent);

  return (
    <div className="kw" data-state={tone}>
      <div className="kw-shell">
        <div className="kw-bar" data-tauri-drag-region>
          <img className="kw-logo" src="/konneva-icon.png" alt="" draggable={false} />
          <span>{date}</span>
          <span className="kw-tray">
            <i />
            {stateLabel(status?.state ?? "Disconnected")}
          </span>
          <button
            type="button"
            className="kw-ib"
            aria-label="Expand dashboard"
            title="Expand dashboard"
            onClick={() => onExpand()}
          >
            <svg
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2.2"
              strokeLinecap="round"
            >
              <path d="M15 4h5v5M20 4l-8 8M9 20H4v-5M4 20l8-8" />
            </svg>
          </button>
          {isWindows && onMinimize ? (
            <button
              type="button"
              className="kw-ib"
              aria-label="Minimize widget"
              title="Minimize"
              onClick={onMinimize}
            >
              <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2.2"
                strokeLinecap="round"
              >
                <path d="M5 12h14" />
              </svg>
            </button>
          ) : null}
          <button
            type="button"
            className="kw-ib"
            aria-label="Hide widget"
            title="Hide to tray"
            onClick={onHide}
          >
            <svg
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2.2"
              strokeLinecap="round"
            >
              <path d="M6 9l6 6 6-6" />
            </svg>
          </button>
        </div>

        <article className="kw-widget" aria-label="Konneva widget">
          <div className="kw-win" data-tauri-drag-region>
            <header className="kw-hd">
              <span className="kw-pdot" aria-hidden="true" />
              <div className="kw-nm">
                <b>{profile?.name ?? "No network"}</b>
                <span>{copy.short}</span>
              </div>
              <button
                type="button"
                className="kw-ib kw-ib-win"
                aria-label="Show networks"
                title="Networks"
                aria-expanded={tab === "networks"}
                onClick={() => setTab(tab === "networks" ? null : "networks")}
              >
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2.2"
                  strokeLinecap="round"
                >
                  <path d="M3 7h18M3 12h18M3 17h18" />
                </svg>
              </button>
            </header>

            <svg
              className="kw-map"
              viewBox="0 0 328 160"
              role="img"
              aria-label="Connection path: this PC, Wi-Fi, firewall, internet"
            >
              <g>
                <line
                  className={`kw-ln ${tone === "off" ? "broken" : tone === "lock" ? "still" : "flow"}`}
                  x1="58"
                  y1="85"
                  x2="98"
                  y2="85"
                />
                <line
                  className={`kw-ln ${tone === "off" || tone === "lock" ? "dead" : "flow"}`}
                  x1="144"
                  y1="85"
                  x2="194"
                  y2="85"
                />
                <line
                  className={`kw-ln ${tone === "ok" ? "flow" : "dead"}`}
                  x1="222"
                  y1="85"
                  x2="270"
                  y2="85"
                />
              </g>

              <g className="kw-nd lit" transform="translate(34 85)">
                <circle className="kw-c" r="19" />
                <g className="kw-ic">
                  <rect x="-8" y="-7" width="16" height="11" rx="1.8" />
                  <path d="M-11 8h22" />
                </g>
              </g>
              <g
                className={`kw-nd ${tone === "off" || tone === "lock" ? "" : "lit"}`}
                transform="translate(120 85)"
              >
                <circle className="kw-c" r="19" />
                <g className="kw-ic">
                  <path d="M-10 -2a14 14 0 0120 0M-6 2.5a8.5 8.5 0 0112 0" />
                  <circle cy="7" r="1.2" />
                </g>
              </g>
              <g className={`kw-nd ${tone === "ok" || tone === "err" || tone === "lock" ? "lit" : ""}`}>
                <rect x="198" y="116" width="20" height="9" rx="2" fill="var(--kw-fg)" />
                <g className="kw-arm">
                  <line className="kw-b" x1="208" y1="118" x2="208" y2="62" />
                  <line className="kw-s" x1="208" y1="118" x2="208" y2="62" />
                </g>
                <circle cx="208" cy="118" r="3.5" fill="var(--kw-win)" />
              </g>
              <g className={`kw-nd ${tone === "ok" ? "lit" : ""}`} transform="translate(294 85)">
                <circle className="kw-c" r="19" />
                <g className="kw-ic">
                  <circle r="9" />
                  <path d="M-9 0h18M0 -9c-6 5-6 13 0 18M0 -9c6 5 6 13 0 18" />
                </g>
              </g>

              <MapFx tone={tone} />

              <text x="34" y="148">
                This PC
              </text>
              <text x="120" y="148">
                Wi-Fi
              </text>
              <text x="208" y="148">
                Firewall
              </text>
              <text x="294" y="148">
                Internet
              </text>
            </svg>

            <div className="kw-wt">
              <h1>{copy.title}</h1>
              <p>{hint?.body ?? copy.sub}</p>
            </div>
          </div>

          <div className="kw-ticket">
            <i aria-hidden="true" />
            {tab ? (
              <section className="kw-panel" role="tabpanel" aria-label={`${tab} panel`}>
                {tab === "networks" ? (
                  <>
                    {profiles.length === 0 ? (
                      <p className="kw-note">No saved network yet.</p>
                    ) : (
                      profiles.map((item) => (
                        <div className="kw-row" key={item.id}>
                          <div className="kw-row-t">
                            <b>{item.name}</b>
                            <small>
                              {item.ssid} · {item.provider}
                            </small>
                          </div>
                          <span className="kw-tag">
                            {item.id === status?.profileId ? "Active" : item.enabled ? "Saved" : "Off"}
                          </span>
                        </div>
                      ))
                    )}
                    <button type="button" className="kw-add" onClick={onSetup}>
                      Add network
                    </button>
                    <p className="kw-note">
                      Each network keeps its own login, stored unencrypted on this device.
                    </p>
                    <div className="kw-panel-actions">
                      <button
                        type="button"
                        className="kw-lnk"
                        onClick={() => onExpand("networks")}
                      >
                        Manage networks
                      </button>
                      <button
                        type="button"
                        className="kw-lnk"
                        onClick={() => onExpand("credentials")}
                      >
                        Login
                      </button>
                    </div>
                  </>
                ) : null}

                {tab === "activity" ? (
                  <>
                    {log.length === 0 ? (
                      <p className="kw-note">No recent activity.</p>
                    ) : (
                      log.map((line, index) => {
                        const entry = logLine(line);
                        return (
                          <p className="kw-log-row" key={`${entry.time}-${index}`}>
                            <time>{entry.time}</time>
                            <span>{entry.text}</span>
                          </p>
                        );
                      })
                    )}
                    <button
                      type="button"
                      className="kw-lnk"
                      onClick={() => onExpand("activity")}
                    >
                      Open activity log
                    </button>
                  </>
                ) : null}

                {tab === "settings" ? (
                  <>
                    <div className="kw-row">
                      <div className="kw-row-t">
                        <b>Start with system</b>
                        <small>Opt-in at login</small>
                      </div>
                      <button
                        type="button"
                        className="kw-tg"
                        role="switch"
                        aria-checked={autostart}
                        aria-label="Start with system"
                        onClick={async () => {
                          const next = !autostart;
                          try {
                            const current = await api.getSettings();
                            await api.setSettings({
                              ...current,
                              startAtLogin: next,
                            });
                            setAutostart(next);
                            onSettingsChanged();
                          } catch {
                            setAutostart(autostart);
                          }
                        }}
                      />
                    </div>
                    <div className="kw-row">
                      <div className="kw-row-t">
                        <b>Monitoring</b>
                        <small>{running ? "Running" : "Stopped"}</small>
                      </div>
                      <button
                        type="button"
                        className="kw-lnk"
                        onClick={running ? onStop : onStart}
                      >
                        {running ? "Stop" : "Start"}
                      </button>
                    </div>
                    {profile ? (
                      <div className="kw-row">
                        <div className="kw-row-t">
                          <b>Check every</b>
                          <small>Minimum 30 seconds</small>
                        </div>
                        <span className="kw-tag">{profile.recheckSeconds} s</span>
                      </div>
                    ) : null}
                    <div className="kw-panel-actions">
                      <button
                        type="button"
                        className="kw-lnk"
                        onClick={() => onExpand("settings")}
                      >
                        Open settings
                      </button>
                      <button
                        type="button"
                        className="kw-lnk"
                        onClick={() => onExpand("help")}
                      >
                        Help
                      </button>
                    </div>
                  </>
                ) : null}
              </section>
            ) : (
              <>
                <dl className="kw-facts">
                  <div>
                    <dt>Network</dt>
                    <dd>{status?.ssid ?? profile?.ssid ?? "—"}</dd>
                  </div>
                  <div>
                    <dt>IP address</dt>
                    <dd>{status?.ipv4 ?? "—"}</dd>
                  </div>
                  <div>
                    <dt>Gateway</dt>
                    <dd>{status?.gateway ?? "—"}</dd>
                  </div>
                  <div>
                    <dt>Last sign-in</dt>
                    <dd>{formatTime(status?.lastLoginMs)}</dd>
                  </div>
                </dl>

                <div className="kw-act">
                  <button
                    type="button"
                    className="kw-btn"
                    onClick={primary}
                    disabled={tone === "busy"}
                  >
                    <span>{copy.action}</span>
                    <svg
                      viewBox="0 0 24 24"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="2.2"
                      strokeLinecap="round"
                      strokeLinejoin="round"
                    >
                      <path d="M5 12h14M13 6l6 6-6 6" />
                    </svg>
                  </button>
                  <button
                    type="button"
                    className="kw-lnk"
                    onClick={onOpenPortal}
                    disabled={!profile}
                  >
                    Open portal
                  </button>
                </div>

                {profiles.length === 0 ? (
                  <button type="button" className="kw-setup" onClick={onSetup}>
                    Set up a network
                  </button>
                ) : null}
              </>
            )}

            <nav className="kw-tabs" role="tablist" aria-label="Widget panels">
              <button
                type="button"
                role="tab"
                aria-selected={tab === "networks"}
                onClick={() => setTab(tab === "networks" ? null : "networks")}
              >
                Networks
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={tab === "activity"}
                onClick={() => setTab(tab === "activity" ? null : "activity")}
              >
                Activity
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={tab === "settings"}
                onClick={() => setTab(tab === "settings" ? null : "settings")}
              >
                Settings
              </button>
            </nav>

            {update ? (
              <div className="kw-update" role="status">
                <span>Update {update.version} available</span>
                <button
                  type="button"
                  className="kw-lnk"
                  onClick={onOpenUpdate}
                  disabled={!onOpenUpdate}
                >
                  Open
                </button>
                <button
                  type="button"
                  className="kw-ib"
                  aria-label="Dismiss update"
                  title="Dismiss update"
                  onClick={onDismissUpdate}
                  disabled={!onDismissUpdate}
                >
                  ×
                </button>
              </div>
            ) : null}
          </div>
        </article>
      </div>
    </div>
  );
}
