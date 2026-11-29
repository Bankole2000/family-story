import { expect, test } from '@playwright/test';

// The start page against a mocked api: no api or database needed.
const HEALTH = 'http://127.0.0.1:18084/health';

test('shows status ok with both checks', async ({ page }) => {
  await page.route(HEALTH, (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        status: 'ok',
        version: '0.1.0',
        checks: { postgres: 'ok', neo4j: 'ok' },
      }),
    }),
  );
  await page.goto('/');
  const status = page.locator('[data-status]');
  await expect(status).toHaveAttribute('data-status', 'ok');
  await expect(status).toContainText('API status: Working');
  await expect(page.locator('[data-check="postgres"]')).toHaveText('postgres: ok');
  await expect(page.locator('[data-check="neo4j"]')).toHaveText('neo4j: ok');
});

test('shows unreachable without an unhandled error when the api is down', async ({ page }) => {
  const errors: Error[] = [];
  page.on('pageerror', (e) => errors.push(e));
  await page.route(HEALTH, (route) => route.abort('connectionrefused'));
  await page.goto('/');
  await expect(page.locator('[data-status]')).toHaveAttribute('data-status', 'unreachable');
  expect(errors).toEqual([]);
});
