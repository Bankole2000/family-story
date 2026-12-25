// Which ELK options make the 500-person layout slow, and what do they buy? (TASK-018 spike)
// Each variant runs once after a warm-up; results go to results/elk-options.txt.
import { appendFileSync, mkdirSync, writeFileSync } from 'node:fs';
import ELK from 'elkjs/lib/elk.bundled.js';
import { beforeAll, it } from 'vitest';
import { syntheticTree } from '../src/data';
import { ELK_MODEL_ORDER, ELK_OPTIONS } from '../src/engines';
import { familyGraph, quality, type Positions } from '../src/layered';

const variants: Record<string, Record<string, string>> = {
  'elk defaults (no spacing set)': { 'elk.algorithm': 'layered', 'elk.direction': 'DOWN' },
  'spike options': ELK_OPTIONS,
  'spike options + model order (partners kept together)': { ...ELK_OPTIONS, ...ELK_MODEL_ORDER },
  'spike options + BRANDES_KOEPF, thoroughness 1': {
    ...ELK_OPTIONS,
    'elk.layered.nodePlacement.strategy': 'BRANDES_KOEPF',
    'elk.layered.thoroughness': '1',
  },
};

const t = syntheticTree(500);
const g = familyGraph(t);
const elk = new ELK();
const run = (layoutOptions: Record<string, string>) =>
  elk.layout({
    id: 'root',
    layoutOptions,
    children: g.nodes.map((n) => ({ id: n.id, width: n.width, height: n.height })),
    edges: g.edges.map((e) => ({ id: e.id, sources: [e.source], targets: [e.target] })),
  });

beforeAll(async () => {
  mkdirSync('results', { recursive: true });
  writeFileSync('results/elk-options.txt', `elkjs, ${g.nodes.length} layout nodes, Node ${process.version}\n`);
  await run(ELK_OPTIONS); // warm-up
}, 300_000);

it.each(Object.keys(variants))('elk %s', async (name) => {
  const s = performance.now();
  const res = await run(variants[name]);
  const ms = performance.now() - s;
  const pos: Positions = new Map();
  for (const c of res.children ?? []) pos.set(c.id, { x: c.x! + c.width! / 2, y: c.y! + c.height! / 2 });
  const q = quality(t, pos);
  appendFileSync(
    'results/elk-options.txt',
    `${name}: ${ms.toFixed(0)} ms; partners adjacent ${q.partnersAdjacent}/${q.couples}; ${JSON.stringify(q)}\n`,
  );
}, 300_000);
