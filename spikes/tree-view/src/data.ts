// Synthetic trees shared by every candidate (TASK-018 spike, throwaway).

export type PersonKind = 'human' | 'pet';
export interface Person {
  id: string;
  name: string;
  kind: PersonKind;
  gender: 'M' | 'F';
}

export type LinkType = 'parent' | 'partner' | 'friend' | 'owner';
export interface Link {
  id: string;
  type: LinkType;
  /** parent: the parent; partner/friend: either side; owner: the owner. */
  source: string;
  /** parent: the child; owner: the pet. */
  target: string;
  /** partner links only: true once the partnership ended (divorce). */
  ended?: boolean;
}

export interface TreeData {
  people: Person[];
  links: Link[];
  /** The person the view centres on first. */
  rootId: string;
}

export const FAMILY_TYPES: LinkType[] = ['parent', 'partner'];
export const isFamily = (l: Link) => FAMILY_TYPES.includes(l.type);

class Builder {
  people: Person[] = [];
  links: Link[] = [];
  add(id: string, name: string, gender: 'M' | 'F', kind: PersonKind = 'human') {
    this.people.push({ id, name, kind, gender });
    return id;
  }
  link(type: LinkType, source: string, target: string, ended = false) {
    this.links.push({ id: `l${this.links.length}`, type, source, target, ...(ended ? { ended } : {}) });
  }
  children(a: string, b: string | null, ...kids: string[]) {
    for (const k of kids) {
      this.link('parent', a, k);
      if (b) this.link('parent', b, k);
    }
  }
}

/**
 * The small fixture: 4 generations, partners with a divorce (Charles and Fiona),
 * siblings, a friend link (Isla and Priya) and a pet linked to its owner (Jack's dog Rex).
 */
export function sampleTree(): TreeData {
  const b = new Builder();
  const arthur = b.add('arthur', 'Arthur', 'M');
  const beatrice = b.add('beatrice', 'Beatrice', 'F');
  b.link('partner', arthur, beatrice);
  const charles = b.add('charles', 'Charles', 'M');
  const diana = b.add('diana', 'Diana', 'F');
  const edward = b.add('edward', 'Edward', 'M');
  b.children(arthur, beatrice, charles, diana, edward);

  const fiona = b.add('fiona', 'Fiona', 'F');
  const grace = b.add('grace', 'Grace', 'F');
  b.link('partner', charles, fiona, true); // divorced
  b.link('partner', charles, grace);
  const henry = b.add('henry', 'Henry', 'M');
  b.children(charles, fiona, henry);
  const isla = b.add('isla', 'Isla', 'F');
  const jack = b.add('jack', 'Jack', 'M');
  b.children(charles, grace, isla, jack);

  const kofi = b.add('kofi', 'Kofi', 'M');
  b.link('partner', diana, kofi);
  const lena = b.add('lena', 'Lena', 'F');
  b.children(diana, kofi, lena);

  const maya = b.add('maya', 'Maya', 'F');
  b.link('partner', henry, maya);
  // An in-law's own parents: a second lineage joined by marriage.
  const quentin = b.add('quentin', 'Quentin', 'M');
  const rosa = b.add('rosa', 'Rosa', 'F');
  b.link('partner', quentin, rosa);
  b.children(quentin, rosa, maya);
  const noah = b.add('noah', 'Noah', 'M');
  const olivia = b.add('olivia', 'Olivia', 'F');
  b.children(henry, maya, noah, olivia);

  const priya = b.add('priya', 'Priya (friend)', 'F');
  b.link('friend', isla, priya);
  const rex = b.add('rex', 'Rex (dog)', 'M', 'pet');
  b.link('owner', jack, rex);

  return { people: b.people, links: b.links, rootId: arthur };
}

/** Small deterministic PRNG so every run builds the same tree. */
function mulberry32(seed: number) {
  return () => {
    seed |= 0;
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * A synthetic tree of `size` people (humans, partners, friends and pets) grown
 * breadth-first from one founding couple, with divorces and remarriages.
 */
export function syntheticTree(size = 500, seed = 7): TreeData {
  const rnd = mulberry32(seed);
  const b = new Builder();
  let n = 0;
  const person = (gender: 'M' | 'F', kind: PersonKind = 'human', label = 'P') =>
    b.add(`p${n}`, `${label}${n++}`, gender, kind);
  const other = (g: 'M' | 'F'): 'M' | 'F' => (g === 'M' ? 'F' : 'M');

  const a = person('M');
  const c = person('F');
  b.link('partner', a, c);
  const queue: [string, string | null][] = [[a, c]];
  const full = () => b.people.length >= size;

  const singles: [string, 'M' | 'F'][] = [];
  while (!full()) {
    if (!queue.length) {
      // Never let the tree die out: pair the oldest single person.
      const [s, g] = singles.shift()!;
      const partner = person(other(g));
      b.link('partner', s, partner);
      queue.push([s, partner]);
      continue;
    }
    const [p1, p2] = queue.shift()!;
    const kids = 1 + Math.floor(rnd() * 4);
    for (let k = 0; k < kids && !full(); k++) {
      const g: 'M' | 'F' = rnd() < 0.5 ? 'M' : 'F';
      const kid = person(g);
      singles.push([kid, g]);
      b.children(p1, p2, kid);
      if (full()) break;
      if (rnd() < 0.7) {
        singles.pop();
        const partner = person(other(g));
        if (rnd() < 0.15 && b.people.length <= size - 2) {
          // The in-law's parents (a second lineage).
          const ia = person('M');
          const ib = person('F');
          b.link('partner', ia, ib);
          b.children(ia, ib, partner);
        }
        const divorced = rnd() < 0.12;
        b.link('partner', kid, partner, divorced);
        queue.push([kid, partner]);
        if (divorced && !full()) {
          const second = person(other(g));
          b.link('partner', kid, second);
          queue.push([kid, second]);
        }
      } else if (rnd() < 0.15) {
        queue.push([kid, null]); // single parent
      }
      if (!full() && rnd() < 0.05) {
        const friend = person(rnd() < 0.5 ? 'M' : 'F', 'human', 'Friend');
        b.link('friend', kid, friend);
      }
      if (!full() && rnd() < 0.05) {
        const pet = person('M', 'pet', 'Pet');
        b.link('owner', kid, pet);
      }
    }
  }
  return { people: b.people, links: b.links, rootId: a };
}

/** Adds one child to the first couple found: the "re-layout after an edit" case. */
export function withNewChild(t: TreeData): TreeData {
  const partner = t.links.find((l) => l.type === 'partner' && !l.ended)!;
  const id = `new${t.people.length}`;
  return {
    rootId: t.rootId,
    people: [...t.people, { id, name: 'New child', kind: 'human', gender: 'F' }],
    links: [
      ...t.links,
      { id: `${id}a`, type: 'parent', source: partner.source, target: id },
      { id: `${id}b`, type: 'parent', source: partner.target, target: id },
    ],
  };
}
