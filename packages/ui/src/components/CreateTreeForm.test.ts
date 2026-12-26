import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { CreateTreeForm } from '../index';
import { apiError, deferred, json, mockApi, tree } from '../testing/mock-api';

describe('CreateTreeForm', () => {
  it('starts empty, as a real tree', () => {
    const w = mount(CreateTreeForm, { global: mockApi([]).global });
    expect(w.get<HTMLInputElement>('input[name="name"]').element.value).toBe('');
    expect(w.get<HTMLInputElement>('input[name="fictional"]').element.checked).toBe(false);
    expect(w.find('[role="alert"]').exists()).toBe(false);
  });

  it('shows it is working, then emits created with the tree and is ready for another', async () => {
    const answer = deferred();
    const api = mockApi([answer.promise]);
    const w = mount(CreateTreeForm, { global: api.global });
    await w.get('input[name="name"]').setValue('The Lovelace family');
    await w.get('form').trigger('submit');
    expect(w.get('button[type="submit"]').text()).toBe('Creating the tree…');
    answer.resolve(json(201, tree()));
    await flushPromises();
    expect(await api.requests[0]!.json()).toEqual({
      name: 'The Lovelace family',
      fictional: false,
    });
    expect(w.emitted('created')).toEqual([[tree()]]);
    expect(w.get('[role="status"]').text()).toBe('Created The Lovelace family.');
    expect(w.get<HTMLInputElement>('input[name="name"]').element.value).toBe('');
  });

  it('creates a fictional tree when the box is ticked', async () => {
    const api = mockApi([json(201, tree({ fictional: true }))]);
    const w = mount(CreateTreeForm, { global: api.global });
    await w.get('input[name="name"]').setValue('Middle-earth');
    await w.get('input[name="fictional"]').setValue(true);
    await w.get('form').trigger('submit');
    await flushPromises();
    expect(await api.requests[0]!.json()).toEqual({ name: 'Middle-earth', fictional: true });
    expect(w.get<HTMLInputElement>('input[name="fictional"]').element.checked).toBe(false);
  });

  it('shows a name error next to the name and keeps what was typed', async () => {
    const message = 'Enter a name of 1 to 200 characters.';
    const api = mockApi([
      apiError(422, 'validation_failed', 'Some fields are invalid.', { name: message }),
    ]);
    const w = mount(CreateTreeForm, { global: api.global });
    await w.get('input[name="name"]').setValue('  ');
    await w.get('form').trigger('submit');
    await flushPromises();
    const name = w.get<HTMLInputElement>('input[name="name"]');
    expect(w.get(`[id="${name.attributes('aria-describedby')}"]`).text()).toBe(message);
    expect(name.element.value).toBe('  ');
    expect(w.get('[role="alert"]').text()).toBe('Some fields are invalid.');
    expect(w.emitted('created')).toBeUndefined();
  });
});
