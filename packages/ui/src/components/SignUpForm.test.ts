import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { SignUpForm } from '../index';
import { apiError, deferred, json, mockApi } from '../testing/mock-api';

const account = { id: 'a1', email: 'ada@example.com', display_name: 'Ada' };

async function fillAndSubmit(w: ReturnType<typeof mount>) {
  await w.get('input[name="display_name"]').setValue('Ada');
  await w.get('input[name="email"]').setValue('ada@example.com');
  await w.get('input[name="password"]').setValue('correct horse');
  await w.get('form').trigger('submit');
}

describe('SignUpForm', () => {
  it('starts with labelled, empty fields and no error', () => {
    const w = mount(SignUpForm, { global: mockApi([]).global });
    expect(w.findAll('label').map((l) => l.text())).toEqual(['Your name', 'Email', 'Password']);
    expect(w.findAll('input').map((i) => i.element.value)).toEqual(['', '', '']);
    expect(w.find('[role="alert"]').exists()).toBe(false);
  });

  it('shows it is working, then emits signed-in with the new account', async () => {
    const answer = deferred();
    const api = mockApi([answer.promise]);
    const w = mount(SignUpForm, { global: api.global });
    await fillAndSubmit(w);
    expect(w.get('button[type="submit"]').text()).toBe('Creating your account…');
    answer.resolve(json(201, { account }));
    await flushPromises();
    expect(new URL(api.requests[0]!.url).pathname).toBe('/v1/auth/signup');
    expect(await api.requests[0]!.json()).toEqual({
      display_name: 'Ada',
      email: 'ada@example.com',
      password: 'correct horse',
      session: 'cookie',
    });
    expect(w.emitted('signed-in')).toEqual([[account]]);
    expect(w.get('[role="status"]').text()).toBe('Signed in as Ada.');
  });

  it('shows each field error next to its field', async () => {
    const fields = {
      display_name: 'Enter a name of 1 to 100 characters.',
      email: 'Enter a valid email address.',
      password: 'Use at least 10 characters.',
    };
    const api = mockApi([apiError(422, 'validation_failed', 'Some fields are invalid.', fields)]);
    const w = mount(SignUpForm, { global: api.global });
    await w.get('form').trigger('submit');
    await flushPromises();
    for (const [name, message] of Object.entries(fields)) {
      const input = w.get(`input[name="${name}"]`);
      expect(w.get(`[id="${input.attributes('aria-describedby')}"]`).text()).toBe(message);
    }
  });

  it("shows the api's message when the email is taken", async () => {
    const message = 'An account already uses this email address.';
    const api = mockApi([apiError(409, 'email_taken', message)]);
    const w = mount(SignUpForm, { global: api.global });
    await fillAndSubmit(w);
    await flushPromises();
    expect(w.get('[role="alert"]').text()).toBe(message);
    expect(w.emitted('signed-in')).toBeUndefined();
  });

  it('shows the google slot only when the platform fills it', () => {
    const { global } = mockApi([]);
    expect(mount(SignUpForm, { global }).find('.fs-google').exists()).toBe(false);
    const w = mount(SignUpForm, { global, slots: { google: '<button>Google</button>' } });
    expect(w.get('.fs-google button').text()).toBe('Google');
  });
});
