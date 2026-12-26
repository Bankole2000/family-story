// How a client proves who is signed in: the session cookie (web) or a bearer token (app).
import type { Middleware } from 'openapi-fetch';
import type { components } from './generated/schema';

/** Where a token client keeps its session token, e.g. the OS keychain. */
export interface TokenStore {
  /** The stored token, or null while signed out. Read before every request. */
  getToken: () => string | null | undefined | Promise<string | null | undefined>;
  /** Called with the new token after signing in, and with null after signing out. */
  setToken: (token: string | null) => void | Promise<void>;
}

/** `"cookie"` for the web's `fs_session` cookie, or a token store for the app. */
export type ApiAuth = 'cookie' | TokenStore;

const SAFE_METHODS = new Set(['GET', 'HEAD', 'OPTIONS']);
const SIGN_IN_PATHS = new Set(['/v1/auth/signin', '/v1/auth/signup', '/v1/auth/google']);
const SIGN_OUT_PATH = '/v1/auth/signout';

/** Marks unsafe requests as the client's own; the api refuses cookie sessions without it. */
export const csrfHeader: Middleware = {
  onRequest({ request }) {
    if (!SAFE_METHODS.has(request.method)) request.headers.set('X-CSRF', '1');
    return request;
  },
};

/** Sends the stored token, and keeps the store up to date on signing in and out. */
export function bearerToken(store: TokenStore): Middleware {
  return {
    async onRequest({ request }) {
      const token = await store.getToken();
      if (token) request.headers.set('Authorization', `Bearer ${token}`);
      return request;
    },
    async onResponse({ response, schemaPath }) {
      if (response.ok && SIGN_IN_PATHS.has(schemaPath)) {
        const body: components['schemas']['AuthResponse'] = await response.clone().json();
        if (body.token) await store.setToken(body.token);
      }
      // 401: the session had already ended, so its token is useless.
      if (schemaPath === SIGN_OUT_PATH && (response.ok || response.status === 401)) {
        await store.setToken(null);
      }
    },
  };
}
