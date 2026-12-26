import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import FormField from './FormField.vue';

const props = { label: 'Email', name: 'email', modelValue: '' };

describe('FormField', () => {
  it('ties its label to the input and updates the model', async () => {
    const w = mount(FormField, { props });
    expect(w.get('label').attributes('for')).toBe(w.get('input').attributes('id'));
    expect(w.get('input').attributes('aria-describedby')).toBeUndefined();
    await w.get('input').setValue('ada');
    expect(w.emitted('update:modelValue')).toEqual([['ada']]);
  });

  it('ties its error to the input', () => {
    const w = mount(FormField, { props: { ...props, error: 'Required.' } });
    expect(w.get('input').attributes('aria-invalid')).toBe('true');
    expect(w.get('p').attributes('id')).toBe(w.get('input').attributes('aria-describedby'));
    expect(w.get('p').text()).toBe('Required.');
  });
});
