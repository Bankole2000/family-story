// Runs api calls for a component, keeping the state it shows: working, or what went wrong.
import type { ErrorBody } from '@family-story/api-contract';
import { ref } from 'vue';

export interface ApiFailure {
  /** The api's error code; undefined when the api didn't answer with its error body. */
  code?: string;
  /** Text to show to the user. */
  message: string;
  /** What is wrong with each field, by the api's field name. */
  fields: Record<string, string>;
}

/** What openapi-fetch resolves to. */
interface ApiAnswer<T> {
  data?: T;
  error?: unknown;
  response: Response;
}

type ApiResult<T> = { ok: true; data: T } | { ok: false; failure: ApiFailure };

const GENERAL_MESSAGE = 'Something went wrong. Check your connection and try again.';

/** Reads the api's error body, or describes a failure without one (offline, a proxy's page). */
function toFailure(body: unknown): ApiFailure {
  const error = (body as Partial<ErrorBody> | null | undefined)?.error;
  if (!error?.message) return { message: GENERAL_MESSAGE, fields: {} };
  return { code: error.code, message: error.message, fields: error.fields ?? {} };
}

export function useApiCall() {
  const pending = ref(false);
  const failure = ref<ApiFailure | null>(null);

  async function run<T>(call: () => Promise<ApiAnswer<T>>): Promise<ApiResult<T>> {
    pending.value = true;
    failure.value = null;
    try {
      const { data, error, response } = await call();
      if (response.ok) return { ok: true, data: data as T };
      failure.value = toFailure(error);
    } catch {
      failure.value = toFailure(null);
    } finally {
      pending.value = false;
    }
    return { ok: false, failure: failure.value };
  }

  return { pending, failure, run };
}
