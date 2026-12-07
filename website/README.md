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

The only backend routes are the optional live-count endpoints:

- `GET /api/stats` returns the public active/device counts.
- `POST /api/presence` records one anonymous heartbeat.

Both read an Upstash-compatible Redis store from `KV_REST_API_URL` and
`KV_REST_API_TOKEN` (or the direct `UPSTASH_REDIS_REST_URL` /
`UPSTASH_REDIS_REST_TOKEN` names). Enable it once:

1. Open the Vercel project → **Storage** → **Upstash Redis** → create a free
   database and connect it to the project.
2. Confirm the generated `KV_REST_API_URL` and `KV_REST_API_TOKEN` variables are
   present in **Settings → Environment Variables** for Production.
3. Optionally add a long random `KONNEVA_STATS_PEPPER`.
4. Redeploy. `GET /api/stats` should return `"configured": true`.

Without it, both routes return `configured: false` and the counter simply stays
hidden; downloads and guides are unaffected.

The heartbeat contains only a random install ID, platform and version. The server
hashes the ID before storing it and never stores IP addresses; the raw install ID
is not retained. `KONNEVA_STATS_PEPPER` is optional but recommended.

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
