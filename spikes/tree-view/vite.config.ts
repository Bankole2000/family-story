import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [vue()],
  // One file at a time, so the timings don't compete for the CPU.
  test: { environment: 'node', include: ['test/**/*.test.ts'], fileParallelism: false },
} as never);
