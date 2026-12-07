import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Pages are prerendered and the live release lookup runs in the browser.
  // Only the /api/presence and /api/stats route handlers run on the server.
  // Keep the normal Next.js output so Vercel can use its standard builder.
  images: { unoptimized: true },
  reactStrictMode: true,
  // Keep Turbopack rooted at the site, not a parent workspace lockfile.
  turbopack: { root: process.cwd() },
};

export default nextConfig;
