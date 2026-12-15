"use client";

import { GuideDownload } from "@/components/GuideDownload";
import { PlatformSwitch } from "@/components/PlatformSwitch";
import {
  checksumsAsset,
  formatDate,
  omarchyAsset,
  unsignedAsset,
} from "@/lib/releases";
import { useRelease } from "@/lib/use-release";

/** Omarchy/Arch guide; other Linux desktops are intentionally not published. */
export function LinuxGuide() {
  const { release, loading, stale, refresh } = useRelease();
  const asset = omarchyAsset(release);
  const checksums = checksumsAsset(release);
  const unsigned = unsignedAsset(release);

  const filename = asset?.name ?? `konneva-${release.version}-1-x86_64.pkg.tar.zst`;
  const href = asset?.url ?? release.pageUrl;
  const published = formatDate(release.publishedAt);

  return (
    <>
      <header className="guide-head">
        <a className="back-link" href="/#platforms">
          ← All downloads
        </a>
        <p className="eyebrow">Omarchy / Arch · direct package</p>
        <h1>Konneva for Linux</h1>
        <p className="lede">
          A native package for Omarchy 4 and Arch. Install it with pacman, launch the widget, and
          let it handle the Sophos portal in the background.
        </p>
      </header>

      <GuideDownload
        platform="Linux"
        version={release.version}
        published={published}
        filename={filename}
        size={asset?.size ?? 0}
        href={href}
        downloadLabel="Download .pkg.tar.zst"
        digest={asset?.digest ?? null}
        pageUrl={release.pageUrl}
        checksumsUrl={checksums?.url}
        unsignedUrl={unsigned?.url}
        loading={loading}
        stale={stale}
        onRefresh={refresh}
        note={
          <>
            Builds for Ubuntu, Fedora and non-Omarchy Arch desktops are paused. This package is for
            Omarchy 4 / Arch x86_64; the AUR is not required.
          </>
        }
      />

      <div className="guide-grid">
        <section aria-labelledby="linux-steps">
          <p className="eyebrow">Setup</p>
          <h2 id="linux-steps">Install in five steps.</h2>
          <ol className="guide-steps">
            <li>
              <h3>Download the package</h3>
              <p>
                Download the <code>.pkg.tar.zst</code> above and the matching{" "}
                <code>SHA256SUMS.txt</code>.
              </p>
            </li>
            <li>
              <h3>Verify the checksum</h3>
              <pre className="install-code">
                <code>{`sha256sum -c --ignore-missing SHA256SUMS.txt`}</code>
              </pre>
            </li>
            <li>
              <h3>Install with pacman</h3>
              <p>Dependencies come from the official Arch repositories.</p>
              <pre className="install-code">
                <code>{`sudo pacman -U ./${filename}`}</code>
              </pre>
            </li>
            <li>
              <h3>Start the widget</h3>
              <pre className="install-code">
                <code>konneva</code>
              </pre>
              <p>
                The widget opens at the bottom-right. Use the expand icon for the dashboard and the
                chevron to hide it to the tray.
              </p>
            </li>
            <li>
              <h3>Enable autostart</h3>
              <p>
                Turn on <strong>Start with system</strong> in Konneva Settings. On Hyprland, add{" "}
                <code>exec-once = /usr/bin/konneva --autostart</code> if your session does not honour
                XDG autostart.
              </p>
            </li>
          </ol>
          <h3 className="guide-subhead">Uninstall</h3>
          <pre className="install-code">
            <code>sudo pacman -Rns konneva</code>
          </pre>
        </section>

        <aside className="guide-aside">
          <h3>At a glance</h3>
          <dl className="guide-facts">
            <div>
              <dt>System</dt>
              <dd>Omarchy 4 / Arch, x86_64</dd>
            </div>
            <div>
              <dt>Install</dt>
              <dd>pacman direct package</dd>
            </div>
            <div>
              <dt>Runtime</dt>
              <dd>WebKitGTK 4.1, GTK 3, librsvg</dd>
            </div>
            <div>
              <dt>Credentials</dt>
              <dd>Private local file (unencrypted)</dd>
            </div>
          </dl>
          <h3>After install</h3>
          <p>
            A tray host is required. GNOME needs the AppIndicator extension; without a tray, keep
            the dashboard window open. The Hyprland window rule is session-only and does not edit
            your config.
          </p>
        </aside>
      </div>

      <PlatformSwitch current="linux" />
    </>
  );
}
