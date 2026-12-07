"use client";

// The landing page is exported as static files. The release lookup runs in the
// visitor's browser so a new GitHub release appears without a redeploy and
// without a backend/API route.
import { useEffect, useState } from "react";
import {
  checksumsAsset,
  fallbackRelease,
  fetchLatestRelease,
  formatBytes,
  formatDate,
  androidAsset,
  fullDigest,
  omarchyAsset,
  shortDigest,
  unsignedAsset,
  windowsAsset,
  type ReleaseInfo,
} from "@/lib/releases";

function Arrow() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M5 12h14M13 6l6 6-6 6" />
    </svg>
  );
}

export function DownloadCard() {
  const [release, setRelease] = useState<ReleaseInfo>(fallbackRelease);
  const [loading, setLoading] = useState(true);
  const [stale, setStale] = useState(false);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    let active = true;

    fetchLatestRelease(controller.signal)
      .then((info) => {
        if (!active) return;
        setRelease(info);
        setStale(info.source === "fallback");
      })
      .catch(() => {
        if (active) setStale(true);
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
      controller.abort();
    };
  }, []);

  const refresh = async () => {
    setLoading(true);
    setStale(false);
    try {
      const info = await fetchLatestRelease();
      setRelease(info);
      setStale(info.source === "fallback");
    } catch {
      setStale(true);
    } finally {
      setLoading(false);
    }
  };

  const windows = windowsAsset(release);
  const arch = omarchyAsset(release);
  const android = androidAsset(release);
  const checksums = checksumsAsset(release);
  const unsigned = unsignedAsset(release);
  const digest = fullDigest(windows?.digest ?? null);
  const short = shortDigest(windows?.digest ?? null);
  const published = formatDate(release.publishedAt);

  const copyDigest = async () => {
    if (!digest) return;
    try {
      await navigator.clipboard.writeText(digest);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  };

  return (
    <section className="install" id="install" aria-labelledby="install-title">
      <div className="install-head">
        <div>
          <p className="eyebrow">Latest pilot</p>
          <h2 id="install-title">Install Konneva</h2>
          <p className="install-sub">
            Version <strong>v{release.version}</strong>
            {published ? ` · ${published}` : ""}
            <span className="inline-tag">Unsigned</span>
          </p>
        </div>
        <button type="button" className="quiet-button" onClick={refresh} disabled={loading}>
          {loading ? "Checking…" : "Refresh"}
        </button>
      </div>

      <div className="install-body">
        <div className="install-main">
          <div className="os-line">
            <span className="os-dot" />
            <strong>Windows 11</strong>
            <span className="inline-tag">x64 · per-user</span>
          </div>

          {windows ? (
            <a className="button primary install-button" href={windows.url} download rel="noreferrer">
              Download installer
              <Arrow />
            </a>
          ) : (
            <p className="install-sub">
              No Windows installer is attached to this release. Use the release page.
            </p>
          )}

          <p className="fine">
            Windows 10 22H2 is best-effort. No administrator rights are required; the installer
            downloads WebView2 if it is missing.
          </p>
        </div>

        <dl className="install-meta">
          <div>
            <dt>File</dt>
            <dd>{windows?.name ?? "See release page"}</dd>
          </div>
          <div>
            <dt>Size</dt>
            <dd>{formatBytes(windows?.size ?? 0)}</dd>
          </div>
          <div>
            <dt>Version</dt>
            <dd>v{release.version}</dd>
          </div>
          <div>
            <dt>Source</dt>
            <dd>{release.source === "github" ? "GitHub Releases" : "Version manifest"}</dd>
          </div>
        </dl>
      </div>

      {digest ? (
        <div className="checksum">
          <span>SHA-256</span>
          <code title={digest}>{short}</code>
          <button type="button" onClick={copyDigest}>
            {copied ? "Copied" : "Copy"}
          </button>
        </div>
      ) : (
        <p className="fine">
          The checksum is attached to the release as <code>SHA256SUMS.txt</code>.
        </p>
      )}

      <div className="install-links">
        <a href={release.pageUrl} target="_blank" rel="noreferrer">
          Release notes
        </a>
        {checksums ? (
          <a href={checksums.url} target="_blank" rel="noreferrer">
            Checksums
          </a>
        ) : null}
        {unsigned ? (
          <a href={unsigned.url} target="_blank" rel="noreferrer">
            Pilot notice
          </a>
        ) : null}
      </div>

      {stale ? (
        <p className="fine warning">
          Could not reach GitHub just now. Showing the last known build; the release page may be
          newer.
        </p>
      ) : null}

      <p className="fine install-note">
        Unsigned pilot: Windows SmartScreen will warn. Verify the SHA-256 before running.
        Other Linux desktop support is paused; Omarchy and Android are available below.
      </p>

      {arch ? (
        <div className="arch-install">
          <div className="install-head arch-head">
            <div>
              <p className="eyebrow">Omarchy / Arch</p>
              <h3>Direct package</h3>
              <p className="install-sub">
                x86_64 · pacman · <span className="inline-tag">AUR not required</span>
              </p>
            </div>
            <a className="button ghost" href={arch.url} download rel="noreferrer">
              Download .pkg.tar.zst
            </a>
          </div>

          <p className="fine">
            Verify the checksum, then install the downloaded package. Dependencies come from
            the official Arch repositories.
          </p>
          <pre className="install-code">
            <code>{`sha256sum -c --ignore-missing SHA256SUMS.txt
sudo pacman -U ./${arch.name}
konneva`}</code>
          </pre>
          <p className="fine">
            Uninstall with <code>sudo pacman -Rns konneva</code>. Enable “Start with system” in
            Konneva Settings for autostart.
          </p>
        </div>
      ) : null}

      {android ? (
        <div className="arch-install">
          <div className="install-head arch-head">
            <div>
              <p className="eyebrow">Android</p>
              <h3>Pilot APK</h3>
              <p className="install-sub">
                Android 8+ · sideload · <span className="inline-tag">not Play Store</span>
              </p>
            </div>
            <a className="button ghost" href={android.url} download rel="noreferrer">
              Download APK
            </a>
          </div>

          <ol className="install-steps">
            <li>Download the APK on the phone.</li>
            <li>Allow installs from your browser or file manager when prompted.</li>
            <li>
              Open Konneva and grant notification + location/nearby-Wi-Fi permissions.
            </li>
            <li>Enter the SSID, portal details and login, then tap Save and Start.</li>
          </ol>
          <p className="fine">
            Runs as a foreground service with a compact ongoing notification and a manual
            “Log in now” action. The APK is signed with the project pilot key, not a Play Store
            key.
          </p>
        </div>
      ) : null}
    </section>
  );
}
