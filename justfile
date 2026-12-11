# Task runner (ADR-001). Commands are documented in README.md, Commands.
# Usage: just <app> <task>, where <app> is api, web, app, ui or api-contract and <task> is
# install, dev, test, lint, typecheck or build (the app also has build-desktop,
# build-android and build-ios). Each app's recipes live in its own justfile, added by
# the task that creates the app; until then its module is simply absent.
# Recipes use bash (Git Bash on Windows), like the repository scripts.

set shell := ["bash", "-euo", "pipefail", "-c"]
set windows-shell := ["bash", "-euo", "pipefail", "-c"]

mod? api "apps/api/justfile"
mod? web "apps/web/justfile"
mod? app "apps/app/justfile"
mod? ui "packages/ui/justfile"
mod? api-contract "packages/api-contract/justfile"

# Modules in the order `check` runs them: contract producers before consumers.
modules := "api api-contract ui web app"

# List the recipes.
default:
    @just --list --list-submodules

# Install every workspace's dependencies.
install:
    pnpm install

# Run test, lint, typecheck and build for every app and package that exists, then the repo checks.
check:
    #!/usr/bin/env bash
    set -euo pipefail
    s=" $(just --summary) "
    for m in {{modules}}; do
      for t in test lint typecheck build; do
        if [[ "$s" == *" $m::$t "* ]]; then echo "==> just $m $t"; just "$m" "$t"; fi
      done
    done
    node scripts/check-features.mjs

# Regenerate the api's OpenAPI spec, then the TypeScript client from it (TASK-002, TASK-004).
contracts:
    just api openapi
    just api-contract generate

# Fail when the committed spec or client differs from what the generators produce. Both are
# generated into target/contracts-check/ (gitignored) and compared; nothing committed changes.
contracts-check:
    #!/usr/bin/env bash
    set -euo pipefail
    tmp="{{justfile_directory()}}/target/contracts-check"
    rm -rf "$tmp" && mkdir -p "$tmp"
    just api openapi "$tmp/openapi.json" >/dev/null
    just api-contract generate "$tmp/openapi.json" "$tmp/schema.d.ts" >/dev/null 2>&1
    stale=0
    for pair in "openapi.json:packages/api-contract/openapi.json" "schema.d.ts:packages/api-contract/src/generated/schema.d.ts"; do
      fresh="$tmp/${pair%%:*}" committed="${pair#*:}"
      if ! diff -q "$fresh" "$committed" >/dev/null 2>&1; then
        echo "Out of date: $committed" >&2
        diff -u "$committed" "$fresh" | head -40 >&2 || true
        stale=1
      fi
    done
    if [[ $stale == 1 ]]; then
      echo "Contracts are out of date: run 'just contracts' and commit the result." >&2
      exit 1
    fi
    echo "Contracts are up to date."

# Start PostgreSQL, Neo4j and MinIO, wait until all are healthy, then create MinIO's
# private `family-story` bucket if it doesn't exist yet.
db-up:
    docker compose up -d --wait postgres neo4j minio
    docker compose exec -T minio sh -c 'mc alias set fs http://127.0.0.1:9000 minioadmin minioadmin >/dev/null && mc mb --ignore-existing fs/family-story && mc anonymous set none fs/family-story'

# Stop the local databases and MinIO, keeping their data.
db-down:
    docker compose down

# Delete the local databases' and MinIO's data and start them clean (an empty bucket).
db-reset:
    docker compose down --volumes
    just db-up
