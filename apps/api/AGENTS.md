# AGENTS.md — api

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: the server every client (web, app) talks to. It holds relationship data in Neo4j and accounts, roles, audit and other records in PostgreSQL.
- Kind: server/API
- Stack: Rust (edition 2024, toolchain pinned in `rust-toolchain.toml`), axum and tokio (ADR-006), sqlx for PostgreSQL (ADR-007), neo4rs over Bolt for Neo4j (ADR-004), utoipa for the OpenAPI spec. Details in docs/TECHNICAL.md, Components.
- Depends on: PostgreSQL and Neo4j (`docker-compose.yml` locally). Produces `packages/api-contract/openapi.json`, which web and app consume through `packages/api-contract`.

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section. Run them from the repo root as `just api <recipe>` (recipes in `apps/api/justfile`, run in this folder). The integration tests need the local databases: `just db-up` first.

## Layout
- `src/lib.rs`: the router (`routes()`), the middleware stack (`app_with()`) and the OpenAPI description (`ApiDoc`). Register every new handler in both `routes()` and `ApiDoc`.
- `src/config.rs`: environment variables and their defaults; every one is documented in `.env.example`.
- `src/error.rs`: `ApiError` and the standard error body. Handlers return `ApiError` for failures; never return ad hoc error JSON.
- `src/request_id.rs`: `X-Request-Id` and the per-request log span.
- `src/state.rs`: the PostgreSQL pool and the Neo4j connection, both lazy, so the api serves while a database is down.
- `src/bin/openapi.rs` and `src/bin/migrate.rs`: the spec generator and the migration runner.
- `tests/`: integration tests through the full router (`tower::ServiceExt::oneshot`), no server needed.
- `bruno/`: the Bruno collection for manual testing, one request per operation in the spec (environment `local`). `scripts/collection-check.mjs` fails when an operation has no request, so add a `.bru` request with tests for every new endpoint.

## Rules for this app
- Configuration: secrets come from the secret store named in docs/DEPLOYMENT.md and are never logged. Every variable has a safe local default and is documented in `.env.example`.
- Contract: after any change to routes or response types, run `just contracts` and commit `packages/api-contract/openapi.json` with the change; `just contracts-check` fails otherwise. Follow docs/TECHNICAL.md, API compatibility: released app versions keep calling the old api.
- Every permission check runs in PostgreSQL before a graph query, and graph queries take the allowed tree IDs as parameters (docs/TECHNICAL.md, Graph model). Never build Cypher or SQL by string concatenation with user input.
- Migrations: add a new file in `migrations/`; never edit one that has merged.
- Directories not to edit by hand: none in this app; `packages/api-contract/openapi.json` is generated from it.
- Errors shown to users never contain internal details (panic messages, SQL, stack traces); log them instead, with the request id.

## Release
Versioned separately; tags are `api-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md, never on a developer machine or in an agent session.
