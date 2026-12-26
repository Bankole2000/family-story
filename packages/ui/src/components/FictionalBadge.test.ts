import { mount } from '@vue/test-utils';
import { expect, it } from 'vitest';
import { FictionalBadge } from '../index';

it('FictionalBadge says "Fictional" in text', () => {
  expect(mount(FictionalBadge).text()).toBe('Fictional');
});
