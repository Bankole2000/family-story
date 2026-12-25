# Tree-view spike (TASK-018, #38): throwaway, never merged

Compares Cytoscape.js (dagre, ELK), d3-dag, Vue Flow (`@xyflow/vue`) with elkjs or dagre, and family-chart
on the same synthetic tree. Findings are in docs/TECHNICAL.md on the PR branch; this code lives only on the
`38-tree-view-spike-code` branch.

It is its own project, outside the pnpm workspace, so nothing here touches the repo's lockfile.

## Open the pages

```sh
git fetch origin 38-tree-view-spike-code
git worktree add ../tree-view-spike origin/38-tree-view-spike-code
cd ../tree-view-spike/spikes/tree-view
pnpm install --ignore-workspace
pnpm run dev        # http://127.0.0.1:15178
```

The start page links to each candidate. Each page has the same controls: sample tree or 500 people, show or
hide friends and pets, centre on a person, and "Add a child" (re-layout). Timings (layout, render, toggle) show
in the header. To test touch, open the same URL from a phone on the same network with
`pnpm run dev -- --host 0.0.0.0` (or in the Tauri app's WebView once it can load a URL).

What to look at:
- Generations on rows, partners side by side; Charles's ex-wife Fiona (dashed red union) and wife Grace.
- Maya's parents Quentin and Rosa: family-chart leaves them out when Arthur is the main person.
- Friend Priya (of Isla) and Rex the dog (Jack's): dotted green links; the checkbox hides them without moving anyone.
- 500 people: how long the page freezes on load and on "Add a child".

## Measurements

```sh
pnpm run test          # layout benchmark + checks -> results/benchmark.md, results/elk-options.txt
pnpm run bundle-size   # min+gzip per candidate   -> results/bundle-size.md
```

Layout runs in Node (no browser), median of 3 runs after a warm-up. Rendering is measured only by the pages.

## Layout approach (shared by every layered candidate)

`src/layered.ts`: each partnership (or single parent) becomes a small "union" node, partner -> union -> child,
so each generation takes two layers and partners share a row. Friends and pets are never in the layout: they are
placed next to their anchor afterwards and drawn as an overlay, so showing or hiding them never re-lays out the
family.
