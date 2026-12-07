import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // The page is prerendered and the live release lookup runs in the browser.
  // Keep the normal Next.js output so Vercel can use its standard builder;
  // there are no API routes or server actions.
  images: { unoptimized: true },
  reactStrictMode: true,
  // Keep Turbopack rooted at the site, not a parent workspace lockfile.
  turbopack: { root: process.cwd() },
};

export default nextConfig;
