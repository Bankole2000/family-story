import { describe, expect, expectTypeOf, it } from 'vitest';
import { createApiClient, type HealthResponse } from './index';

/** A stand-in for the api: records each request and answers with `body` and `status`. */
function stubFetch(status: number, body: unknown) {
  const calls: Request[] = [];
  const fetch = async (input: Request) => {
    calls.push(input);
    return new Response(JSON.stringify(body), {
      status,
      headers: { 'content-type': 'application/json', 'x-request-id': 'req-1' },
    });
  };
  return { fetch, calls };
}

const healthy: HealthResponse = {
  status: 'ok',
  version: '0.1.0',
  checks: { postgres: 'ok', neo4j: 'ok' },
};

describe('createApiClient', () => {
  it('calls GET /health on the base URL and returns the typed body', async () => {
    const stub = stubFetch(200, healthy);
    const api = createApiClient('http://127.0.0.1:18084', { fetch: stub.fetch });
    const { data, error, response } = await api.GET('/health');

    expect(stub.calls).toHaveLength(1);
    expect(stub.calls[0]?.method).toBe('GET');
    expect(stub.calls[0]?.url).toBe('http://127.0.0.1:18084/health');
    expect(response.status).toBe(200);
    expect(error).toBeUndefined();
    expect(data).toEqual(healthy);

    // Typed from the spec: status and checks use the spec's enums.
    expectTypeOf(data).toEqualTypeOf<HealthResponse | undefined>();
    expectTypeOf<HealthResponse['status']>().toEqualTypeOf<'ok' | 'degraded'>();
    expectTypeOf<HealthResponse['checks'][string]>().toEqualTypeOf<'ok' | 'error'>();
  });

  it('returns a 503 health body in error', async () => {
    const degraded = { ...healthy, status: 'degraded', checks: { postgres: 'ok', neo4j: 'error' } };
    const stub = stubFetch(503, degraded);
    const { data, error, response } = await createApiClient('http://api.test', {
      fetch: stub.fetch,
    }).GET('/health');
    expect(response.status).toBe(503);
    expect(data).toBeUndefined();
    expect(error).toEqual(degraded);
  });

  it('ignores a trailing slash on the base URL', async () => {
    const stub = stubFetch(200, healthy);
    await createApiClient('http://api.test/', { fetch: stub.fetch }).GET('/health');
    expect(stub.calls[0]?.url).toBe('http://api.test/health');
  });

  it('only accepts paths in the spec', () => {
    const api = createApiClient('http://api.test');
    // @ts-expect-error: '/nope' is not a path in openapi.json
    expectTypeOf(api.GET).toBeCallableWith('/nope');
  });
});
