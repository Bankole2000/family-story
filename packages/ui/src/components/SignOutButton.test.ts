import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { SignOutButton } from '../index';
import { apiError, deferred, mockApi } from '../testing/mock-api';

describe('SignOutButton', () => {
  it('shows it is working, then emits signed-out', async () => {
    const answer = deferred();
    const api = mockApi([answer.promise]);
    const w = mount(SignOutButton, { global: api.global });
    expect(w.get('button').text()).toBe('Sign out');
    await w.get('button').trigger('click');
    expect(w.get('button').text()).toBe('Signing out…');
    expect(w.get('button').attributes('disabled')).toBeDefined();
    expect(w.emitted('signed-out')).toBeUndefined();
    answer.resolve(new Response(null, { status: 204 }));
    await flushPromises();
    expect(new URL(api.requests[0]!.url).pathname).toBe('/v1/auth/signout');
    expect(api.requests[0]!.headers.get('x-csrf')).toBe('1');
    expect(w.emitted('signed-out')).toEqual([[]]);
  });

  it('counts an already ended session as signed out', async () => {
    const api = mockApi([apiError(401, 'unauthenticated', 'Sign in first.')]);
    const w = mount(SignOutButton, { global: api.global });
    await w.get('button').trigger('click');
    await flushPromises();
    expect(w.emitted('signed-out')).toHaveLength(1);
    expect(w.find('[role="alert"]').exists()).toBe(false);
  });

  it("shows the api's message and stays usable when signing out fails", async () => {
    const api = mockApi([apiError(500, 'internal', 'Something broke on our side.')]);
    const w = mount(SignOutButton, { global: api.global });
    await w.get('button').trigger('click');
    await flushPromises();
    expect(w.get('[role="alert"]').text()).toBe('Something broke on our side.');
    expect(w.get('button').attributes('disabled')).toBeUndefined();
    expect(w.emitted('signed-out')).toBeUndefined();
  });
});
