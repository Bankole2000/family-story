import { createApiClient, type ApiClient } from '@family-story/api-contract';
import type { ApiStatusState } from '@family-story/ui';

/** The props of `ApiStatus` (M0 wave contract, plan #13). */
export interface ApiStatusView {
  status: ApiStatusState;
  checks?: Record<string, string>;
  version?: string;
}

/**
 * Asks the api's `/health` how it is. Never throws: a 200 is `ok`, a 503 health body is
 * `degraded` with its checks, and anything else (network error, another status, an
 * unexpected body) is `unreachable`.
 */
export async function fetchApiStatus(client: ApiClient): Promise<ApiStatusView> {
  try {
    const { data, error, response } = await client.GET('/health');
    if (data) return { status: data.status, checks: data.checks, version: data.version };
    if (response.status === 503 && error && 'status' in error && error.status === 'degraded') {
      return { status: 'degraded', checks: error.checks, version: error.version };
    }
    return { status: 'unreachable' };
  } catch {
    return { status: 'unreachable' };
  }
}

/** `fetchApiStatus` for the api at `baseUrl`. */
export function fetchApiStatusAt(baseUrl: string): Promise<ApiStatusView> {
  return fetchApiStatus(createApiClient(baseUrl));
}
