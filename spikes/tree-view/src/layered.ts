// Library-independent part of the layout approach (TASK-018 spike, throwaway).
//
// Approach: lay out only the family graph with a layered (Sugiyama) layout.
// Every partnership (and every single parent) becomes a small "union" node:
//   partner A -> union <- partner B, union -> each child.
// So each generation takes two layers (people, then unions), partners land on
// the same layer, and the crossing minimiser pulls them next to each other.
// Friends and pets ("satellites") are never in the layout: they are placed next
// to their anchor afterwards and their links are an overlay, so showing or
// hiding them never re-lays out the family.

import { isFamily, type Link, type TreeData } from './data';

export const PERSON_W = 120;
export const PERSON_H = 44;
export const UNION = 6;
export const NODE_SEP = 24;
export const RANK_SEP = 28;

export interface LNode {
  id: string;
  width: number;
  height: number;
  union: boolean;
}
export interface LEdge {
  id: string;
  source: string;
  target: string;
}
export interface FamilyGraph {
  nodes: LNode[];
  edges: LEdge[];
  /** Union id -> partner ids. */
  unions: Map<string, string[]>;
  satellites: { id: string; anchor: string; link: Link }[];
}
/** Node centres. */
export type Positions = Map<string, { x: number; y: number }>;

export function familyGraph(t: TreeData): FamilyGraph {
  const inFamily = new Set<string>();
  for (const l of t.links) if (isFamily(l)) inFamily.add(l.source).add(l.target);
  // A founder with no links at all is still family.
  if (!inFamily.size && t.people.length) inFamily.add(t.rootId);

  const nodes: LNode[] = t.people
    .filter((p) => inFamily.has(p.id))
    .map((p) => ({ id: p.id, width: PERSON_W, height: PERSON_H, union: false }));
  const edges: LEdge[] = [];
  const unions = new Map<string, string[]>();
  const unionKey = (ps: string[]) => `u:${[...ps].sort().join('+')}`;
  const ensureUnion = (ps: string[]) => {
    const id = unionKey(ps);
    if (!unions.has(id)) {
      unions.set(id, ps);
      nodes.push({ id, width: UNION, height: UNION, union: true });
      for (const p of ps) edges.push({ id: `${p}>${id}`, source: p, target: id });
    }
    return id;
  };

  for (const l of t.links) if (l.type === 'partner') ensureUnion([l.source, l.target]);

  const parentsOf = new Map<string, string[]>();
  for (const l of t.links)
    if (l.type === 'parent') parentsOf.set(l.target, [...(parentsOf.get(l.target) ?? []), l.source]);
  for (const [child, ps] of parentsOf) {
    const u = ensureUnion(ps.slice(0, 2));
    edges.push({ id: `${u}>${child}`, source: u, target: child });
  }

  const satellites = t.links
    .filter((l) => !isFamily(l))
    .flatMap((l) => {
      const [anchor, sat] = inFamily.has(l.source) ? [l.source, l.target] : [l.target, l.source];
      return inFamily.has(sat) ? [] : [{ id: sat, anchor, link: l }];
    });
  return { nodes, edges, unions, satellites };
}

/** Places friends and pets beside their anchor, between the anchor's row and the next. */
export function placeSatellites(g: FamilyGraph, pos: Positions): Positions {
  const count = new Map<string, number>();
  for (const s of g.satellites) {
    const a = pos.get(s.anchor);
    if (!a) continue;
    const i = count.get(s.anchor) ?? 0;
    count.set(s.anchor, i + 1);
    pos.set(s.id, { x: a.x + PERSON_W * 0.75 + i * (PERSON_W * 0.6), y: a.y + PERSON_H * 0.9 });
  }
  return pos;
}

export interface Quality {
  /** Family members laid out. */
  people: number;
  /** Family members the layout left out. */
  missing: number;
  /** Couples (partner links) whose partners share a row. */
  partnersSameRow: number;
  /** Couples with no other person between them on their row. */
  partnersAdjacent: number;
  couples: number;
  /** Parent links where the child is not below the parent. */
  childAboveParent: number;
  /** Sibling groups (same union) not all on one row. */
  siblingRowsSplit: number;
  /** Generations: distinct person rows. */
  rows: number;
  /** Person boxes overlapping each other. */
  overlaps: number;
}

/** Measures the criteria "layout by generation with partners side by side". */
export function quality(t: TreeData, pos: Positions): Quality {
  const family = familyGraph(t).nodes.filter((n) => !n.union);
  const persons = family.filter((n) => pos.has(n.id));
  const placed = (l: Link) => pos.has(l.source) && pos.has(l.target);
  const y = (id: string) => pos.get(id)?.y ?? NaN;
  const x = (id: string) => pos.get(id)?.x ?? NaN;
  const same = (a: number, b: number) => Math.abs(a - b) < 1;
  const rowsOf = new Map<number, number[]>();
  for (const p of persons) {
    const ry = Math.round(y(p.id));
    rowsOf.set(ry, [...(rowsOf.get(ry) ?? []), x(p.id)]);
  }
  const partners = t.links.filter((l) => l.type === 'partner' && placed(l));
  let sameRow = 0;
  let adjacent = 0;
  for (const l of partners) {
    if (!same(y(l.source), y(l.target))) continue;
    sameRow++;
    const [lo, hi] = [x(l.source), x(l.target)].sort((a, b) => a - b);
    const between = (rowsOf.get(Math.round(y(l.source))) ?? []).filter((v) => v > lo + 1 && v < hi - 1);
    if (!between.length) adjacent++;
  }
  const childAbove = t.links.filter(
    (l) => l.type === 'parent' && placed(l) && !(y(l.target) > y(l.source) + 1),
  ).length;

  const sibs = new Map<string, string[]>();
  const parentsOf = new Map<string, string[]>();
  for (const l of t.links)
    if (l.type === 'parent' && placed(l))
      parentsOf.set(l.target, [...(parentsOf.get(l.target) ?? []), l.source]);
  for (const [c, ps] of parentsOf) {
    const k = [...ps].sort().join('+');
    sibs.set(k, [...(sibs.get(k) ?? []), c]);
  }
  const split = [...sibs.values()].filter((cs) => new Set(cs.map((c) => Math.round(y(c)))).size > 1).length;

  let overlaps = 0;
  const sorted = persons.map((p) => ({ x: x(p.id), y: y(p.id) })).sort((a, b) => a.x - b.x);
  for (let i = 0; i < sorted.length; i++)
    for (let j = i + 1; j < sorted.length && sorted[j].x - sorted[i].x < PERSON_W - 1; j++)
      if (Math.abs(sorted[j].y - sorted[i].y) < PERSON_H - 1) overlaps++;

  return {
    people: persons.length,
    missing: family.length - persons.length,
    couples: partners.length,
    partnersSameRow: sameRow,
    partnersAdjacent: adjacent,
    childAboveParent: childAbove,
    siblingRowsSplit: split,
    rows: rowsOf.size,
    overlaps,
  };
}
