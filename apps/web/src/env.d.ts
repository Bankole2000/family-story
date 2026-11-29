/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** Base URL of the api. Public: it is built into the site. */
  readonly VITE_API_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
