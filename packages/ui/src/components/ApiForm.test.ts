import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import ApiForm from './ApiForm.vue';

const base = {
  title: 'Create a tree',
  submitLabel: 'Create',
  pendingLabel: 'Creating…',
  pending: false,
  failure: null,
};

describe('ApiForm', () => {
  it('shows its title and submit label, and emits submit', async () => {
    const w = mount(ApiForm, { props: base });
    expect(w.get('h2').text()).toBe('Create a tree');
    expect(w.get('button').text()).toBe('Create');
    await w.get('form').trigger('submit');
    expect(w.emitted('submit')).toEqual([[]]);
  });

  it('is busy and ignores submits while pending', async () => {
    const w = mount(ApiForm, { props: { ...base, pending: true } });
    expect(w.get('form').attributes('aria-busy')).toBe('true');
    expect(w.get('button').text()).toBe('Creating…');
    await w.get('form').trigger('submit');
    expect(w.emitted('submit')).toBeUndefined();
  });

  it('shows the failure rather than an earlier success', () => {
    const failure = { message: 'No.', fields: {} };
    const w = mount(ApiForm, { props: { ...base, failure, success: 'Created.' } });
    expect(w.get('[role="alert"]').text()).toBe('No.');
    expect(w.find('[role="status"]').exists()).toBe(false);
  });
});
