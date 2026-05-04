/** @type {import('next').NextConfig} */
const nextConfig = {
  // Required for @stellar/stellar-sdk WASM internals
  webpack: (config) => {
    config.experiments = { ...config.experiments, asyncWebAssembly: true };
    return config;
  },
};

module.exports = nextConfig;
