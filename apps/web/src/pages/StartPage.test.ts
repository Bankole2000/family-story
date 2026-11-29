import { afterEach, describe, expect, it, vi } from 'vitest';
import { flushPromises, mount } from '@vue/test-utils';
import StartPage from './StartPage.vue';

afterEach(() => vi.unstubAllGlobals());

const okBody = { status: 'ok', version: '0.1.0', checks: { postgres: 'ok', neo4j: 'ok' } };

describe('StartPage', () => {
  it('shows the api status once /health answers', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(() =>
        Promise.resolve(
          new Response(JSON.stringify(okBody), {
            status: 200,
            headers: { 'content-type': 'application/json' },
          }),
        ),
      ),
    );
    const w = mount(StartPage, { props: { baseUrl: 'http://api.test' } });
    expect(w.text()).toContain('Checking the API');
    await flushPromises();
    expect(w.get('[data-status]').attributes('data-status')).toBe('ok');
    expect(w.text()).toContain('postgres: ok');
  });

  it('shows unreachable when the api is down', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(() => Promise.reject(new TypeError('Failed to fetch'))),
    );
    const w = mount(StartPage, { props: { baseUrl: 'http://api.test' } });
    await flushPromises();
    expect(w.get('[data-status]').attributes('data-status')).toBe('unreachable');
    expect(w.text()).toContain('Unreachable');
  });
});
