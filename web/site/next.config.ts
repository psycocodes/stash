import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  cacheComponents: true,
  partialPrefetching: true,
  // public/ is served with max-age=0; media and fonts rarely change, so let browsers keep them for a day
  async headers() {
    return ["/fonts/:path*", "/img/:path*", "/hero/media/:path*"].map((source) => ({
      source,
      headers: [{ key: "Cache-Control", value: "public, max-age=86400, stale-while-revalidate=604800" }],
    }));
  },
};

export default nextConfig;
