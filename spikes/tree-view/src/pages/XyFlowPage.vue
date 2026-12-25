<script setup lang="ts">
// Vue Flow (now @xyflow/vue 2; @vue-flow/core is deprecated) rendering DOM nodes,
// positioned by elkjs's layered layout.
import '@xyflow/vue/dist/style.css';
import { VueFlow, setupVueFlow, type Edge, type Node } from '@xyflow/vue';
import { onMounted, ref, shallowRef, watch } from 'vue';
import Controls from '../Controls.vue';
import { layout } from '../engines';
import { PERSON_H, PERSON_W, UNION } from '../layered';
import { painted, timed, useSpike } from '../spike';

const s = useSpike();
const flow = setupVueFlow({ minZoom: 0.05, maxZoom: 4, nodesDraggable: false, nodesConnectable: false });
const nodes = shallowRef<Node[]>([]);
const edges = shallowRef<Edge[]>([]);
const engine = ref<'elkjs' | 'elkjs-model-order' | 'dagre'>('elkjs');

async function render() {
  const t = s.tree.value;
  const g = s.graph.value;
  const pos = await timed(s.timings, 'layout', () => layout(engine.value, t, g));
  await timed(s.timings, 'render', async () => {
    const byId = new Map(t.people.map((p) => [p.id, p]));
    const sat = new Set(g.satellites.map((x) => x.id));
    const ended = new Set(t.links.filter((l) => l.ended).map((l) => `u:${[l.source, l.target].sort().join('+')}`));
    nodes.value = [...pos].map(([id, p]) => {
      const union = id.startsWith('u:');
      const w = union ? UNION : PERSON_W;
      const h = union ? UNION : PERSON_H;
      return {
        id,
        position: { x: p.x - w / 2, y: p.y - h / 2 },
        data: { label: union ? '' : byId.get(id)?.name },
        hidden: sat.has(id) && !s.showNonFamily.value,
        style: union
          ? { width: `${w}px`, height: `${h}px`, padding: 0, borderRadius: '50%', background: '#555', border: 0 }
          : { width: `${w}px`, height: `${h}px`, fontSize: '11px', background: byId.get(id)?.kind === 'pet' ? '#f7efe0' : '#e8eef7' },
      };
    });
    edges.value = [
      ...g.edges.map((e) => ({
        id: e.id,
        source: e.source,
        target: e.target,
        type: 'smoothstep',
        style: ended.has(e.target) ? { stroke: '#b55', strokeDasharray: '6 4' } : { stroke: '#555' },
      })),
      ...s.nonFamilyLinks.value.map((l) => ({
        id: l.id,
        source: l.source,
        target: l.target,
        hidden: !s.showNonFamily.value,
        style: { stroke: '#2a9d5c', strokeWidth: 2, strokeDasharray: '2 4' },
      })),
    ];
    await painted();
  });
  centre();
}

function applyNonFamily() {
  const sat = new Set(s.graph.value.satellites.map((x) => x.id));
  const nf = new Set(s.nonFamilyLinks.value.map((l) => l.id));
  // Only the hidden flag changes; positions stay as they are.
  nodes.value = nodes.value.map((n) => (sat.has(n.id) ? { ...n, hidden: !s.showNonFamily.value } : n));
  edges.value = edges.value.map((e) => (nf.has(e.id) ? { ...e, hidden: !s.showNonFamily.value } : e));
  return painted();
}
function centre() {
  const n = nodes.value.find((x) => x.id === s.centreId.value);
  if (n) flow.setCenter(n.position.x + PERSON_W / 2, n.position.y + PERSON_H / 2, { zoom: 1.2, duration: 300 });
}

watch(s.dataset, () => s.load());
watch([s.tree, engine], render);
watch(s.showNonFamily, () => timed(s.timings, 'toggle', applyNonFamily));
watch(s.centreId, centre);
onMounted(() => {
  s.centreId.value = s.tree.value.rootId;
  render();
});
</script>

<template>
  <Controls
    v-model:dataset="s.dataset.value"
    v-model:show-non-family="s.showNonFamily.value"
    v-model:centre-id="s.centreId.value"
    :people="s.people.value"
    :timings="s.timings.value"
    title="Vue Flow (@xyflow/vue) + elkjs"
    note="Pinch and drag come from d3-zoom inside xyflow."
    @add-child="s.addChild"
  />
  <label class="engine">
    Layout
    <select v-model="engine">
      <option value="elkjs">elkjs layered</option>
      <option value="elkjs-model-order">elkjs layered + model order (partners kept together, much slower)</option>
      <option value="dagre">@dagrejs/dagre</option>
    </select>
  </label>
  <div class="canvas">
    <VueFlow v-model:nodes="nodes" v-model:edges="edges" :only-render-visible-elements="true" />
  </div>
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
