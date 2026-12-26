// Test helper: mounts components with a real api client whose requests are answered by the
// test, so no server is needed. Not exported from the package.
import { createApiClient, type ApiAuth, type Tree } from '@family-story/api-contract';
import type { App } from 'vue';
import { provideApi } from '../api';

export function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json' },
  });
}

/** The api's error body. */
export function apiError(
  status: number,
  code: string,
  message: string,
  fields?: Record<string, string>,
): Response {
  return json(status, { error: { code, message, request_id: 'req-1', fields } });
}

export function tree(overrides: Partial<Tree> = {}): Tree {
  return {
    id: 't1',
    name: 'The Lovelace family',
    visibility: 'private',
    requires_approval: true,
    fictional: false,
    role: 'owner',
    root_person_id: 'p1',
    ...overrides,
  };
}

/**
 * Answers each request with the next of `answers`: a Response, an Error to reject with
 * (the network is down), or a promise the test settles later.
 */
export function mockApi(
  answers: (Response | Error | Promise<Response>)[],
  auth: ApiAuth = 'cookie',
) {
  const requests: Request[] = [];
  const client = createApiClient('http://api.test', {
    auth,
    fetch: async (request) => {
      requests.push(request.clone());
      const answer = answers.shift();
      if (!answer) throw new Error(`Unexpected request: ${request.method} ${request.url}`);
      if (answer instanceof Error) throw answer;
      return answer;
    },
  });
  const plugin = { install: (app: App) => provideApi(app, client) };
  return { client, requests, global: { plugins: [plugin] } };
}

/** A response the test sends when it calls `resolve`, to look at the loading state. */
export function deferred() {
  let resolve!: (response: Response) => void;
  const promise = new Promise<Response>((r) => (resolve = r));
  return { promise, resolve };
}
