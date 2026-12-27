import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  cacheComponents: true,
  partialPrefetching: true,
  // public/ is served with max-age=0. Engines are named by their content, so they keep for good; media and fonts for a day.
  async headers() {
    const day = "public, max-age=86400, stale-while-revalidate=604800";
    const rules = { "/engine/:path*": "public, max-age=31536000, immutable", "/fonts/:path*": day, "/img/:path*": day, "/hero/media/:path*": day };
    return Object.entries(rules).map(([source, value]) => ({ source, headers: [{ key: "Cache-Control", value }] }));
  },
};

export default nextConfig;
