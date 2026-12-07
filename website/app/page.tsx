import { DownloadCard } from "@/components/DownloadCard";
import { WidgetPreview } from "@/components/WidgetPreview";
import { GITHUB_URL } from "@/lib/releases";

function SmallArrow() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M7 17L17 7M9 7h8v8" />
    </svg>
  );
}

export default function Home() {
  return (
    <main>
      <header className="site-header">
        <a className="brand" href="#top" aria-label="Konneva home">
          <img src="/konneva-icon.png" alt="" width={34} height={34} />
          <span>
            <strong>Konneva</strong>
            <small>Sophos Wi-Fi, quietly handled</small>
          </span>
        </a>
        <nav aria-label="Primary">
          <a href="#install">Install</a>
          <a href="#how">How it works</a>
          <a href="#privacy">Privacy</a>
          <a className="nav-github" href={GITHUB_URL} target="_blank" rel="noreferrer">
            GitHub <SmallArrow />
          </a>
        </nav>
      </header>

      <section className="hero" id="top">
        <div className="hero-copy">
          <p className="eyebrow">
            <span className="eyebrow-dot" />
            Windows 11 · unsigned pilot
          </p>
          <h1>Campus Wi-Fi that just stays connected.</h1>
          <p className="lede">
            Konneva sits in your tray, signs you in to the Sophos captive portal, and quietly
            recovers when the session expires or Wi-Fi reconnects. No browser tab, no repeated
            password typing.
          </p>
          <div className="hero-actions">
            <a className="button primary" href="#install">
              Get the installer
            </a>
            <a className="button ghost" href={GITHUB_URL} target="_blank" rel="noreferrer">
              View on GitHub
            </a>
          </div>
          <p className="fine">
            Credentials stay in the OS keyring. No telemetry. No auto-install.
          </p>
        </div>
        <WidgetPreview />
      </section>

      <DownloadCard />

      <section className="section how" id="how">
        <div className="section-head">
          <p className="eyebrow">How it works</p>
          <h2>One login. Then it gets out of the way.</h2>
        </div>
        <div className="steps">
          <article>
            <span className="step-number">01</span>
            <h3>Connect to Wi-Fi</h3>
            <p>
              Join the campus network in Windows. Konneva detects the SSID and the portal on your
              current gateway.
            </p>
          </article>
          <article>
            <span className="step-number">02</span>
            <h3>Save your login once</h3>
            <p>
              Your username and password go into Windows Credential Manager. Konneva verifies the
              save and never displays the password again.
            </p>
          </article>
          <article>
            <span className="step-number">03</span>
            <h3>Stay signed in</h3>
            <p>
              Every five minutes it checks whether the internet is reachable. It contacts the
              portal only when a login is actually needed.
            </p>
          </article>
        </div>
      </section>

      <section className="section privacy" id="privacy">
        <div className="privacy-copy">
          <p className="eyebrow">Privacy by default</p>
          <h2>Small by design.</h2>
          <p>
            Konneva is a single-purpose tray app, not a VPN or a firewall bypass. It only talks to
            the network you configured, and it refuses to send credentials through an active VPN.
          </p>
        </div>
        <div className="privacy-points">
          <div>
            <span className="point-mark">01</span>
            <strong>OS keyring only</strong>
            <p>No plaintext files, no cloud account, no password read-back.</p>
          </div>
          <div>
            <span className="point-mark">02</span>
            <strong>No telemetry</strong>
            <p>
              The only non-portal request is a notify-only version check. It never downloads or
              installs an update.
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
          <h2>Install once. Forget the portal.</h2>
        </div>
        <a className="button primary" href="#install">
          Download for Windows
        </a>
      </section>

      <footer>
        <div className="footer-brand">
          <img src="/konneva-icon.png" alt="" width={26} height={26} />
          <span>Konneva</span>
        </div>
        <p>
          Unsigned pilot for Windows 11. Not affiliated with or endorsed by Sophos. Use only where
          automated authentication is permitted.
        </p>
        <div className="footer-links">
          <a href={GITHUB_URL} target="_blank" rel="noreferrer">
            GitHub
          </a>
          <a href={`${GITHUB_URL}/blob/main/docs/install.md`} target="_blank" rel="noreferrer">
            Install guide
          </a>
          <a href={`${GITHUB_URL}/blob/main/LICENSE`} target="_blank" rel="noreferrer">
            MIT license
          </a>
        </div>
      </footer>
    </main>
  );
}
