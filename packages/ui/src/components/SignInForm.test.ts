import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { SignInForm } from '../index';
import { apiError, deferred, json, mockApi } from '../testing/mock-api';

const account = { id: 'a1', email: 'ada@example.com', display_name: 'Ada' };

async function fillAndSubmit(w: ReturnType<typeof mount>) {
  await w.get('input[name="email"]').setValue('ada@example.com');
  await w.get('input[name="password"]').setValue('correct horse');
  await w.get('form').trigger('submit');
}

describe('SignInForm', () => {
  it('starts with labelled, empty fields and no error', () => {
    const w = mount(SignInForm, { global: mockApi([]).global });
    for (const [name, label] of [
      ['email', 'Email'],
      ['password', 'Password'],
    ]) {
      const input = w.get<HTMLInputElement>(`input[name="${name}"]`);
      expect(input.element.value).toBe('');
      expect(w.get(`label[for="${input.attributes('id')}"]`).text()).toBe(label);
    }
    expect(w.find('[role="alert"]').exists()).toBe(false);
  });

  it('shows it is working, and sends only one request', async () => {
    const answer = deferred();
    const api = mockApi([answer.promise]);
    const w = mount(SignInForm, { global: api.global });
    await fillAndSubmit(w);
    expect(w.get('button[type="submit"]').text()).toBe('Signing in…');
    expect(w.get('button[type="submit"]').attributes('disabled')).toBeDefined();
    await w.get('form').trigger('submit');
    answer.resolve(json(200, { account }));
    await flushPromises();
    expect(api.requests).toHaveLength(1);
  });

  it('signs in and emits signed-in with the account', async () => {
    const api = mockApi([json(200, { account })]);
    const w = mount(SignInForm, { global: api.global });
    await fillAndSubmit(w);
    await flushPromises();
    expect(new URL(api.requests[0]!.url).pathname).toBe('/v1/auth/signin');
    expect(await api.requests[0]!.json()).toEqual({
      email: 'ada@example.com',
      password: 'correct horse',
      session: 'cookie',
    });
    expect(w.emitted('signed-in')).toEqual([[account]]);
    expect(w.get('[role="status"]').text()).toBe('Signed in as Ada.');
  });

  it('asks for a token session, and stores the token, with a token client', async () => {
    let stored: string | null = null;
    const api = mockApi([json(200, { account, token: 't1' })], {
      getToken: () => stored,
      setToken: (token) => {
        stored = token;
      },
    });
    const w = mount(SignInForm, { global: api.global });
    await fillAndSubmit(w);
    await flushPromises();
    expect(await api.requests[0]!.json()).toMatchObject({ session: 'token' });
    expect(stored).toBe('t1');
    expect(w.emitted('signed-in')).toEqual([[account]]);
  });

  it('shows invalid_credentials as one message, on no field', async () => {
    const message = 'The email or password is incorrect.';
    const api = mockApi([apiError(401, 'invalid_credentials', message)]);
    const w = mount(SignInForm, { global: api.global });
    await fillAndSubmit(w);
    await flushPromises();
    expect(w.findAll('[role="alert"]').map((e) => e.text())).toEqual([message]);
    expect(w.find('[aria-invalid="true"]').exists()).toBe(false);
    expect(w.emitted('signed-in')).toBeUndefined();
  });

  it('shows field errors next to their fields', async () => {
    const api = mockApi([
      apiError(422, 'validation_failed', 'Some fields are missing or invalid.', {
        password: 'Required.',
      }),
    ]);
    const w = mount(SignInForm, { global: api.global });
    await w.get('form').trigger('submit');
    await flushPromises();
    const password = w.get('input[name="password"]');
    expect(password.attributes('aria-invalid')).toBe('true');
    expect(w.get(`[id="${password.attributes('aria-describedby')}"]`).text()).toBe('Required.');
    expect(w.get('input[name="email"]').attributes('aria-invalid')).toBeUndefined();
    expect(w.get('[role="alert"]').text()).toBe('Some fields are missing or invalid.');
  });

  it('explains when the api cannot be reached, then clears the error on the next try', async () => {
    const api = mockApi([new TypeError('Failed to fetch'), json(200, { account })]);
    const w = mount(SignInForm, { global: api.global });
    await fillAndSubmit(w);
    await flushPromises();
    expect(w.get('[role="alert"]').text()).toBe(
      'Something went wrong. Check your connection and try again.',
    );
    await w.get('form').trigger('submit');
    await flushPromises();
    expect(w.find('[role="alert"]').exists()).toBe(false);
    expect(w.emitted('signed-in')).toHaveLength(1);
  });

  it('shows a general message when an error has no api body', async () => {
    const api = mockApi([new Response('<h1>Bad gateway</h1>', { status: 502 })]);
    const w = mount(SignInForm, { global: api.global });
    await fillAndSubmit(w);
    await flushPromises();
    expect(w.get('[role="alert"]').text()).toContain('Something went wrong');
    expect(w.emitted('signed-in')).toBeUndefined();
  });

  it('shows the google slot only when the platform fills it', () => {
    const { global } = mockApi([]);
    expect(mount(SignInForm, { global }).find('.fs-google').exists()).toBe(false);
    const w = mount(SignInForm, { global, slots: { google: '<button>Google</button>' } });
    expect(w.get('.fs-google button').text()).toBe('Google');
  });
});
