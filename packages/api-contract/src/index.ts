// Public API of @family-story/api-contract: the typed api client and the types generated
// from openapi.json. Nothing here is hand-written per endpoint: regenerate with
// `just contracts` after the api changes.
import createClient, { type Client, type ClientOptions } from 'openapi-fetch';
import { bearerToken, csrfHeader, type ApiAuth, type TokenStore } from './auth';
import type { components, operations, paths } from './generated/schema';

export type { ApiAuth, TokenStore };
export type { components, operations, paths };

/** The api's schemas by name, e.g. `Schemas['HealthResponse']`. */
export type Schemas = components['schemas'];
export type HealthResponse = Schemas['HealthResponse'];
export type ErrorBody = Schemas['ErrorBody'];
export type Account = Schemas['Account'];
export type SessionKind = Schemas['SessionKind'];
export type Tree = Schemas['Tree'];

export type ApiClient = Client<paths> & {
  /** What to send as `session` when signing in: `token` with a token store, else `cookie`. */
  readonly session: SessionKind;
};

export type ApiClientOptions = Omit<ClientOptions, 'baseUrl'> & {
  /** How requests are authenticated; without it nothing is added to them. */
  auth?: ApiAuth;
};

/**
 * A typed client for the api at `baseUrl` (clients read it from `VITE_API_URL`).
 * Every path, parameter and response is typed from the spec:
 * `const { data, error, response } = await createApiClient(url).GET('/health')`.
 * Responses outside 2xx arrive in `error`, e.g. a 503 health body.
 * `auth: 'cookie'` sends the session cookie, and `X-CSRF: 1` on unsafe methods;
 * `auth: { getToken, setToken }` sends the stored bearer token and stores the one that
 * signing in returns. Other options pass through to openapi-fetch (custom `fetch`, headers).
 */
export function createApiClient(
  baseUrl: string,
  { auth, ...options }: ApiClientOptions = {},
): ApiClient {
  const clientOptions: ClientOptions = { ...options, baseUrl: baseUrl.replace(/\/+$/, '') };
  if (auth) clientOptions.credentials = auth === 'cookie' ? 'include' : 'omit';

  const client = createClient<paths>(clientOptions);
  if (auth) client.use(auth === 'cookie' ? csrfHeader : bearerToken(auth));

  const session: SessionKind = auth && auth !== 'cookie' ? 'token' : 'cookie';
  return Object.assign(client, { session });
}
