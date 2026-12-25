<script setup lang="ts">
// Cytoscape.js (canvas) with a layered layout: dagre or ELK via the cytoscape extensions.
// The layout itself runs headless through engines.ts, so this page and the benchmark
// measure the same thing; the canvas then draws preset positions.
import cytoscape, { type Core } from 'cytoscape';
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import Controls from '../Controls.vue';
import { layout } from '../engines';
import { painted, timed, useSpike } from '../spike';

const s = useSpike();
const engine = ref<'cytoscape-dagre' | 'cytoscape-elk'>('cytoscape-dagre');
const el = ref<HTMLDivElement>();
let cy: Core | undefined;

const style = [
  { selector: 'node', style: { label: 'data(label)', 'text-valign': 'center', 'font-size': 11, width: 120, height: 44, shape: 'round-rectangle', 'background-color': '#e8eef7', 'border-width': 1, 'border-color': '#7a8fb3' } },
  { selector: 'node.union', style: { width: 6, height: 6, label: '', 'background-color': '#555', shape: 'ellipse' } },
  { selector: 'node.pet', style: { 'background-color': '#f7efe0', shape: 'ellipse' } },
  { selector: 'edge', style: { width: 1.5, 'line-color': '#555', 'curve-style': 'taxi', 'taxi-direction': 'downward' } },
  { selector: 'edge.ended', style: { 'line-style': 'dashed', 'line-color': '#b55' } },
  { selector: 'edge.nonfamily', style: { 'curve-style': 'bezier', 'line-style': 'dotted', 'line-color': '#2a9d5c', width: 2 } },
];

async function render() {
  const t = s.tree.value;
  const g = s.graph.value;
  const pos = await timed(s.timings, 'layout', () => layout(engine.value, t, g));
  await timed(s.timings, 'render', async () => {
    cy?.destroy();
    const label = new Map(t.people.map((p) => [p.id, p]));
    const ended = new Set(t.links.filter((l) => l.ended).flatMap((l) => [`${l.source}>u:${[l.source, l.target].sort().join('+')}`, `${l.target}>u:${[l.source, l.target].sort().join('+')}`]));
    cy = cytoscape({
      container: el.value,
      style: style as never,
      layout: { name: 'preset' },
      elements: [
        ...[...pos].map(([id, p]) => ({
          data: { id, label: label.get(id)?.name ?? '' },
          position: { ...p },
          classes: [id.startsWith('u:') ? 'union' : '', label.get(id)?.kind === 'pet' ? 'pet' : ''].join(' '),
        })),
        ...g.edges.map((e) => ({ data: e, classes: ended.has(e.id) ? 'ended' : '' })),
        ...s.nonFamilyLinks.value.map((l) => ({ data: { id: l.id, source: l.source, target: l.target }, classes: 'nonfamily' })),
      ],
      autoungrabify: true,
    });
    applyNonFamily();
    centre();
    await painted();
  });
}

function applyNonFamily() {
  if (!cy) return;
  const sat = new Set(s.graph.value.satellites.map((x) => x.id));
  // Hide or show without touching positions: no re-layout.
  cy.batch(() => {
    cy!.edges('.nonfamily').style('display', s.showNonFamily.value ? 'element' : 'none');
    cy!.nodes().filter((n) => sat.has(n.id())).style('display', s.showNonFamily.value ? 'element' : 'none');
  });
}
function centre() {
  const n = cy?.getElementById(s.centreId.value);
  if (n?.nonempty()) cy!.animate({ center: { eles: n }, zoom: 1.2 }, { duration: 300 });
}

watch(s.dataset, () => s.load());
watch([s.tree, engine], render);
watch(s.showNonFamily, () => timed(s.timings, 'toggle', applyNonFamily));
watch(s.centreId, centre);
onMounted(() => {
  s.centreId.value = s.tree.value.rootId;
  render();
});
onBeforeUnmount(() => cy?.destroy());
</script>

<template>
  <Controls
    v-model:dataset="s.dataset.value"
    v-model:show-non-family="s.showNonFamily.value"
    v-model:centre-id="s.centreId.value"
    :people="s.people.value"
    :timings="s.timings.value"
    title="Cytoscape.js"
    note="Pinch, drag and wheel are built in."
    @add-child="s.addChild"
  />
  <label class="engine">
    Layout
    <select v-model="engine">
      <option value="cytoscape-dagre">dagre</option>
      <option value="cytoscape-elk">ELK layered</option>
    </select>
  </label>
  <div ref="el" class="canvas" />
</template>

<style scoped>
.canvas {
  position: absolute;
  inset: 5.5rem 0 0 0;
}
.engine {
  font: 14px system-ui;
  padding: 0.25rem 0.5rem;
  display: block;
}
</style>
