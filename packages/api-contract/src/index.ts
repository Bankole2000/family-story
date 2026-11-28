// Public API of @family-story/api-contract: the typed api client and the types generated
// from openapi.json. Nothing here is hand-written per endpoint: regenerate with
// `just contracts` after the api changes.
import createClient, { type ClientOptions } from 'openapi-fetch';
import type { components, operations, paths } from './generated/schema';

export type { components, operations, paths };

/** The api's schemas by name, e.g. `Schemas['HealthResponse']`. */
export type Schemas = components['schemas'];
export type HealthResponse = Schemas['HealthResponse'];
export type ErrorBody = Schemas['ErrorBody'];

export type ApiClient = ReturnType<typeof createClient<paths>>;

/**
 * A typed client for the api at `baseUrl` (clients read it from `VITE_API_URL`).
 * Every path, parameter and response is typed from the spec:
 * `const { data, error, response } = await createApiClient(url).GET('/health')`.
 * Responses outside 2xx arrive in `error`, e.g. a 503 health body.
 * `options` passes through to openapi-fetch (custom `fetch`, headers).
 */
export function createApiClient(
  baseUrl: string,
  options: Omit<ClientOptions, 'baseUrl'> = {},
): ApiClient {
  return createClient<paths>({ ...options, baseUrl: baseUrl.replace(/\/+$/, '') });
}
