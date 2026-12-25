declare module 'cytoscape-dagre';
declare module 'cytoscape-elk';
declare module 'elkjs/lib/elk.bundled.js' {
  import ELK from 'elkjs';
  export default ELK;
}
declare module '*.vue' {
  import type { DefineComponent } from 'vue';
  const c: DefineComponent;
  export default c;
}
