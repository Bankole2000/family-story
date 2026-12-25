import { createApp, defineAsyncComponent, h, ref, type Component } from 'vue';

// Each page is its own chunk, so one library's cost never leaks into another page.
const pages: Record<string, { title: string; page: Component }> = {
  cytoscape: { title: 'Cytoscape.js + dagre / ELK', page: defineAsyncComponent(() => import('./pages/CytoscapePage.vue')) },
  d3dag: { title: 'd3-dag + SVG + d3-zoom', page: defineAsyncComponent(() => import('./pages/D3DagPage.vue')) },
  xyflow: { title: 'Vue Flow (@xyflow/vue) + elkjs', page: defineAsyncComponent(() => import('./pages/XyFlowPage.vue')) },
  familychart: { title: 'family-chart', page: defineAsyncComponent(() => import('./pages/FamilyChartPage.vue')) },
};

const route = ref(location.hash.slice(2));
addEventListener('hashchange', () => (route.value = location.hash.slice(2)));

createApp({
  render: () => {
    const p = pages[route.value];
    if (p) return h(p.page, { key: route.value });
    return h('main', { style: 'font: 16px system-ui; padding: 1rem' }, [
      h('h1', 'Tree-view spike (TASK-018)'),
      h('p', 'Same synthetic tree on every page. Timings show at the top of each page.'),
      h(
        'ul',
        Object.entries(pages).map(([k, v]) => h('li', h('a', { href: `#/${k}` }, v.title))),
      ),
    ]);
  },
}).mount('#app');
