import { describe, expect, expectTypeOf, it, vi } from 'vitest';
import { createApiClient, type ApiAuth, type SessionKind, type TokenStore } from './index';

/** A stand-in for the api: records each request and answers with `status` and `body`. */
function stubFetch(status: number, body?: unknown) {
  const calls: Request[] = [];
  const fetch = async (input: Request) => {
    calls.push(input);
    return new Response(body === undefined ? null : JSON.stringify(body), {
      status,
      headers: { 'content-type': 'application/json' },
    });
  };
  return { fetch, calls };
}

/** A token store holding `token`, as the app's keychain does. */
function tokenStore(token: string | null) {
  const store = {
    token,
    getToken: async () => store.token,
    setToken: vi.fn(async (next: string | null) => {
      store.token = next;
    }),
  };
  return store;
}

const account = { id: 'a1', email: 'ada@example.com', display_name: 'Ada' };
const credentials = { email: account.email, password: 'correct horse' };
const errorBody = (code: string) => ({ error: { code, message: 'No.', request_id: 'r1' } });

describe('createApiClient without auth', () => {
  it('sends no credentials, X-CSRF or Authorization', async () => {
    const stub = stubFetch(201, {});
    await createApiClient('http://api.test', { fetch: stub.fetch }).POST('/v1/trees', {
      body: { name: 'Lovelace' },
    });
    expect(stub.calls[0]?.credentials).toBe('same-origin');
    expect(stub.calls[0]?.headers.has('x-csrf')).toBe(false);
    expect(stub.calls[0]?.headers.has('authorization')).toBe(false);
  });
});

describe('createApiClient in cookie mode', () => {
  it('sends cookies and X-CSRF on unsafe methods', async () => {
    const stub = stubFetch(201, {});
    const api = createApiClient('http://api.test', { auth: 'cookie', fetch: stub.fetch });
    await api.POST('/v1/trees', { body: { name: 'Lovelace' } });
    expect(stub.calls[0]?.credentials).toBe('include');
    expect(stub.calls[0]?.headers.get('x-csrf')).toBe('1');
    expect(stub.calls[0]?.headers.has('authorization')).toBe(false);
  });

  it('sends cookies without X-CSRF on safe methods', async () => {
    const stub = stubFetch(200, { trees: [] });
    const api = createApiClient('http://api.test', { auth: 'cookie', fetch: stub.fetch });
    await api.GET('/v1/trees');
    expect(stub.calls[0]?.credentials).toBe('include');
    expect(stub.calls[0]?.headers.has('x-csrf')).toBe(false);
  });

  it('asks for cookie sessions', () => {
    expect(createApiClient('http://api.test', { auth: 'cookie' }).session).toBe('cookie');
    expect(createApiClient('http://api.test').session).toBe('cookie');
  });
});

describe('createApiClient in token mode', () => {
  it('sends the bearer token, without cookies or X-CSRF', async () => {
    const stub = stubFetch(201, {});
    const api = createApiClient('http://api.test', { auth: tokenStore('t1'), fetch: stub.fetch });
    await api.POST('/v1/trees', { body: { name: 'Lovelace' } });
    expect(stub.calls[0]?.headers.get('authorization')).toBe('Bearer t1');
    expect(stub.calls[0]?.headers.has('x-csrf')).toBe(false);
    expect(stub.calls[0]?.credentials).toBe('omit');
    expect(api.session).toBe('token');
  });

  it('reads the token again for each request', async () => {
    const stub = stubFetch(200, { trees: [] });
    const store = tokenStore('t1');
    const api = createApiClient('http://api.test', { auth: store, fetch: stub.fetch });
    await api.GET('/v1/trees');
    store.token = 't2';
    await api.GET('/v1/trees');
    const sent = stub.calls.map((c) => c.headers.get('authorization'));
    expect(sent).toEqual(['Bearer t1', 'Bearer t2']);
  });

  it('sends no Authorization while signed out', async () => {
    const stub = stubFetch(200, {});
    const api = createApiClient('http://api.test', { auth: tokenStore(null), fetch: stub.fetch });
    await api.GET('/v1/meta');
    expect(stub.calls[0]?.headers.has('authorization')).toBe(false);
  });

  it('stores the token from each way of signing in, leaving the body readable', async () => {
    const store = tokenStore(null);
    const answering = (token: string) =>
      createApiClient('http://api.test/', {
        auth: store,
        fetch: stubFetch(200, { account, token }).fetch,
      });
    const { data } = await answering('in').POST('/v1/auth/signin', {
      body: { ...credentials, session: 'token' },
    });
    expect(data?.account).toEqual(account);
    expect(store.token).toBe('in');
    await answering('up').POST('/v1/auth/signup', {
      body: { ...credentials, display_name: 'Ada', session: 'token' },
    });
    expect(store.token).toBe('up');
    await answering('google').POST('/v1/auth/google', {
      body: { id_token: 'g', session: 'token' },
    });
    expect(store.token).toBe('google');
  });

  it('leaves the stored token alone when sign-in fails', async () => {
    const store = tokenStore('t1');
    const stub = stubFetch(401, errorBody('invalid_credentials'));
    const api = createApiClient('http://api.test', { auth: store, fetch: stub.fetch });
    await api.POST('/v1/auth/signin', { body: { ...credentials, session: 'token' } });
    expect(store.setToken).not.toHaveBeenCalled();
  });

  it.each([
    { status: 204, body: undefined, token: null, name: 'forgets the token on sign-out' },
    {
      status: 401,
      body: errorBody('unauthenticated'),
      token: null,
      name: 'forgets the token when the session had already ended',
    },
    { status: 500, body: errorBody('internal'), token: 't1', name: 'keeps it if sign-out fails' },
  ])('$name', async ({ status, body, token }) => {
    const store = tokenStore('t1');
    const stub = stubFetch(status, body);
    const api = createApiClient('http://api.test', { auth: store, fetch: stub.fetch });
    await api.POST('/v1/auth/signout');
    expect(stub.calls[0]?.headers.get('authorization')).toBe('Bearer t1');
    expect(store.token).toBe(token);
  });
});

describe('client option types', () => {
  it('accepts "cookie" or a complete token store', () => {
    expectTypeOf<ApiAuth>().toEqualTypeOf<'cookie' | TokenStore>();
    expectTypeOf(createApiClient('http://api.test').session).toEqualTypeOf<SessionKind>();
    // @ts-expect-error: not an auth mode
    void (() => createApiClient('http://api.test', { auth: 'bearer' }));
    // @ts-expect-error: setToken is missing
    void (() => createApiClient('http://api.test', { auth: { getToken: () => null } }));
  });
});
