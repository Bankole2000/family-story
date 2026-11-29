import { defineConfig, devices } from '@playwright/test';

// E2E tests of the built site, headless. Each test mocks the api (page.route), so no api
// or database is needed. Install the browser once with `just web e2e-install`.
const port = Number(process.env.WEB_PORT ?? 15177);
const baseURL = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: 'e2e',
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : 'list',
  use: { baseURL, trace: 'retain-on-failure' },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
  webServer: {
    command: 'pnpm exec vite build && pnpm exec vite preview',
    url: baseURL,
    reuseExistingServer: !process.env.CI,
    // The address the tests mock, built into the page.
    env: { VITE_API_URL: 'http://127.0.0.1:18084' },
  },
});
