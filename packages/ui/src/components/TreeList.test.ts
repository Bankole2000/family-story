import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { TreeList } from '../index';
import { apiError, deferred, json, mockApi, tree } from '../testing/mock-api';

describe('TreeList', () => {
  it('shows it is loading until the trees arrive', async () => {
    const answer = deferred();
    const w = mount(TreeList, { global: mockApi([answer.promise]).global });
    expect(w.get('[role="status"]').text()).toBe('Loading your trees…');
    answer.resolve(json(200, { trees: [tree()] }));
    await flushPromises();
    expect(w.find('[role="status"]').exists()).toBe(false);
    expect(w.findAll('li')).toHaveLength(1);
  });

  it('says so when there are no trees', async () => {
    const w = mount(TreeList, { global: mockApi([json(200, { trees: [] })]).global });
    await flushPromises();
    expect(w.text()).toContain('You have no trees yet.');
    expect(w.find('ul').exists()).toBe(false);
  });

  it('shows each tree with its role, and "Fictional" only on fictional trees', async () => {
    const trees = [
      tree({ id: 't1', name: 'Lovelace', role: 'owner' }),
      tree({ id: 't2', name: 'Middle-earth', role: 'contributor', fictional: true }),
      tree({ id: 't3', name: 'Byron', role: 'viewer' }),
    ];
    const w = mount(TreeList, { global: mockApi([json(200, { trees })]).global });
    await flushPromises();
    const items = w.findAll('li');
    expect(items.map((i) => i.get('button').text())).toEqual(['Lovelace', 'Middle-earth', 'Byron']);
    expect(items.map((i) => i.get('.fs-tree-list__role').text())).toEqual([
      'Owner',
      'Contributor',
      'Viewer',
    ]);
    expect(items.map((i) => i.text().includes('Fictional'))).toEqual([false, true, false]);
  });

  it("emits open-tree with the tree's id", async () => {
    const trees = [tree({ id: 't1' }), tree({ id: 't2' })];
    const w = mount(TreeList, { global: mockApi([json(200, { trees })]).global });
    await flushPromises();
    await w.findAll('li button')[1]!.trigger('click');
    expect(w.emitted('open-tree')).toEqual([['t2']]);
  });

  it("shows the api's message, and loads again on request", async () => {
    const api = mockApi([
      apiError(500, 'internal', 'Something broke on our side.'),
      json(200, { trees: [tree()] }),
    ]);
    const w = mount(TreeList, { global: api.global });
    await flushPromises();
    expect(w.get('[role="alert"]').text()).toBe('Something broke on our side.');
    expect(w.text()).not.toContain('You have no trees yet.');
    await w.get('button').trigger('click');
    await flushPromises();
    expect(w.find('[role="alert"]').exists()).toBe(false);
    expect(w.findAll('li')).toHaveLength(1);
  });
});
