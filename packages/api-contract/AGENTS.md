# AGENTS.md — packages/api-contract

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this package is
- Purpose: the contract between the api and its clients: the OpenAPI spec the api generates (`openapi.json`), the TypeScript types generated from it, and `createApiClient(baseUrl, { auth })`, a typed client built on openapi-fetch that sends the session cookie or a bearer token (docs/TECHNICAL.md, API contracts; wave contracts, plans #13 and #60).
- Kind: API contract
- Produced by: api (`apps/api`), which writes `openapi.json` from its code (utoipa).
- Used by: web (`apps/web`), app (`apps/app`, its Vue front end), ui (`packages/ui`)
- Stack: TypeScript 6.0 (typescript-eslint supports only versions below 6.1), openapi-typescript (generator), openapi-fetch (runtime client), Vitest with type-level tests, ESLint and Prettier.

## Commands
`just api-contract test|lint|typecheck|build|generate|format` from the repo root (recipes in `packages/api-contract/justfile`); `just contracts` regenerates the spec and the types, and `just contracts-check` fails when either is out of date. The README [Commands](../../README.md#commands) section lists them.

## Rules for this package
- Packages are not deployed or versioned on their own; they ship inside the apps that use them.
- A change here affects every consumer. Run the checks of every app listed under "Used by" (README [Commands](../../README.md#commands) section), not just this package's.
- No hand-written endpoints or types: every path and schema comes from `openapi.json`. To change the contract, change the api, run `just contracts`, and commit the api change, `openapi.json` and `src/generated/` together.
- Compatibility: released mobile and desktop apps keep calling old api versions, so contract changes follow docs/TECHNICAL.md, API compatibility (additive changes; removals only after the deprecation window).
- Never import from an app. Never put secrets or environment-specific values here; clients pass the base URL in (from `VITE_API_URL`).
- Generated files: `openapi.json` (from the api: `just api openapi`) and `src/generated/schema.d.ts` (from `openapi.json`: `just api-contract generate`). Never edit them by hand; `just contracts` regenerates both. Generators write their own output files, never through shell redirection.
- Public API: export everything consumers use from `src/index.ts`. Consumers import the source (package.json `exports`); `just api-contract build` checks it also compiles on its own.
