# AGENTS.md — packages/ui

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this package is
- Purpose: Vue 3 components shared by the web and app clients, so each screen is built once for both (docs/TECHNICAL.md, Components). It has `ApiStatus` and the account and tree list screens; later tasks add the tree and graph views.
- Kind: UI components
- Used by: web (`apps/web`), app (`apps/app`, its Vue front end)
- Stack: Vue 3 with `<script setup lang="ts">`, TypeScript 6.0 (typescript-eslint supports only versions below 6.1), Vite in library mode, Vitest with Vue Test Utils and jsdom, ESLint (flat config with eslint-plugin-vue and typescript-eslint) and Prettier.

## Commands
`just ui test|lint|typecheck|build|format` from the repo root (recipes in `packages/ui/justfile`). The README [Commands](../../README.md#commands) section lists them.

## Rules for this package
- Packages are not deployed or versioned on their own; they ship inside the apps that use them.
- A change here affects every consumer. Run the checks of every app listed under "Used by" (README [Commands](../../README.md#commands) section), not just this package's.
- Breaking changes (renamed or removed exports, changed props or events) must update every consumer in the same PR, or be made additive first.
- Never import from an app. Never put secrets or environment-specific values here.
- Screens call the api only through the client from `useApi()`, which each app sets with `provideApi(app, client)`; other components get data through props. Components emit events for navigation and never import a router (M1 wave contract, plan #60).
- Public API: export everything consumers use from `src/index.ts`, and nothing else. Consumers import the source (package.json `exports`) and compile it in their own Vite build; `just ui build` checks that the package also builds on its own.
- Accessibility: state is always written out in text, never shown by color alone. Prefer semantic elements and ARIA roles.
- Styles are scoped to each component, with class names prefixed `fs-`.
- Every component has tests next to it (`*.test.ts`), covering each state it can show. `src/testing/mock-api.ts` answers the api client's requests in tests; it is not exported.
- Generated files: none (`dist/` is build output and gitignored).
