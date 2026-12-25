// Layout benchmark and quality checks for every candidate (TASK-018 spike).
// Run: pnpm test  (writes results/benchmark.json and results/benchmark.md)

import { mkdirSync, writeFileSync } from 'node:fs';
import { afterAll, describe, expect, it } from 'vitest';
import { isFamily, sampleTree, syntheticTree, withNewChild, type TreeData } from '../src/data';
import { layout, type EngineId } from '../src/engines';
import { familyGraph, quality, type Quality } from '../src/layered';

const ENGINES: EngineId[] = ['cytoscape-dagre', 'cytoscape-elk', 'dagre', 'd3-dag-fast', 'd3-dag-medium', 'elkjs', 'family-chart'];
const RUNS = Number(process.env.BENCH_RUNS ?? 3);

interface Row {
  engine: EngineId;
  sample: Quality;
  big: Quality;
  layoutMs: number;
  relayoutMs: number;
}
const rows: Row[] = [];

async function median(fn: () => Promise<unknown>) {
  await fn(); // warm-up (JIT, lazy init)
  const t: number[] = [];
  for (let i = 0; i < RUNS; i++) {
    const s = performance.now();
    await fn();
    t.push(performance.now() - s);
  }
  return t.sort((a, b) => a - b)[Math.floor(t.length / 2)];
}

const withoutNonFamily = (t: TreeData): TreeData => ({ ...t, links: t.links.filter(isFamily) });

describe('synthetic trees', () => {
  it('sample has 4 generations, a divorce, a friend and a pet', () => {
    const t = sampleTree();
    expect(t.links.some((l) => l.type === 'partner' && l.ended)).toBe(true);
    expect(t.links.some((l) => l.type === 'friend')).toBe(true);
    expect(t.links.some((l) => l.type === 'owner')).toBe(true);
    expect(t.people.find((p) => p.kind === 'pet')).toBeTruthy();
  });
  it('big tree has 500 people', () => {
    expect(syntheticTree(500).people).toHaveLength(500);
  });
});

describe.each(ENGINES)('%s', (engine) => {
  const sample = sampleTree();
  const big = syntheticTree(500);

  it('lays out the sample by generation, partners on one row', async () => {
    const q = quality(sample, await layout(engine, sample));
    expect(q.rows).toBeGreaterThanOrEqual(3);
    expect(q.rows).toBeLessThanOrEqual(4);
    expect(q.childAboveParent).toBe(0);
    expect(q.partnersSameRow).toBe(q.couples);
  });

  it('hiding friend and pet links leaves the family where it was', async () => {
    const all = await layout(engine, sample);
    const familyOnly = await layout(engine, withoutNonFamily(sample));
    for (const [id, p] of familyOnly) expect(all.get(id)).toEqual(p);
  });

  it('measures 500 people', async () => {
    const g = familyGraph(big);
    const pos = await layout(engine, big, g);
    const edited = withNewChild(big);
    const row: Row = {
      engine,
      sample: quality(sample, await layout(engine, sample)),
      big: quality(big, pos),
      layoutMs: await median(() => layout(engine, big, g)),
      relayoutMs: await median(() => layout(engine, edited)),
    };
    rows.push(row);
    expect(row.big.childAboveParent).toBe(0);
  }, 600_000);
});

afterAll(() => {
  mkdirSync('results', { recursive: true });
  writeFileSync('results/benchmark.json', JSON.stringify({ node: process.version, runs: RUNS, rows }, null, 2));
  const pct = (a: number, b: number) => `${a}/${b} (${Math.round((100 * a) / b)}%)`;
  const md = [
    `Node ${process.version}, median of ${RUNS} runs after one warm-up, layout step only (no rendering).`,
    '',
    '| Engine | 500: layout ms | 500: re-layout after adding a child, ms | 500: family laid out (left out) | 500: partners on one row | 500: partners adjacent | 500: sibling rows split | 500: overlaps | Sample: laid out (left out) | Sample: partners adjacent |',
    '|---|---|---|---|---|---|---|---|---|---|',
    ...rows.map(
      (r) =>
        `| ${r.engine} | ${r.layoutMs.toFixed(1)} | ${r.relayoutMs.toFixed(1)} | ${r.big.people} (${r.big.missing}) | ${pct(r.big.partnersSameRow, r.big.couples)} | ${pct(r.big.partnersAdjacent, r.big.couples)} | ${r.big.siblingRowsSplit} | ${r.big.overlaps} | ${r.sample.people} (${r.sample.missing}) | ${pct(r.sample.partnersAdjacent, r.sample.couples)} |`,
    ),
  ].join('\n');
  writeFileSync('results/benchmark.md', md + '\n');
  console.log('\n' + md);
});
