import { describe, expect, it } from 'vitest';
import { mount } from '@vue/test-utils';
import { ApiStatus } from '../index';

describe('ApiStatus', () => {
  it('shows ok with each check and the version', () => {
    const w = mount(ApiStatus, {
      props: { status: 'ok', checks: { postgres: 'ok', neo4j: 'ok' }, version: '0.1.0' },
    });
    expect(w.attributes('data-status')).toBe('ok');
    expect(w.attributes('role')).toBe('status');
    expect(w.text()).toContain('API status: Working');
    expect(w.text()).toContain('version 0.1.0');
    const checks = w.findAll('[data-check]');
    // Sorted by name, each state written in text.
    expect(checks.map((c) => c.text())).toEqual(['neo4j: ok', 'postgres: ok']);
  });

  it('shows degraded and names the failing check in text', () => {
    const w = mount(ApiStatus, {
      props: { status: 'degraded', checks: { postgres: 'ok', neo4j: 'error' } },
    });
    expect(w.text()).toContain('API status: Partly working');
    expect(w.get('[data-check="neo4j"]').text()).toBe('neo4j: error');
    expect(w.get('[data-check="postgres"]').text()).toBe('postgres: ok');
    expect(w.text()).not.toContain('version');
  });

  it('shows unreachable with a hint and no checks', () => {
    const w = mount(ApiStatus, { props: { status: 'unreachable' } });
    expect(w.text()).toContain('API status: Unreachable');
    expect(w.text()).toContain("can't reach the API");
    expect(w.find('ul').exists()).toBe(false);
  });

  it('treats any check state other than ok as an error', () => {
    const w = mount(ApiStatus, { props: { status: 'degraded', checks: { neo4j: 'timeout' } } });
    expect(w.get('[data-check="neo4j"]').text()).toBe('neo4j: error');
  });
});
