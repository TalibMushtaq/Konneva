"use client";

import { GuideDownload } from "@/components/GuideDownload";
import { PlatformSwitch } from "@/components/PlatformSwitch";
import {
  androidAsset,
  checksumsAsset,
  formatDate,
  unsignedAsset,
} from "@/lib/releases";
import { useRelease } from "@/lib/use-release";

/** Android teaching flow, including the background-location requirement. */
export function AndroidGuide() {
  const { release, loading, stale, refresh } = useRelease();
  const asset = androidAsset(release);
  const checksums = checksumsAsset(release);
  const unsigned = unsignedAsset(release);

  const filename = asset?.name ?? `Konneva-${release.version}-android.apk`;
  const href = asset?.url ?? release.pageUrl;
  const published = formatDate(release.publishedAt);

  return (
    <>
      <header className="guide-head">
        <a className="back-link" href="/#platforms">
          ← All downloads
        </a>
        <p className="eyebrow">Android · sideloaded pilot</p>
        <h1>Konneva for Android</h1>
        <p className="lede">
          A foreground service that watches the configured campus Wi-Fi, signs in only when the
          portal asks, and keeps a small ongoing notification with the current state.
        </p>
      </header>

      <GuideDownload
        platform="Android"
        version={release.version}
        published={published}
        filename={filename}
        size={asset?.size ?? 0}
        href={href}
        downloadLabel="Download APK"
        digest={asset?.digest ?? null}
        pageUrl={release.pageUrl}
        checksumsUrl={checksums?.url}
        unsignedUrl={unsigned?.url}
        loading={loading}
        stale={stale}
        onRefresh={refresh}
        note={
          <>
            Sideloaded pilot, not on Google Play. The portal is HTTP, so credentials are not
            encrypted on the local network; Konneva only sends them to a private IPv4 host.
          </>
        }
      />

      <div className="guide-grid">
        <section aria-labelledby="android-steps">
          <p className="eyebrow">Setup</p>
          <h2 id="android-steps">Install in five steps.</h2>
          <ol className="guide-steps">
            <li>
              <h3>Download the APK on the phone</h3>
              <p>
                Open this page on Android and tap <strong>Download APK</strong>. On a computer, you
                can install over USB instead:
              </p>
              <pre className="install-code">
                <code>{`adb install -r ${filename}`}</code>
              </pre>
            </li>
            <li>
              <h3>Allow the install</h3>
              <p>
                Open the downloaded file. Android asks to allow installs from your browser or file
                manager the first time; approve it for that app, not for every source.
              </p>
            </li>
            <li>
              <h3>Grant the background permissions</h3>
              <p>
                Allow notifications, location and nearby Wi-Fi. On Android 10+, set Location to{" "}
                <strong>Allow all the time</strong> in app settings so the service can read the
                SSID while the screen is off.
              </p>
            </li>
            <li>
              <h3>Save your campus login</h3>
              <p>
                Open the <strong>Settings</strong> tab and enter the Wi-Fi name (SSID) or tap{" "}
                <strong>Use current Wi-Fi</strong> to fill it and show details. Enter the portal
                host (default <code>192.168.150.1</code>), port (<code>8090</code>), username and
                password, then tap <strong>Save</strong>.
              </p>
            </li>
            <li>
              <h3>Start monitoring</h3>
              <p>
                The app returns to the <strong>Status</strong> tab. Tap <strong>Start</strong>. The
                ongoing notification shows the state and offers <strong>Log in now</strong> and{" "}
                <strong>Open</strong>.
              </p>
            </li>
          </ol>
        </section>

        <aside className="guide-aside">
          <h3>At a glance</h3>
          <dl className="guide-facts">
            <div>
              <dt>System</dt>
              <dd>Android 8+ (API 26)</dd>
            </div>
            <div>
              <dt>Package</dt>
              <dd>dev.konneva.android</dd>
            </div>
            <div>
              <dt>Permissions</dt>
              <dd>Notifications, location, nearby Wi-Fi</dd>
            </div>
            <div>
              <dt>Signing</dt>
              <dd>Local pilot key, not Play Store</dd>
            </div>
          </dl>
          <h3>After install</h3>
          <p>
            The service checks on Wi-Fi connect and every five minutes; automatic logins wait a
            random 20–30 seconds and rejected passwords pause retries. If an aggressive battery
            manager stops it, exempt Konneva from battery optimization.
          </p>
        </aside>
      </div>

      <PlatformSwitch current="android" />
    </>
  );
}
