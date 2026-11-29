import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vitest/config';

// Dev server on 127.0.0.1:15177: Vite's 5173 under the local port rule (AGENTS.md).
// WEB_PORT overrides it.
const port = Number(process.env.WEB_PORT ?? 15177);

export default defineConfig({
  plugins: [vue()],
  server: { host: '127.0.0.1', port, strictPort: true },
  preview: { host: '127.0.0.1', port, strictPort: true },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
  },
});
