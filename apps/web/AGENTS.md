# AGENTS.md — web

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: the Family Story web client.
- Kind: web client
- Stack: Vue 3, TypeScript, Vite and Vue Router (ADR-005); Vitest for unit and component tests, Playwright for E2E. Details in docs/TECHNICAL.md, Components.
- Depends on: api (over HTTP), `packages/api-contract` (the typed client) and `packages/ui` (shared components).

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section. Run them from the repo root as `just web <recipe>` (recipes in `apps/web/justfile`, run in this folder).

## Layout
- `src/pages/`: one component per route, registered in `src/router.ts`.
- `src/config.ts`: public configuration from `import.meta.env` (`VITE_*` only), with local defaults.
- `src/api-status.ts`: the `/health` call behind the start page.
- `e2e/`: Playwright tests of the built site. They mock the api with `page.route`, so they need no api or database.

## Rules for this app
- Configuration: every variable in `.env.example` ships to users and is public; never put secrets here.
- Call the api only through `createApiClient` from `@family-story/api-contract`; never hand-write api types.
- Build screens from `@family-story/ui` components so the app (Tauri) can share them; move a component to `packages/ui` when both clients need it.
- Show failed api calls to the user as a state (e.g. `unreachable`); never leave them as unhandled errors.
- Directories not to edit by hand: none; `dist/`, `playwright-report/` and `test-results/` are build output.
- E2E tests run headless in CI. Agents don't use browsers for visual checks (root AGENTS.md, Working with the owner).

## Release
Versioned separately; tags are `web-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md, never on a developer machine or in an agent session.
