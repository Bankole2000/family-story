<script setup lang="ts">
// family-chart: its own family layout (d3-hierarchy around a main person) and SVG cards.
// It has no friends or pets, so those are drawn as an overlay in its view group.
import 'family-chart/styles/family-chart.css';
import * as f3 from 'family-chart';
import { onMounted, ref, watch } from 'vue';
import Controls from '../Controls.vue';
import { familyChartData } from '../engines';
import { painted, timed, useSpike } from '../spike';

const s = useSpike();
const el = ref<HTMLDivElement>();
let chart: ReturnType<typeof f3.createChart> | undefined;
const SVGNS = 'http://www.w3.org/2000/svg';

function drawOverlay() {
  if (!chart) return;
  const view = chart.svg.querySelector('g.view');
  view?.querySelector('g.nonfamily')?.remove();
  if (!view) return;
  const g = document.createElementNS(SVGNS, 'g');
  g.setAttribute('class', 'nonfamily');
  g.style.display = s.showNonFamily.value ? '' : 'none';
  const pos = new Map<string, { x: number; y: number }>();
  for (const d of chart.store.getTree()?.data ?? []) if (!pos.has(d.data.id)) pos.set(d.data.id, d);
  const byId = new Map(s.tree.value.people.map((p) => [p.id, p]));
  s.graph.value.satellites.forEach((sat, i) => {
    const a = pos.get(sat.anchor);
    if (!a) return; // anchor not in this main person's view
    const x = a.x + 110;
    const y = a.y + 70 + (i % 2) * 10;
    const path = document.createElementNS(SVGNS, 'path');
    path.setAttribute('d', `M${a.x},${a.y}Q${(a.x + x) / 2},${a.y + 50} ${x},${y}`);
    path.setAttribute('fill', 'none');
    path.setAttribute('stroke', '#2a9d5c');
    path.setAttribute('stroke-width', '2');
    path.setAttribute('stroke-dasharray', '2 4');
    const text = document.createElementNS(SVGNS, 'text');
    text.setAttribute('x', String(x));
    text.setAttribute('y', String(y + 14));
    text.setAttribute('fill', '#2a9d5c');
    text.textContent = byId.get(sat.id)?.name ?? '';
    g.append(path, text);
  });
  view.append(g);
}

async function render(initial = false) {
  await timed(s.timings, 'layout+render', async () => {
    const data = familyChartData(s.tree.value, s.graph.value);
    if (!chart || initial) {
      el.value!.innerHTML = '';
      chart = f3.createChart(el.value!, data as never).setTransitionTime(0).setCardXSpacing(160).setCardYSpacing(110);
      chart.setCardSvg().setCardDisplay([['name']]);
      chart.setAfterUpdate(drawOverlay);
      chart.updateMainId(s.tree.value.rootId);
    } else {
      chart.updateData(data as never);
    }
    chart.updateTree({ initial: true, tree_position: 'fit' });
    await painted();
  });
}

watch(s.dataset, () => {
  s.load();
});
watch(s.tree, (t, old) => render(t.rootId !== old?.rootId || t.people.length < (old?.people.length ?? 0)));
watch(s.showNonFamily, () =>
  timed(s.timings, 'toggle', () => {
    const g = chart?.svg.querySelector<SVGGElement>('g.nonfamily');
    if (g) g.style.display = s.showNonFamily.value ? '' : 'none';
    return painted();
  }),
);
// Centring means making that person the main person: family-chart re-lays out around them.
watch(s.centreId, (id) =>
  timed(s.timings, 'centre (re-layout)', async () => {
    chart?.updateMainId(id).updateTree({ tree_position: 'main_to_middle', transition_time: 300 } as never);
    await painted();
  }),
);
onMounted(() => {
  s.centreId.value = s.tree.value.rootId;
  render(true);
});
</script>

<template>
  <Controls
    v-model:dataset="s.dataset.value"
    v-model:show-non-family="s.showNonFamily.value"
    v-model:centre-id="s.centreId.value"
    :people="s.people.value"
    :timings="s.timings.value"
    title="family-chart"
    note="Shows the main person's ancestors and descendants only; centring re-roots the tree. Friends and pets are an overlay."
    @add-child="s.addChild"
  />
  <div ref="el" class="canvas f3" />
</template>

<style scoped>
.canvas {
  position: absolute;
  inset: 3.5rem 0 0 0;
  background: #fafafa;
  color: #222;
}
</style>
