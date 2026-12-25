<script setup lang="ts">
// d3-dag (Sugiyama layout) + plain SVG drawn by Vue + d3-zoom for pan, zoom and touch.
import { select } from 'd3-selection';
import { zoom, zoomIdentity, type ZoomBehavior } from 'd3-zoom';
import { computed, onMounted, ref, shallowRef, watch } from 'vue';
import Controls from '../Controls.vue';
import { layout } from '../engines';
import { PERSON_H, PERSON_W, type Positions } from '../layered';
import { painted, timed, useSpike } from '../spike';

const s = useSpike();
const engine = ref<'d3-dag-fast' | 'd3-dag-medium'>('d3-dag-medium');
const svg = ref<SVGSVGElement>();
const pos = shallowRef<Positions>(new Map());
const transform = ref('');
let zb: ZoomBehavior<SVGSVGElement, unknown>;

const people = computed(() => s.tree.value.people.filter((p) => pos.value.has(p.id)));
const unions = computed(() => [...pos.value].filter(([id]) => id.startsWith('u:')));
const ended = computed(
  () => new Set(s.tree.value.links.filter((l) => l.ended).map((l) => `u:${[l.source, l.target].sort().join('+')}`)),
);
const elbow = (a: { x: number; y: number }, b: { x: number; y: number }) => {
  const my = (a.y + b.y) / 2;
  return `M${a.x},${a.y}V${my}H${b.x}V${b.y}`;
};
const edges = computed(() =>
  s.graph.value.edges.flatMap((e) => {
    const a = pos.value.get(e.source);
    const b = pos.value.get(e.target);
    return a && b ? [{ id: e.id, d: elbow(a, b), ended: ended.value.has(e.target) }] : [];
  }),
);
const nonFamily = computed(() =>
  s.nonFamilyLinks.value.flatMap((l) => {
    const a = pos.value.get(l.source);
    const b = pos.value.get(l.target);
    return a && b ? [{ id: l.id, d: `M${a.x},${a.y}Q${(a.x + b.x) / 2},${a.y + 40} ${b.x},${b.y}` }] : [];
  }),
);
const sat = computed(() => new Set(s.graph.value.satellites.map((x) => x.id)));

async function render() {
  const p = await timed(s.timings, 'layout', () => layout(engine.value, s.tree.value, s.graph.value));
  await timed(s.timings, 'render', async () => {
    pos.value = p;
    await painted();
  });
  centre();
}
function centre() {
  const p = pos.value.get(s.centreId.value);
  if (!p || !svg.value) return;
  const { width, height } = svg.value.getBoundingClientRect();
  // No animation: d3-transition isn't a dependency of the spike.
  select(svg.value).call(zb.transform as never, zoomIdentity.translate(width / 2, height / 2).scale(1.2).translate(-p.x, -p.y));
}

watch(s.dataset, () => s.load());
watch([s.tree, engine], render);
watch(s.centreId, centre);
watch(s.showNonFamily, () => timed(s.timings, 'toggle', painted));
onMounted(() => {
  zb = zoom<SVGSVGElement, unknown>()
    .scaleExtent([0.05, 4])
    .on('zoom', (e) => (transform.value = e.transform.toString()));
  select(svg.value!).call(zb);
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
    title="d3-dag + SVG + d3-zoom"
    note="Pinch and drag come from d3-zoom."
    @add-child="s.addChild"
  />
  <label class="engine">
    Layout
    <select v-model="engine">
      <option value="d3-dag-medium">sugiyama, quality medium</option>
      <option value="d3-dag-fast">sugiyama, quality fast</option>
    </select>
  </label>
  <svg ref="svg" class="canvas">
    <g :transform="transform">
      <path v-for="e in edges" :key="e.id" :d="e.d" fill="none" :stroke="e.ended ? '#b55' : '#555'" :stroke-dasharray="e.ended ? '6 4' : undefined" />
      <g v-show="s.showNonFamily.value">
        <path v-for="e in nonFamily" :key="e.id" :d="e.d" fill="none" stroke="#2a9d5c" stroke-width="2" stroke-dasharray="2 4" />
      </g>
      <circle v-for="[id, p] in unions" :key="id" :cx="p.x" :cy="p.y" r="3" fill="#555" />
      <g
        v-for="p in people"
        v-show="s.showNonFamily.value || !sat.has(p.id)"
        :key="p.id"
        :transform="`translate(${pos.get(p.id)!.x - PERSON_W / 2},${pos.get(p.id)!.y - PERSON_H / 2})`"
      >
        <rect :width="PERSON_W" :height="PERSON_H" :rx="p.kind === 'pet' ? 22 : 6" :fill="p.kind === 'pet' ? '#f7efe0' : '#e8eef7'" stroke="#7a8fb3" />
        <text :x="PERSON_W / 2" :y="PERSON_H / 2 + 4" text-anchor="middle" font-size="11">{{ p.name }}</text>
      </g>
    </g>
  </svg>
</template>

<style scoped>
.canvas {
  position: absolute;
  inset: 5.5rem 0 0 0;
  width: 100%;
  height: calc(100% - 5.5rem);
  touch-action: none;
}
.engine {
  font: 14px system-ui;
  padding: 0.25rem 0.5rem;
  display: block;
}
</style>
