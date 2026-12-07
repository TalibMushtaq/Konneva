import { GITHUB_URL } from "@/lib/releases";
import { ArrowUpRight } from "./icons";

/**
 * One header for the landing page and every guide. Platform links point at the
 * dedicated install pages so visitors never have to scan a mixed download list.
 */
export function SiteHeader() {
  return (
    <header className="site-header">
      <a className="brand" href="/" aria-label="Konneva home">
        <img src="/konneva-icon.png" alt="" width={34} height={34} />
        <span>
          <strong>Konneva</strong>
          <small>Sophos Wi-Fi, quietly handled</small>
        </span>
      </a>
      <nav aria-label="Primary">
        <a href="/windows">Windows</a>
        <a href="/linux">Linux</a>
        <a href="/android">Android</a>
        <a href="/#how">How it works</a>
        <a className="nav-github" href={GITHUB_URL} target="_blank" rel="noreferrer">
          GitHub <ArrowUpRight />
        </a>
      </nav>
    </header>
  );
}
