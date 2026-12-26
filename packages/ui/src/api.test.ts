import { createApiClient } from '@family-story/api-contract';
import { mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';
import { defineComponent, h, type App } from 'vue';
import { provideApi, useApi } from './index';

const Probe = defineComponent({
  setup(_, { expose }) {
    expose({ api: useApi() });
    return () => h('p');
  },
});

describe('useApi', () => {
  it('returns the client given to provideApi', () => {
    const client = createApiClient('http://api.test');
    const plugin = { install: (app: App) => provideApi(app, client) };
    const w = mount(Probe, { global: { plugins: [plugin] } });
    expect((w.vm as unknown as { api: unknown }).api).toBe(client);
  });

  it('says what is missing when no client was provided', () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    expect(() => mount(Probe)).toThrow('provideApi');
    warn.mockRestore();
  });
});
