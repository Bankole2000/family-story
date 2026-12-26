// The api client shared by the screens: each app provides its own (cookie or token
// sessions) once, and components read it with useApi() (M1 wave contract, plan #60).
import type { ApiClient } from '@family-story/api-contract';
import { inject, type App, type InjectionKey } from 'vue';

const apiKey: InjectionKey<ApiClient> = Symbol('family-story-api');

/** Gives every component of `app` the api client: call it before `app.mount()`. */
export function provideApi(app: App, client: ApiClient): void {
  app.provide(apiKey, client);
}

/** The app's api client. Call it in a component's setup. */
export function useApi(): ApiClient {
  const client = inject(apiKey, null);
  if (!client) throw new Error('No api client: call provideApi(app, client) before mounting.');
  return client;
}
