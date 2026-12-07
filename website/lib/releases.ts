export const GITHUB_REPO = "TalibMushtaq/Konneva";
export const GITHUB_URL = `https://github.com/${GITHUB_REPO}`;
export const FALLBACK_VERSION = "0.2.3";

const RELEASES_API = `https://api.github.com/repos/${GITHUB_REPO}/releases?per_page=30`;
const UPDATE_MANIFEST = `https://raw.githubusercontent.com/${GITHUB_REPO}/main/update.json`;

export type ReleaseAsset = {
  name: string;
  size: number;
  url: string;
  digest: string | null;
};

export type ReleaseInfo = {
  version: string;
  tag: string;
  publishedAt: string | null;
  pageUrl: string;
  assets: ReleaseAsset[];
  source: "github" | "manifest" | "fallback";
};

type GitHubRelease = {
  tag_name?: string;
  html_url?: string;
  published_at?: string | null;
  draft?: boolean;
  assets?: {
    name?: string;
    size?: number;
    browser_download_url?: string;
    digest?: string | null;
  }[];
};

function normalizeVersion(tag: string): string {
  return tag.replace(/^v/i, "").trim();
}

function isVersion(value: string): boolean {
  return /^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/.test(value);
}

/** Numeric comparison for the simple x.y.z tags used by Konneva releases. */
export function compareVersions(left: string, right: string): number {
  const a = normalizeVersion(left).split(/[.+-]/);
  const b = normalizeVersion(right).split(/[.+-]/);
  for (let index = 0; index < Math.max(a.length, b.length); index += 1) {
    const leftPart = Number.parseInt(a[index] ?? "0", 10) || 0;
    const rightPart = Number.parseInt(b[index] ?? "0", 10) || 0;
    if (leftPart !== rightPart) return leftPart - rightPart;
  }
  return 0;
}

function assetUrl(version: string, name: string): string {
  return `https://github.com/${GITHUB_REPO}/releases/download/v${version}/${name}`;
}

function fallbackAssets(version: string): ReleaseAsset[] {
  return [
    {
      name: `Konneva_${version}_x64-setup.exe`,
      size: 0,
      url: assetUrl(version, `Konneva_${version}_x64-setup.exe`),
      digest: null,
    },
    {
      name: "SHA256SUMS.txt",
      size: 0,
      url: assetUrl(version, "SHA256SUMS.txt"),
      digest: null,
    },
    {
      name: `konneva-${version}-1-x86_64.pkg.tar.zst`,
      size: 0,
      url: assetUrl(version, `konneva-${version}-1-x86_64.pkg.tar.zst`),
      digest: null,
    },
    {
      name: `Konneva-${version}-android.apk`,
      size: 0,
      url: assetUrl(version, `Konneva-${version}-android.apk`),
      digest: null,
    },
    {
      name: "UNSIGNED-PILOT.txt",
      size: 0,
      url: assetUrl(version, "UNSIGNED-PILOT.txt"),
      digest: null,
    },
  ];
}

export function fallbackRelease(): ReleaseInfo {
  return {
    version: FALLBACK_VERSION,
    tag: `v${FALLBACK_VERSION}`,
    publishedAt: null,
    pageUrl: `${GITHUB_URL}/releases/tag/v${FALLBACK_VERSION}`,
    assets: fallbackAssets(FALLBACK_VERSION),
    source: "fallback",
  };
}

function manifestRelease(version: string): ReleaseInfo {
  return {
    version,
    tag: `v${version}`,
    publishedAt: null,
    pageUrl: `${GITHUB_URL}/releases/tag/v${version}`,
    assets: fallbackAssets(version),
    source: "manifest",
  };
}

function fromGitHubRelease(release: GitHubRelease): ReleaseInfo | null {
  const version = normalizeVersion(release.tag_name ?? "");
  if (!isVersion(version) || !release.html_url) return null;

  return {
    version,
    tag: `v${version}`,
    publishedAt: release.published_at ?? null,
    pageUrl: release.html_url,
    assets: (release.assets ?? [])
      .filter((asset) => asset.name && asset.browser_download_url)
      .map((asset) => ({
        name: asset.name as string,
        size: asset.size ?? 0,
        url: asset.browser_download_url as string,
        digest: asset.digest ?? null,
      })),
    source: "github",
  };
}

/**
 * Fetch the newest published release, including pre-releases. The public
 * GitHub API is rate-limited, so fall back to the small `update.json` manifest
 * and finally to the version bundled with this site.
 */
export async function fetchLatestRelease(signal?: AbortSignal): Promise<ReleaseInfo> {
  try {
    const response = await fetch(RELEASES_API, {
      headers: { Accept: "application/vnd.github+json" },
      cache: "no-store",
      signal,
    });
    if (!response.ok) throw new Error(`GitHub releases returned ${response.status}`);

    const releases = (await response.json()) as GitHubRelease[];
    const candidates = releases
      .filter((release) => !release.draft)
      .map(fromGitHubRelease)
      .filter((release): release is ReleaseInfo => release !== null)
      .sort((left, right) => compareVersions(right.version, left.version));

    if (candidates.length > 0) return candidates[0];
  } catch (error) {
    if (signal?.aborted) throw error;
  }

  try {
    const response = await fetch(UPDATE_MANIFEST, { cache: "no-store", signal });
    if (!response.ok) throw new Error(`manifest returned ${response.status}`);
    const manifest = (await response.json()) as { version?: unknown };
    const version = typeof manifest.version === "string"
      ? normalizeVersion(manifest.version)
      : "";
    if (isVersion(version)) return manifestRelease(version);
  } catch (error) {
    if (signal?.aborted) throw error;
  }

  return fallbackRelease();
}

export function windowsAsset(release: ReleaseInfo): ReleaseAsset | undefined {
  const executable = release.assets.filter((asset) => asset.name.toLowerCase().endsWith(".exe"));
  return executable.find((asset) => asset.name.toLowerCase().includes("setup")) ?? executable[0];
}

export function omarchyAsset(release: ReleaseInfo): ReleaseAsset | undefined {
  return release.assets.find(
    (asset) => asset.name.endsWith(".pkg.tar.zst") && !asset.name.includes("-debug"),
  );
}

export function androidAsset(release: ReleaseInfo): ReleaseAsset | undefined {
  return release.assets.find(
    (asset) => asset.name.endsWith(".apk") && !asset.name.includes("-debug"),
  );
}

export function checksumsAsset(release: ReleaseInfo): ReleaseAsset | undefined {
  return release.assets.find((asset) => asset.name === "SHA256SUMS.txt");
}

export function unsignedAsset(release: ReleaseInfo): ReleaseAsset | undefined {
  return release.assets.find((asset) => asset.name === "UNSIGNED-PILOT.txt");
}

export function formatBytes(bytes: number): string {
  if (!bytes || bytes < 0) return "Size shown on GitHub";
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function shortDigest(digest: string | null): string | null {
  if (!digest) return null;
  const value = digest.replace(/^sha256:/i, "");
  return value.length > 24 ? `${value.slice(0, 12)}…${value.slice(-8)}` : value;
}

export function fullDigest(digest: string | null): string | null {
  if (!digest) return null;
  return digest.replace(/^sha256:/i, "");
}

export function formatDate(value: string | null): string | null {
  if (!value) return null;
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return null;
  return new Intl.DateTimeFormat("en", { day: "numeric", month: "short", year: "numeric" }).format(date);
}
