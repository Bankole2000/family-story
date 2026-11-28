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

# Regenerate the api's OpenAPI spec, then the TypeScript client (TASK-002, TASK-004).
contracts:
    #!/usr/bin/env bash
    set -euo pipefail
    s=" $(just --summary) "
    if [[ "$s" == *" api::openapi "* ]]; then just api openapi; else echo "api not created yet: no spec to generate"; fi
    if [[ "$s" == *" api-contract::generate "* ]]; then just api-contract generate; else echo "api-contract not created yet: no client to generate"; fi

# Fail when the committed spec or client differs from what the generators produce.
contracts-check:
    #!/usr/bin/env bash
    set -euo pipefail
    just contracts
    if [[ -n "$(git status --porcelain -- packages/api-contract)" ]]; then
      git status --short -- packages/api-contract
      echo "Contracts are out of date: run 'just contracts' and commit the result." >&2
      exit 1
    fi
    echo "Contracts are up to date."

# Start PostgreSQL and Neo4j and wait until both are healthy.
db-up:
    docker compose up -d --wait postgres neo4j

# Stop the local databases, keeping their data.
db-down:
    docker compose down

# Delete the local databases' data and start them clean.
db-reset:
    docker compose down --volumes
    docker compose up -d --wait postgres neo4j
