// Bundle size of each candidate as the tree view would import it (TASK-018 spike).
// Builds one tiny entry per candidate with Vite (Vue external: the app ships it anyway)
// and reports minified and gzipped bytes. Run: pnpm run bundle-size
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';
import { build } from 'vite';

const entries = {
  'cytoscape + cytoscape-dagre': `import c from 'cytoscape'; import d from 'cytoscape-dagre'; c.use(d); export { c };`,
  'cytoscape + cytoscape-elk (elkjs)': `import c from 'cytoscape'; import e from 'cytoscape-elk'; c.use(e); export { c };`,
  'd3-dag + d3-zoom + d3-selection': `export { dagre, sugiyama } from 'd3-dag'; export { zoom } from 'd3-zoom'; export { select } from 'd3-selection';`,
  '@xyflow/vue + elkjs': `export { VueFlow, setupVueFlow } from '@xyflow/vue'; export { default as ELK } from 'elkjs/lib/elk.bundled.js';`,
  '@xyflow/vue + @dagrejs/dagre': `export { VueFlow, setupVueFlow } from '@xyflow/vue'; export { default as dagre } from '@dagrejs/dagre';`,
  '@dagrejs/dagre alone': `export { default as dagre } from '@dagrejs/dagre';`,
  '@xyflow/vue alone': `export { VueFlow, setupVueFlow } from '@xyflow/vue';`,
  'elkjs alone (elk.bundled.js)': `export { default as ELK } from 'elkjs/lib/elk.bundled.js';`,
  'family-chart (with d3)': `export { createChart, CalculateTree } from 'family-chart';`,
};

mkdirSync('.bundle', { recursive: true });
const rows = [];
for (const [name, code] of Object.entries(entries)) {
  const slug = name.replace(/[^a-z0-9]+/gi, '-');
  const entry = join('.bundle', `${slug}.js`);
  writeFileSync(entry, code + '\n');
  const outDir = join('.bundle', 'out', slug);
  await build({
    logLevel: 'error',
    configFile: false,
    build: {
      outDir,
      emptyOutDir: true,
      lib: { entry, formats: ['es'], fileName: 'index' },
      rollupOptions: { external: ['vue'] },
      minify: true,
    },
  });
  let min = 0;
  let gz = 0;
  for (const f of readdirSync(outDir).filter((f) => f.endsWith('.js'))) {
    const buf = readFileSync(join(outDir, f));
    min += buf.length;
    gz += gzipSync(buf, { level: 9 }).length;
  }
  rows.push({ name, minKB: +(min / 1024).toFixed(1), gzipKB: +(gz / 1024).toFixed(1) });
}
const md = ['| Candidate | Minified KB | Gzipped KB |', '|---|---|---|', ...rows.map((r) => `| ${r.name} | ${r.minKB} | ${r.gzipKB} |`)].join('\n');
mkdirSync('results', { recursive: true });
writeFileSync('results/bundle-size.md', md + '\n');
console.log(md);
