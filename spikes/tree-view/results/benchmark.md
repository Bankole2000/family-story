Node v26.13.0, median of 3 runs after one warm-up, layout step only (no rendering).

| Engine | 500: layout ms | 500: re-layout after adding a child, ms | 500: family laid out (left out) | 500: partners on one row | 500: partners adjacent | 500: sibling rows split | 500: overlaps | Sample: laid out (left out) | Sample: partners adjacent |
|---|---|---|---|---|---|---|---|---|---|
| cytoscape-dagre | 1764.8 | 2078.7 | 477 (0) | 204/204 (100%) | 180/204 (88%) | 0 | 0 | 17 (0) | 4/6 (67%) |
| cytoscape-elk | 3229.1 | 2120.6 | 477 (0) | 204/204 (100%) | 143/204 (70%) | 0 | 0 | 17 (0) | 5/6 (83%) |
| dagre | 347.6 | 757.3 | 477 (0) | 204/204 (100%) | 180/204 (88%) | 0 | 0 | 17 (0) | 4/6 (67%) |
| d3-dag-fast | 169.2 | 121.9 | 477 (0) | 204/204 (100%) | 26/204 (13%) | 0 | 0 | 17 (0) | 3/6 (50%) |
| d3-dag-medium | 1851.0 | 3220.7 | 477 (0) | 204/204 (100%) | 188/204 (92%) | 0 | 0 | 17 (0) | 5/6 (83%) |
| elkjs | 1630.1 | 1773.1 | 477 (0) | 204/204 (100%) | 143/204 (70%) | 0 | 0 | 17 (0) | 5/6 (83%) |
| family-chart | 55.1 | 106.1 | 445 (32) | 188/188 (100%) | 173/188 (92%) | 0 | 0 | 15 (2) | 4/5 (80%) |
