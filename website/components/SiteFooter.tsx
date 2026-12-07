import { GITHUB_URL } from "@/lib/releases";

/**
 * Footer links stay platform-first; the old single install guide is kept as a
 * secondary link for anyone who prefers the repository copy.
 */
export function SiteFooter() {
  return (
    <footer>
      <div className="footer-brand">
        <img src="/konneva-icon.png" alt="" width={26} height={26} />
        <span>Konneva</span>
      </div>
      <p>
        Unsigned pilot for Windows 11, Omarchy/Arch and Android. Not affiliated with or endorsed by
        Sophos. Use only where automated authentication is permitted.
      </p>
      <div className="footer-links">
        <a href="/windows">Windows</a>
        <a href="/linux">Linux</a>
        <a href="/android">Android</a>
        <a href={`${GITHUB_URL}/blob/main/docs/install.md`} target="_blank" rel="noreferrer">
          Full guide
        </a>
        <a href={`${GITHUB_URL}/blob/main/LICENSE`} target="_blank" rel="noreferrer">
          MIT license
        </a>
      </div>
    </footer>
  );
}
