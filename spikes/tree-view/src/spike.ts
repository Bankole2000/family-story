// State and timing shared by the spike pages.
import { computed, ref, shallowRef } from 'vue';
import { isFamily, sampleTree, syntheticTree, withNewChild, type TreeData } from './data';
import { familyGraph } from './layered';

export function useSpike() {
  const dataset = ref<'sample' | '500'>('sample');
  const showNonFamily = ref(true);
  const centreId = ref('');
  const tree = shallowRef<TreeData>(sampleTree());
  const graph = computed(() => familyGraph(tree.value));
  const timings = ref<Record<string, string>>({});

  function load() {
    tree.value = dataset.value === 'sample' ? sampleTree() : syntheticTree(500);
    centreId.value = tree.value.rootId;
  }
  function addChild() {
    tree.value = withNewChild(tree.value);
  }
  const people = computed(() => [...tree.value.people].sort((a, b) => a.name.localeCompare(b.name)));
  const nonFamilyLinks = computed(() => tree.value.links.filter((l) => !isFamily(l)));
  return { dataset, showNonFamily, centreId, tree, graph, timings, load, addChild, people, nonFamilyLinks };
}

/** Resolves after the browser has painted the current DOM (two animation frames). */
export const painted = () => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r())));

export async function timed<T>(timings: { value: Record<string, string> }, key: string, fn: () => T | Promise<T>) {
  const s = performance.now();
  const out = await fn();
  timings.value = { ...timings.value, [key]: `${(performance.now() - s).toFixed(1)} ms` };
  return out;
}
