// @vitest-environment node
import { describe, expect, it, vi } from 'vitest';
import { createApiClient } from '@family-story/api-contract';
import { fetchApiStatus } from './api-status';

const BASE = 'http://api.test';

function clientReturning(impl: (req: Request) => Promise<Response>) {
  return createApiClient(BASE, { fetch: vi.fn(impl) });
}

const json = (status: number, body: unknown) =>
  Promise.resolve(
    new Response(JSON.stringify(body), {
      status,
      headers: { 'content-type': 'application/json' },
    }),
  );

describe('fetchApiStatus', () => {
  it('reports ok with the checks and version from a 200', async () => {
    const client = clientReturning((req) => {
      expect(req.url).toBe(`${BASE}/health`);
      return json(200, { status: 'ok', version: '0.1.0', checks: { postgres: 'ok', neo4j: 'ok' } });
    });
    expect(await fetchApiStatus(client)).toEqual({
      status: 'ok',
      version: '0.1.0',
      checks: { postgres: 'ok', neo4j: 'ok' },
    });
  });

  it('reports degraded with the failing check from a 503 health body', async () => {
    const client = clientReturning(() =>
      json(503, {
        status: 'degraded',
        version: '0.1.0',
        checks: { postgres: 'ok', neo4j: 'error' },
      }),
    );
    expect(await fetchApiStatus(client)).toEqual({
      status: 'degraded',
      version: '0.1.0',
      checks: { postgres: 'ok', neo4j: 'error' },
    });
  });

  it('reports unreachable on a network error, without throwing', async () => {
    const client = clientReturning(() => Promise.reject(new TypeError('Failed to fetch')));
    expect(await fetchApiStatus(client)).toEqual({ status: 'unreachable' });
  });

  it('reports unreachable for other errors, such as a 500 error body', async () => {
    const client = clientReturning(() =>
      json(500, { error: { code: 'internal', message: 'Something went wrong.', request_id: 'r' } }),
    );
    expect(await fetchApiStatus(client)).toEqual({ status: 'unreachable' });
  });
});
