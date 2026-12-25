/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  transpilePackages: [],
  // Turbopack configuration for Next.js 16+
  turbopack: {},
  webpack: (config, { isServer }) => {
    // Configure WASM modules for Noir
    if (!isServer) {
      config.resolve.fallback = {
        ...config.resolve.fallback,
        fs: false,
        Buffer: false,
      };
    }
    return config;
  },
}

module.exports = nextConfig
