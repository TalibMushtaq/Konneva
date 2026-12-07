# Konneva website

A static Next.js landing page that lets people install Konneva directly without
visiting GitHub first.

## Local development

```bash
npm install
npm run dev
```

Open <http://localhost:3000>.

## Build

```bash
npm run build
npm run start
```

The page is prerendered at build time and the release lookup runs in the
browser. There are no API routes, server actions, database or environment
variables.

## How the latest release is found

`lib/use-release.ts` runs entirely in the browser and is shared by the landing
page and the platform guides:

1. It asks the public GitHub Releases API for the newest published release,
   including pre-releases.
2. It picks the highest semantic version and reads the asset download URLs,
   sizes and SHA-256 digests.
3. If GitHub is rate-limited or offline, it falls back to the root
   `update.json` manifest and constructs the predictable asset URLs.
4. If that also fails, it shows the known fallback version in
   `lib/releases.ts`.

The landing page shows one card per platform and links to `/windows`, `/linux`
and `/android` for the full install steps. The Windows `.exe`, Omarchy/Arch
`.pkg.tar.zst` and Android `.apk` are selected from the release assets. Other
Linux desktop support is paused, so no `.deb`/`.rpm` cards are shown.

No backend, API route, database or environment variable is required. The only
network calls are made directly by the visitor's browser to GitHub.

## Deploy on Vercel

1. Import the GitHub repository into Vercel.
2. Set **Root Directory** to `website`.
3. Framework preset: **Next.js**.
4. Build command: `npm run build`.
5. **Output Directory:** leave the default (`.next`). Do not set it to `out`.
6. Deploy. No environment variables are needed.

To show a new version, publish a GitHub release as usual. The page fetches it on
the next load; no redeploy is needed. Keep `update.json` current as a fallback
for API rate limits.
