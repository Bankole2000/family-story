// One layout function per candidate, all returning node centres for the same
// family graph (TASK-018 spike, throwaway). Pages and the benchmark both use these.

import cytoscape from 'cytoscape';
import cyDagre from 'cytoscape-dagre';
import cyElk from 'cytoscape-elk';
import dagre from '@dagrejs/dagre';
import { dagre as d3dagre } from 'd3-dag';
import ELK from 'elkjs/lib/elk.bundled.js';
import * as f3 from 'family-chart';
import type { TreeData } from './data';
import { familyGraph, NODE_SEP, placeSatellites, RANK_SEP, type FamilyGraph, type Positions } from './layered';

cytoscape.use(cyDagre);
cytoscape.use(cyElk);

export type EngineId =
  | 'cytoscape-dagre'
  | 'cytoscape-elk'
  | 'dagre'
  | 'd3-dag-fast'
  | 'd3-dag-medium'
  | 'elkjs'
  | 'elkjs-model-order'
  | 'family-chart';

export const ELK_OPTIONS = {
  'elk.algorithm': 'layered',
  'elk.direction': 'DOWN',
  'elk.spacing.nodeNode': String(NODE_SEP),
  'elk.layered.spacing.nodeNodeBetweenLayers': String(RANK_SEP),
};
/**
 * Keeps the input order where it can, so partners given next to each other stay
 * together (94% adjacent instead of 62%), but about 10x slower: see test/elk-options.test.ts.
 */
export const ELK_MODEL_ORDER = { 'elk.layered.considerModelOrder.strategy': 'NODES_AND_EDGES' };

export function cytoscapeElements(g: FamilyGraph) {
  return [
    ...g.nodes.map((n) => ({ group: 'nodes' as const, data: { id: n.id, w: n.width, h: n.height, union: n.union } })),
    ...g.edges.map((e) => ({ group: 'edges' as const, data: { id: e.id, source: e.source, target: e.target } })),
  ];
}
export const cytoscapeSizeStyle = [
  { selector: 'node', style: { width: 'data(w)', height: 'data(h)', shape: 'rectangle' } },
];

/** Runs a cytoscape layout headless (no canvas), as the benchmark does. */
export async function layoutCytoscape(g: FamilyGraph, name: 'dagre' | 'elk'): Promise<Positions> {
  const cy = cytoscape({
    headless: true,
    styleEnabled: true,
    elements: cytoscapeElements(g),
    style: cytoscapeSizeStyle as never,
  });
  const options =
    name === 'dagre'
      ? { name, rankDir: 'TB', nodeSep: NODE_SEP, rankSep: RANK_SEP, animate: false }
      : { name, animate: false, nodeDimensionsIncludeLabels: false, elk: ELK_OPTIONS };
  const layout = cy.layout(options as never);
  const done = layout.promiseOn('layoutstop');
  layout.run();
  await done;
  const pos: Positions = new Map();
  cy.nodes().forEach((n) => {
    pos.set(n.id(), { ...n.position() });
  });
  cy.destroy();
  return pos;
}

/** @dagrejs/dagre directly (no Cytoscape), as a Vue Flow page would use it. */
export function layoutDagre(g: FamilyGraph): Positions {
  const grf = new dagre.graphlib.Graph();
  grf.setGraph({ rankdir: 'TB', nodesep: NODE_SEP, ranksep: RANK_SEP });
  grf.setDefaultEdgeLabel(() => ({}));
  for (const n of g.nodes) grf.setNode(n.id, { width: n.width, height: n.height });
  for (const e of g.edges) grf.setEdge(e.source, e.target);
  dagre.layout(grf);
  const pos: Positions = new Map();
  for (const id of grf.nodes()) {
    const n = grf.node(id);
    pos.set(id, { x: n.x, y: n.y });
  }
  return pos;
}

export function layoutD3Dag(g: FamilyGraph, quality: 'fast' | 'medium'): Positions {
  const grf = new d3dagre.graphlib.Graph();
  grf.setGraph({ rankdir: 'TB', nodesep: NODE_SEP, ranksep: RANK_SEP, quality });
  grf.setDefaultEdgeLabel(() => ({}));
  for (const n of g.nodes) grf.setNode(n.id, { width: n.width, height: n.height });
  for (const e of g.edges) grf.setEdge(e.source, e.target);
  d3dagre.layout(grf);
  const pos: Positions = new Map();
  for (const id of grf.nodes()) {
    const n = grf.node(id) as { x: number; y: number };
    pos.set(id, { x: n.x, y: n.y });
  }
  return pos;
}

const elk = new ELK();
export async function layoutElk(g: FamilyGraph, modelOrder = false): Promise<Positions> {
  const res = await elk.layout({
    id: 'root',
    layoutOptions: modelOrder ? { ...ELK_OPTIONS, ...ELK_MODEL_ORDER } : ELK_OPTIONS,
    children: g.nodes.map((n) => ({ id: n.id, width: n.width, height: n.height })),
    edges: g.edges.map((e) => ({ id: e.id, sources: [e.source], targets: [e.target] })),
  });
  const pos: Positions = new Map();
  for (const c of res.children ?? []) pos.set(c.id, { x: c.x! + c.width! / 2, y: c.y! + c.height! / 2 });
  return pos;
}

/** family-chart's own data format: it has no friends or pets, so satellites are left out. */
export function familyChartData(t: TreeData, g: FamilyGraph) {
  const sat = new Set(g.satellites.map((s) => s.id));
  const byId = new Map(
    t.people
      .filter((p) => !sat.has(p.id))
      .map((p) => [
        p.id,
        {
          id: p.id,
          data: { gender: p.gender, name: p.name },
          rels: { parents: [] as string[], spouses: [] as string[], children: [] as string[] },
        },
      ]),
  );
  for (const l of t.links) {
    const a = byId.get(l.source);
    const b = byId.get(l.target);
    if (!a || !b) continue;
    if (l.type === 'parent') {
      a.rels.children.push(b.id);
      b.rels.parents.push(a.id);
    } else if (l.type === 'partner') {
      a.rels.spouses.push(b.id);
      b.rels.spouses.push(a.id);
    }
  }
  return [...byId.values()];
}

export function layoutFamilyChart(t: TreeData, g: FamilyGraph): Positions {
  const tree = f3.CalculateTree({
    data: familyChartData(t, g) as never,
    main_id: t.rootId,
    node_separation: 120 + NODE_SEP,
    level_separation: 100,
  });
  const pos: Positions = new Map();
  for (const d of tree.data) if (!pos.has(d.data.id)) pos.set(d.data.id, { x: d.x, y: d.y });
  return pos;
}

export async function layout(engine: EngineId, t: TreeData, g = familyGraph(t)): Promise<Positions> {
  let pos: Positions;
  switch (engine) {
    case 'cytoscape-dagre':
      pos = await layoutCytoscape(g, 'dagre');
      break;
    case 'cytoscape-elk':
      pos = await layoutCytoscape(g, 'elk');
      break;
    case 'dagre':
      pos = layoutDagre(g);
      break;
    case 'd3-dag-fast':
      pos = layoutD3Dag(g, 'fast');
      break;
    case 'd3-dag-medium':
      pos = layoutD3Dag(g, 'medium');
      break;
    case 'elkjs':
      pos = await layoutElk(g);
      break;
    case 'elkjs-model-order':
      pos = await layoutElk(g, true);
      break;
    case 'family-chart':
      pos = layoutFamilyChart(t, g);
      break;
  }
  return placeSatellites(g, pos);
}
