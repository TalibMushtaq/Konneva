"use client";

import { useRelease } from "@/lib/use-release";
import {
  androidAsset,
  formatBytes,
  formatDate,
  omarchyAsset,
  windowsAsset,
  type ReleaseAsset,
} from "@/lib/releases";
import { AndroidGlyph, ArrowRight, LinuxGlyph, WindowsGlyph } from "./icons";

type PlatformCardProps = {
  icon: React.ReactNode;
  name: string;
  meta: string;
  tag: string;
  file: string;
  asset: ReleaseAsset | undefined;
  releasePage: string;
  downloadLabel: string;
  stepsHref: string;
};

function PlatformCard({
  icon,
  name,
  meta,
  tag,
  file,
  asset,
  releasePage,
  downloadLabel,
  stepsHref,
}: PlatformCardProps) {
  return (
    <article className="platform-card">
      <div className="platform-icon" aria-hidden="true">
        {icon}
      </div>
      <div className="platform-card-head">
        <h3>{name}</h3>
        <span className="inline-tag">{tag}</span>
      </div>
      <p className="platform-meta">{meta}</p>
      <code className="platform-file">{file}</code>
      <div className="platform-actions">
        {asset ? (
          <a className="button primary" href={asset.url} download rel="noreferrer">
            {downloadLabel}
            <ArrowRight />
          </a>
        ) : (
          <a className="button primary" href={releasePage} target="_blank" rel="noreferrer">
            View release
            <ArrowRight />
          </a>
        )}
        <a className="platform-guide-link" href={stepsHref}>
          Step-by-step install
        </a>
      </div>
    </article>
  );
}

/**
 * The landing page previously listed every asset in one long panel. These cards
 * give each OS a single obvious download plus a link to its own guide, while
 * still reading live asset names and sizes from GitHub.
 */
export function PlatformDownloads() {
  const { release, loading, stale, refresh } = useRelease();

  const windows = windowsAsset(release);
  const linux = omarchyAsset(release);
  const android = androidAsset(release);
  const published = formatDate(release.publishedAt);

  return (
    <section className="install platforms" id="platforms" aria-labelledby="platforms-title">
      <div className="install-head">
        <div>
          <p className="eyebrow">Download</p>
          <h2 id="platforms-title">Choose your platform.</h2>
          <p className="install-sub">
            Version <strong>v{release.version}</strong>
            {published ? ` · ${published}` : ""}
            <span className="inline-tag">Unsigned pilot</span>
          </p>
        </div>
        <button type="button" className="quiet-button" onClick={refresh} disabled={loading}>
          {loading ? "Checking…" : "Refresh"}
        </button>
      </div>

      <div className="platform-grid">
        <PlatformCard
          icon={<WindowsGlyph />}
          name="Windows"
          meta="Windows 11 · x64 · per-user install"
          tag="Tray app"
          file={windows?.name ?? `Konneva_${release.version}_x64-setup.exe`}
          asset={windows}
          releasePage={release.pageUrl}
          downloadLabel="Download .exe"
          stepsHref="/windows"
        />
        <PlatformCard
          icon={<LinuxGlyph />}
          name="Linux"
          meta={`Omarchy 4 / Arch · x86_64${linux ? ` · ${formatBytes(linux.size)}` : ""}`}
          tag="Direct package"
          file={linux?.name ?? `konneva-${release.version}-1-x86_64.pkg.tar.zst`}
          asset={linux}
          releasePage={release.pageUrl}
          downloadLabel="Download package"
          stepsHref="/linux"
        />
        <PlatformCard
          icon={<AndroidGlyph />}
          name="Android"
          meta={`Android 8+ · sideload${android ? ` · ${formatBytes(android.size)}` : ""}`}
          tag="Pilot APK"
          file={android?.name ?? `Konneva-${release.version}-android.apk`}
          asset={android}
          releasePage={release.pageUrl}
          downloadLabel="Download APK"
          stepsHref="/android"
        />
      </div>

      <p className="fine install-note">
        Pick a platform for the full install steps, permissions and uninstall notes. Verify the
        SHA-256 before running any pilot build.
      </p>

      {stale ? (
        <p className="fine warning">
          Could not reach GitHub just now. Showing the last known build; the release page may be
          newer.
        </p>
      ) : null}
    </section>
  );
}
