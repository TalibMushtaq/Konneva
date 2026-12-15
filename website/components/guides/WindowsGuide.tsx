"use client";

import { GuideDownload } from "@/components/GuideDownload";
import { PlatformSwitch } from "@/components/PlatformSwitch";
import {
  checksumsAsset,
  formatDate,
  unsignedAsset,
  windowsAsset,
} from "@/lib/releases";
import { useRelease } from "@/lib/use-release";

/** Windows-specific install flow, kept separate from the other OS guides. */
export function WindowsGuide() {
  const { release, loading, stale, refresh } = useRelease();
  const asset = windowsAsset(release);
  const checksums = checksumsAsset(release);
  const unsigned = unsignedAsset(release);

  const filename = asset?.name ?? `Konneva_${release.version}_x64-setup.exe`;
  const href = asset?.url ?? release.pageUrl;
  const published = formatDate(release.publishedAt);

  return (
    <>
      <header className="guide-head">
        <a className="back-link" href="/#platforms">
          ← All downloads
        </a>
        <p className="eyebrow">Windows · unsigned pilot</p>
        <h1>Konneva for Windows</h1>
        <p className="lede">
          A compact tray app for Windows 11. Install it once, save your campus login, and it signs
          you back in when the Sophos session expires or Wi-Fi reconnects.
        </p>
      </header>

      <GuideDownload
        platform="Windows"
        version={release.version}
        published={published}
        filename={filename}
        size={asset?.size ?? 0}
        href={href}
        downloadLabel="Download .exe installer"
        digest={asset?.digest ?? null}
        pageUrl={release.pageUrl}
        checksumsUrl={checksums?.url}
        unsignedUrl={unsigned?.url}
        loading={loading}
        stale={stale}
        onRefresh={refresh}
        note={
          <>
            Unsigned pilot: SmartScreen warns on first run. Verify the SHA-256 before continuing,
            and never disable SmartScreen.
          </>
        }
      />

      <div className="guide-grid">
        <section aria-labelledby="windows-steps">
          <p className="eyebrow">Setup</p>
          <h2 id="windows-steps">Install in five steps.</h2>
          <ol className="guide-steps">
            <li>
              <h3>Download the installer</h3>
              <p>Download the .exe above and the matching SHA256SUMS.txt from the release.</p>
            </li>
            <li>
              <h3>Verify the download</h3>
              <p>
                Open PowerShell in the download folder and compare the output with the checksum
                above.
              </p>
              <pre className="install-code">
                <code>{`Get-FileHash .\\${filename} -Algorithm SHA256`}</code>
              </pre>
            </li>
            <li>
              <h3>Run the installer</h3>
              <p>
                It is per-user and does not need administrator rights. If WebView2 is missing, the
                installer downloads Microsoft's bootstrapper.
              </p>
              <p>
                SmartScreen shows “Windows protected your PC” for this unsigned pilot. Choose{" "}
                <strong>More info → Run anyway</strong> only when the hash matches.
              </p>
            </li>
            <li>
              <h3>Save your campus login</h3>
              <p>
                Connect to the campus Wi-Fi, then enter the SSID, portal host, username and
                password once. Konneva stores them in its private local app-data file,
                unencrypted.
              </p>
            </li>
            <li>
              <h3>Start monitoring</h3>
              <p>
                Enable “Start at login” if you want it to run automatically. The widget sits above
                the taskbar; the chevron hides it to the tray.
              </p>
            </li>
          </ol>
        </section>

        <aside className="guide-aside">
          <h3>At a glance</h3>
          <dl className="guide-facts">
            <div>
              <dt>System</dt>
              <dd>Windows 11</dd>
            </div>
            <div>
              <dt>Also tested</dt>
              <dd>Windows 10 22H2, best-effort</dd>
            </div>
            <div>
              <dt>Install</dt>
              <dd>Per-user, no admin</dd>
            </div>
            <div>
              <dt>Credentials</dt>
              <dd>Private local file (unencrypted)</dd>
            </div>
          </dl>
          <h3>After install</h3>
          <p>
            Uninstall from <strong>Settings → Apps → Konneva</strong>. Turn off “Start at login”
            inside Konneva first so the startup entry is removed.
          </p>
        </aside>
      </div>

      <PlatformSwitch current="windows" />
    </>
  );
}
