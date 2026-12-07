"use client";

import { Checksum } from "@/components/Checksum";
import { ArrowRight } from "@/components/icons";
import { formatBytes } from "@/lib/releases";

type GuideDownloadProps = {
  platform: string;
  version: string;
  published: string | null;
  filename: string;
  size: number;
  href: string;
  downloadLabel: string;
  digest: string | null;
  pageUrl: string;
  checksumsUrl?: string;
  unsignedUrl?: string;
  loading: boolean;
  stale: boolean;
  onRefresh: () => void;
  note: React.ReactNode;
};

/**
 * Shared download panel for the guide pages. It mirrors the landing card but
 * adds the exact file name, size and checksum needed before running the build.
 */
export function GuideDownload({
  platform,
  version,
  published,
  filename,
  size,
  href,
  downloadLabel,
  digest,
  pageUrl,
  checksumsUrl,
  unsignedUrl,
  loading,
  stale,
  onRefresh,
  note,
}: GuideDownloadProps) {
  return (
    <section className="install guide-download" aria-labelledby="download-title">
      <div className="install-head">
        <div>
          <p className="eyebrow">{platform} download</p>
          <h2 id="download-title">Download for {platform}</h2>
          <p className="install-sub">
            Version <strong>v{version}</strong>
            {published ? ` · ${published}` : ""}
            <span className="inline-tag">Unsigned pilot</span>
          </p>
        </div>
        <button type="button" className="quiet-button" onClick={onRefresh} disabled={loading}>
          {loading ? "Checking…" : "Refresh"}
        </button>
      </div>

      <div className="install-body">
        <div className="install-main">
          <div className="os-line">
            <span className="os-dot" />
            <strong>{filename}</strong>
          </div>
          <a className="button primary install-button" href={href} download rel="noreferrer">
            {downloadLabel}
            <ArrowRight />
          </a>
          <p className="fine">{note}</p>
        </div>

        <dl className="install-meta">
          <div>
            <dt>File</dt>
            <dd>{filename}</dd>
          </div>
          <div>
            <dt>Size</dt>
            <dd>{formatBytes(size)}</dd>
          </div>
          <div>
            <dt>Version</dt>
            <dd>v{version}</dd>
          </div>
          <div>
            <dt>Source</dt>
            <dd>GitHub Releases</dd>
          </div>
        </dl>
      </div>

      <Checksum digest={digest} />

      <div className="install-links">
        <a href={pageUrl} target="_blank" rel="noreferrer">
          Release notes
        </a>
        {checksumsUrl ? (
          <a href={checksumsUrl} target="_blank" rel="noreferrer">
            All checksums
          </a>
        ) : null}
        {unsignedUrl ? (
          <a href={unsignedUrl} target="_blank" rel="noreferrer">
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
    </section>
  );
}
