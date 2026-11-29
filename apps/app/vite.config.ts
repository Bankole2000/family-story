import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vitest/config';

// Front-end dev server for `tauri dev`: Tauri's 1420 under the local port rule (AGENTS.md),
// so 11424. It must match `build.devUrl` in src-tauri/tauri.conf.json.
const port = 11424;
// Set by the Tauri CLI when a physical mobile device needs the dev server on the network.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [vue()],
  // Keep Tauri's errors visible in the terminal.
  clearScreen: false,
  server: {
    port,
    strictPort: true,
    host: host || '127.0.0.1',
    hmr: host ? { protocol: 'ws', host, port: port + 1 } : undefined,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  envPrefix: ['VITE_', 'TAURI_ENV_'],
  build: {
    // The oldest webviews the minimum OS versions ship (docs/TECHNICAL.md, Components):
    // Safari 14 on iOS 14 and macOS 10.15, Chromium on Windows, Android and Linux.
    target: ['es2021', 'chrome100', 'safari14'],
  },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
  },
});
