import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // The site is a static catalog + client-side GitHub release lookup. There is
  // no API route or server-side state to deploy, so export plain static files.
  output: "export",
  trailingSlash: true,
  images: { unoptimized: true },
  reactStrictMode: true,
  // Keep Turbopack rooted at the site, not a parent workspace lockfile.
  turbopack: { root: process.cwd() },
};

export default nextConfig;
