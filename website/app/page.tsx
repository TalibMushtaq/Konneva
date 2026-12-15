import { LiveStats } from "@/components/LiveStats";
import { PlatformDownloads } from "@/components/PlatformDownloads";
import { SiteFooter } from "@/components/SiteFooter";
import { SiteHeader } from "@/components/SiteHeader";
import { WidgetPreview } from "@/components/WidgetPreview";

export default function Home() {
  return (
    <div className="page">
      <SiteHeader />

      <main>
        <section className="hero" id="top">
          <div className="hero-copy">
            <p className="eyebrow">
              <span className="eyebrow-dot" />
              Windows 11 · Omarchy/Arch · Android
            </p>
            <h1>Campus Wi-Fi that just stays connected.</h1>
            <p className="lede">
              Konneva sits quietly in your tray or notification bar, signs you in to the Sophos
              captive portal, and recovers when the session expires or Wi-Fi reconnects. No browser
              tab, no repeated password typing.
            </p>
            <div className="hero-actions">
              <a className="button primary" href="#platforms">
                Download Konneva
              </a>
              <a className="button ghost" href="#quickstart">
                Step-by-step guide
              </a>
            </div>
            <LiveStats />
            <p className="fine">
              Credentials stay on your device. Anonymous counts only. No auto-install.
            </p>
          </div>
          <WidgetPreview />
        </section>

        <PlatformDownloads />

        <section className="quickstart" id="quickstart">
          <div className="quickstart-head">
            <p className="eyebrow">Step by step</p>
            <h2>From download to connected in three steps.</h2>
            <p className="quickstart-sub">
              Choose a platform above, then follow its guide for the exact clicks. The flow is the
              same everywhere.
            </p>
          </div>
          <ol className="quickstart-steps">
            <li>
              <span className="step-number">01</span>
              <h3>Download for your device</h3>
              <p>
                Windows installer, Omarchy/Arch package or Android APK. Every build ships with a
                SHA-256 checksum.
              </p>
              <div className="quickstart-links">
                <a href="/windows">Windows guide</a>
                <a href="/linux">Linux guide</a>
                <a href="/android">Android guide</a>
              </div>
            </li>
            <li>
              <span className="step-number">02</span>
              <h3>Connect and save once</h3>
              <p>
                Join the campus Wi-Fi and enter the SSID, portal host and your login once. Konneva
                stores it locally on your device, unencrypted, so no keyring unlock is needed.
              </p>
            </li>
            <li>
              <span className="step-number">03</span>
              <h3>Start and leave it running</h3>
              <p>
                Konneva checks in the background and signs in only when the portal asks. The tray
                icon, widget or notification always shows the real state.
              </p>
            </li>
          </ol>
        </section>

        <section className="section how" id="how">
          <div className="section-head">
            <p className="eyebrow">How it works</p>
            <h2>One login. Then it gets out of the way.</h2>
          </div>
          <div className="steps">
            <article>
              <span className="step-number">01</span>
              <h3>Watch quietly</h3>
              <p>
                Every five minutes it checks whether the internet is reachable. It contacts the
                portal only when a login is actually needed.
              </p>
            </article>
            <article>
              <span className="step-number">02</span>
              <h3>One login at a time</h3>
              <p>
                Automatic logins wait a random 20–30 seconds between attempts. A rejected
                password pauses retries instead of hammering the portal.
              </p>
            </article>
            <article>
              <span className="step-number">03</span>
              <h3>Tell the truth</h3>
              <p>
                The tray, widget and notification show the real state: connected, checking, login
                required or paused.
              </p>
            </article>
          </div>
        </section>

        <section className="section privacy" id="privacy">
          <div className="privacy-copy">
            <p className="eyebrow">Privacy by default</p>
            <h2>Small by design.</h2>
            <p>
              Konneva is a single-purpose app, not a VPN or a firewall bypass. It only talks to the
              network you configured, and it refuses to send credentials through an active VPN.
            </p>
          </div>
          <div className="privacy-points">
            <div>
              <span className="point-mark">01</span>
              <strong>Local storage only</strong>
              <p>Stored unencrypted on this device. No cloud account and no password read-back.</p>
            </div>
            <div>
              <span className="point-mark">02</span>
              <strong>Anonymous counts only</strong>
              <p>
                A random install ID reports a heartbeat while connected, with no credentials, SSID
                or browsing data. Disable it in Settings.
              </p>
            </div>
            <div>
              <span className="point-mark">03</span>
              <strong>Honest failure</strong>
              <p>
                A rejected password pauses automatic retries. The portal is never hammered on your
                behalf.
              </p>
            </div>
          </div>
        </section>

        <section className="closing">
          <div>
            <p className="eyebrow">Ready when your Wi-Fi is</p>
            <h2>Pick your platform.</h2>
          </div>
          <div className="closing-links">
            <a className="button primary" href="/windows">
              Windows
            </a>
            <a className="button ghost" href="/linux">
              Linux
            </a>
            <a className="button ghost" href="/android">
              Android
            </a>
          </div>
        </section>
      </main>

      <SiteFooter />
    </div>
  );
}
