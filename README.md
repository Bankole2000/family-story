# Family Story

A public genealogy platform for graph modeling human relationships and querying data driven life-stories and insights.

## Using this template (delete this section after setup)
This repository was created from an idea-to-MVP starter kit for solo developers and teams of 2–5. It assumes a monorepo with one or more apps (e.g. web, API, mobile); a single-app project simply has one app. The kit does not provision GitHub configuration or deployment; the CI and Dependabot files are intentionally disabled (`.example`) until real commands are configured.

1. Fill in **Project setup** in the doc reviewer (see [Reviewing documents](#reviewing-documents)): name, repository, owners and apps.
2. Draft `docs/FEATURES.md` first: the users, actions, resources and surfaces, then the features built from them, grouped into journeys. An agent can draft it from a short description of the idea; a human reviews it, adding features with the reviewer's "+ Add". The approved features feed every other document.
3. Draft the rest only as deep as the first milestone needs: the PRD's vision, scope, requirements (each listing its features) and open decisions; TECHNICAL's stack and the decisions it forces (which apps exist, ADR-001 monorepo tooling); the M0 and first slice of `docs/ROADMAP.md`. Everything else stays a short stub that is filled in when its milestone is planned. Customize `AGENTS.md`, `docs/GITHUB.md` and `.github/CODEOWNERS`.
4. Review decisions, not prose: the reviewer shows the items that need a decision first (placeholders, TBDs, open decisions, proposed ADRs), and "Approve as drafted" accepts the rest of a document in one step. Each later milestone's planning reviews the document sections it needs.
5. Create the repository. For the GitHub Project, pass `--project-from <number of your template Project>` below to copy it (fields, Status options and views included), `--project <number>` to use one you made, or neither for the label fallback in `docs/GITHUB.md`. Run `bash scripts/setup-github.sh --all --apps <app1,app2,…> --approvals <0 solo, 1 team> [--project <number>] --dry-run` to see what it will do, then again without `--dry-run`. It checks your `gh` login first, then creates labels, the milestones from ROADMAP.md, the branch ruleset and the Project fields (or labels in their place), removes GitHub's unused default labels, and ends with a summary of anything left for you. The project setup review prints the exact command. Write the Project in `docs/GITHUB.md` as `- Project: <owner> #<number>` (or `none` for the label fallback): `scripts/agent` reads it there. Once CI and the risk gate have each run on a pull request, re-run it with `--required-check ci-ok,risk-gate`; from then on, PRs merge by themselves once their checks and agent review pass, except high-risk ones (docs/GITHUB.md, Merging and the risk gate).
6. In milestone M0, work through the M0 checklist in `docs/ROADMAP.md`: create each app from `templates/app/` and each shared package from `templates/package/` (see [Repository layout](#repository-layout)), set up `infra/` if the project uses infrastructure-as-code, and fill in the [Commands](#commands). Then rename `.github/workflows/ci.yml.example` to `ci.yml`, `.github/workflows/release.yml.example` to `release.yml` and `.github/dependabot.yml.example` to `dependabot.yml`, adjusting each to your apps.
7. Approve `docs/FEATURES.md` and `docs/ROADMAP.md` in the doc reviewer: approved documents approve the tasks they cover, so most journeys need no further approval from you. Then ask a planning agent to plan the next milestone with `scripts/agent plan --file <plan.json> --dry-run` and then without `--dry-run` (docs/GITHUB.md, Milestone plans). It checks every approved feature has a task, orders the tasks into waves that run in parallel, writes one plan issue per journey with its wave contract, and says what waits for you (Platform work, open questions: `scripts/agent approve-journey`, run in your own terminal).
8. Start the agents: `scripts/agent swarm --workers 2 --reviewers 1 --wait 120`. Workers claim tasks into their own worktrees and open PRs; reviewers review PRs they didn't write. `scripts/agent digest` (or the "Needs me" Project view) lists what needs you: high-risk merges, questions and approvals.

Tip: keep a pristine copy of the kit as a GitHub template repository (Settings → Template repository) so new projects start from "Use this template".

## Repository layout
```
apps/<app>/          Deployable apps, e.g. apps/web, apps/api, apps/android, apps/desktop
  AGENTS.md          App-specific agent instructions (stack, commands, boundaries)
  CLAUDE.md          Imports AGENTS.md for Claude Code
  CHANGELOG.md       The app's release history; each app is versioned separately
  .env.example       The app's configuration variables
packages/<name>/     Shared code, e.g. packages/api-contract, packages/design-tokens
  AGENTS.md          Purpose, consumers and change rules
  CLAUDE.md          Imports AGENTS.md for Claude Code
infra/               Infrastructure-as-code for all environments (optional)
  AGENTS.md          Infrastructure rules: plan, never apply without approval
docs/                Project-wide documents; one set for all apps
templates/app/       Starting files for a new app; copy to apps/<app>/
templates/package/   Starting files for a new package; copy to packages/<name>/
templates/infra/     Starting files for infra/
.github/workflows/   ci.yml (every PR) and release.yml (tagged releases, signed native builds)
tools/, scripts/     Repository tooling
```

App, package and infra folders are created by M0 tasks, not shipped empty. The workspace tool (pnpm/npm workspaces, Turborepo, Nx, uv, Gradle, …) is chosen in `docs/TECHNICAL.md` (ADR-001), and the infrastructure tool in ADR-002.

## Conventions
- **Placeholders:** text wrapped in double curly braces marks something to fill in. Run `bash scripts/check-placeholders.sh` to list any that remain (`templates/` and `docs/reviews/` are skipped). Write `TBD` for genuine unknowns; TBD is never an approved decision. A value that could be a setting (a threshold, interval, limit or period) isn't a TBD: write it as a configurable setting with a default (AGENTS.md).
- **Document status:** every document in `docs/` has a header with Status, Owner, Version and Last updated. Status moves Draft → In review → Approved → Superseded. Material changes to an Approved document return it to In review and bump the version.
- **IDs:** feature IDs (`U-` users, `A-` actions, `R-` resources, `S-` surfaces, `J-` journeys, `FT-` features) and requirement and artifact IDs (`OBJ-`, `FR-`, `NFR-`, `BR-`, `FLOW-`, `UI-`, `API-`, `ADR-`, `TC-`, `TASK-`) are stable. Never renumber or reuse an ID; mark removed items as deprecated instead.
- **Apps:** app names (`web`, `api`, `android`, `desktop`, …) are used consistently in folder names, `app:` labels, commit scopes (`feat(web): …`), CI job names and release tags (`web-v1.2.0`). Packages and `infra` use the same names as commit scopes.
- **Configuration:** anything in a web, mobile or desktop app's configuration ships to users and is public. Only server-side apps may hold secrets.
- **Scripts:** run scripts as `bash scripts/<name>.sh`. This works on Windows (Git Bash), macOS and Linux without needing the executable bit, which Git on Windows does not set.
- **Single sources of truth:** what the product does lives in `docs/FEATURES.md`; commands in [Commands](#commands) below; milestones in `docs/ROADMAP.md`; task status in the GitHub Project (or its labels).
- **Checks:** `bash scripts/check-placeholders.sh --warn-dir docs` and `node scripts/check-features.mjs` (FEATURES.md references, PRD links and its generated parts; `--write` regenerates them) run in CI. Placeholders in `docs/` are filled milestone by milestone, so CI lists them as warnings; anywhere else they fail.

## Reviewing documents
Documents drafted or changed by an agent are reviewed by a human with `tools/doc-reviewer.html`:

1. Open `tools/doc-reviewer.html` in a browser (Chrome or Edge can save files directly; other browsers download them), choose **Open project folder** and select the repository root.
2. Fill in **Project setup** first: project name, repository, owners, apps and conventions. These facts are used across many files, including CODEOWNERS, CI and the GitHub setup script; the repository and default branch are detected from `.git` where possible.
3. Go through each document. Only what changed is shown: items you accepted in an earlier review and that are unchanged since are carried forward (the review files in `docs/reviews/` record them), and boilerplate (the document header, introduction, "How this file works", "Approval") is approved with the document. **Review everything again** on a document's card shows every item. Items that need a decision, and items the agent asks you to look at, come first ("Decisions first"; switch to "Document order" in the review header). Flag or modify what needs to change, fill in short placeholders (commands, names, URLs), add missing items, and give the document a verdict. You don't have to open every item: **✓ Accept rest** (or **✓ All** next to a section heading, or **✓ Accept all** on a document's card) accepts everything you haven't decided on, and the review file notes how many items were accepted that way. **Approve as drafted** on a document's card accepts everything undecided and sets the verdict to Approved in one step; the agent then records that approval in the document. In `FEATURES.md`, **+ Add** builds a feature from the lists with dropdowns ("+ New" adds a user, action, resource, surface or journey) or takes one described in words. Open placeholders are highlighted red; those answered by setup or filled in turn green. Progress is saved in the browser, so you can stop and come back.
4. Choose **Export reviews**. The setup and each reviewed document get one file in `docs/reviews/` (e.g. `2026-11-25-project-setup.md`, `2026-11-25-PRD.md`); a document whose review hasn't changed since its last file is not saved again. Commit them.
5. Ask the agent to apply open reviews. It edits the documents and records a resolution for each entry (see AGENTS.md, "Applying doc reviews").
6. Repeat until the verdict is Approved. A verdict of Approved with changes counts as approval once the agent has applied every requested change as written; the agent then sets Status to Approved.

## Local development
- Prerequisites:
  - Node.js 26 (`.node-version`) and pnpm 12, through Corepack (`corepack enable`) or a standalone install; the version is pinned in `package.json` (`packageManager`).
  - Rust 1.100 with rustfmt and clippy; `rust-toolchain.toml` pins it, so rustup installs it on first use.
  - [just](https://just.systems), the task runner (e.g. `winget install Casey.Just`, `brew install just` or `cargo install just`).
  - Docker with Compose v2, for PostgreSQL and Neo4j.
  - Bash: Git Bash on Windows. `just` recipes and the scripts run in it.
  - For the app (from TASK-007): [Tauri's prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS, plus Android Studio for Android (set `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME` to a JDK 17 or later, e.g. Android Studio's `jbr`, and run `rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`), and Xcode (macOS only) for iOS.
- Set up, from a fresh clone (this is TC-000 in docs/TESTING.md):
  1. `just install` installs the TypeScript workspace's dependencies (`pnpm install`).
  2. `just db-up` starts PostgreSQL (`127.0.0.1:15436`, database `family_story`, user `postgres`, no password) and Neo4j (Bolt `127.0.0.1:17691`, browser http://127.0.0.1:17478, no authentication), and waits until both are healthy. `just db-down` stops them; `just db-reset` deletes their data and starts them clean.
  3. `just api migrate` applies the database migrations.
  4. `just check` runs every app's tests, lint, typecheck and build. The first run compiles the Rust workspace and takes several minutes.
  5. Start the api with `just api dev` (http://127.0.0.1:18084/health answers with `"status":"ok"`), and leave it running.
  6. In a second terminal, `just web dev` and open http://127.0.0.1:15177: it shows "API status: Working" with `neo4j: ok` and `postgres: ok`.
  7. In a third terminal, `just app dev` opens the desktop app, which shows the same status. Stop the api and reload either client: it shows "Unreachable".
  8. Run `just` to list every recipe.
- Configure: every app runs locally with no configuration; each `apps/<app>/.env.example` lists its settings and their local defaults. To change one, copy that file to `apps/<app>/.env` and edit it. The root `.env.example` covers repository-wide tooling only.
- Local services: `docker-compose.yml` holds the databases. Put your own extra services in `docker-compose.override.yml` (gitignored; Compose loads it automatically), starting from `docker-compose.override.example.yml`. Defaults for ports, hosts and CORS are in `docs/TECHNICAL.md`, Local development.

## Commands
This section is the single source of truth for project commands. Other documents and agents refer here. Use "All apps" to check everything before a PR; use an app's block when working inside that app. There is one block per app, package with its own checks, and `infra`; add or delete blocks to match. Write N/A where a command doesn't apply. Keep the blocks separate (blank lines between them), so changes to different apps don't conflict.

### Repository scripts
- Agent workflow: `scripts/agent <command>` (or `node scripts/agent.mjs`); `scripts/agent help` lists the commands (docs/GITHUB.md, Agent workflow)
- Run agents: `scripts/agent swarm --workers 2 --reviewers 1 --wait 120`, or one loop: `scripts/agent loop --role work --name worker-1` (docs/GITHUB.md, Running agents)
- What needs you: `scripts/agent digest`
- Test the scripts: `node --test scripts/test/`
- Features check: `node scripts/check-features.mjs`
- GitHub setup: `bash scripts/setup-github.sh --all --repo Bankole2000/family-story --apps web,app,api --approvals 0 --project 9 --dry-run` (without `--dry-run` it changes GitHub: owner only)

### All apps (repo root)
- Install: `just install`
- Test, lint, typecheck and build: `just check` runs `test`, `lint`, `typecheck` and `build` for every app and package that exists (api, api-contract, ui, web, app), then the features check. The api's integration tests need `just db-up`
- E2E: `just web e2e` (the app has none; see its block)
- Contracts: `just contracts-check` (the api's spec and the TypeScript client are up to date) and `just api collection-check` (the Bruno collection covers the spec)
- CI: `.github/workflows/ci.yml` runs the same recipes per app on every PR and reports one required check, `ci-ok`

### web
- Run locally: `just web dev` (http://127.0.0.1:15177; start the api with `just api dev` for live data)
- Test: `just web test`
- E2E: `just web e2e` (headless, against a mocked api; run `just web e2e-install` once per machine to download the browser)
- Lint: `just web lint` (ESLint and Prettier; `just web format` fixes formatting)
- Typecheck: `just web typecheck`
- Build: `just web build` (into `apps/web/dist/`)

### ui (packages/ui)
- Test: `just ui test`
- Lint: `just ui lint` (ESLint and Prettier; `just ui format` fixes formatting)
- Typecheck: `just ui typecheck`
- Build: `just ui build` (library build into `dist/`; web and app compile the source themselves)
- Consumers: after a change, also run the web and app checks

### api-contract (packages/api-contract)
- Generate: `just contracts` (the api's spec, then the TypeScript types); `just contracts-check` fails when either is out of date
- Test: `just api-contract test` (includes type-level tests)
- Lint: `just api-contract lint`
- Typecheck: `just api-contract typecheck`
- Build: `just api-contract build`
- Consumers: after a change, also run the web and app checks

### app
- Run locally: `just app dev` (desktop window; front end on http://127.0.0.1:11424; start the api with `just api dev` for live data). Mobile: `just app dev-android` (device or emulator) and `just app dev-ios` (macOS only)
- Test: `just app test` (front end with Vitest, then `cargo test` for `src-tauri`)
- E2E: N/A (the owner checks the running app; web covers the shared start page with Playwright)
- Lint: `just app lint` (ESLint, Prettier, rustfmt and clippy; `just app format` fixes formatting)
- Typecheck: `just app typecheck` (vue-tsc and `cargo check`)
- Build (mobile): `just app build-android` (debug APK on Windows, macOS or Linux; `just app build-android x86_64` builds the emulator ABI only) · `just app build-ios` (simulator build; macOS with Xcode only)
- Build (desktop): `just app build-desktop` (unsigned installers for the OS you run it on, in `target/release/bundle/`); `just app build` builds only the front end

### api
- Run locally: `just api dev` (http://127.0.0.1:18084; needs `just db-up`)
- Test: `just api test` (the integration tests need `just db-up`)
- Lint: `just api lint`
- Typecheck: `just api typecheck`
- Build: `just api build`
- Migrations: `just api migrate`
- Bruno collection (`apps/api/bruno`): open the folder in Bruno with the `local` environment, or run it with `just api collection-run` while `just api dev` is running; `just api collection-check` fails when an operation in the spec has no request
- OpenAPI spec: `just api openapi` writes `packages/api-contract/openapi.json`; `just contracts` regenerates every contract, and `just contracts-check` fails when one is out of date

Infrastructure: N/A until `infra/` exists (ADR-002 is still Proposed). Applying infrastructure is a release step; see `docs/DEPLOYMENT.md`.

## Documentation
- [Features](docs/FEATURES.md)
- [Product requirements](docs/PRD.md)
- [Design](docs/DESIGN.md)
- [Technical specification](docs/TECHNICAL.md)
- [Roadmap](docs/ROADMAP.md)
- [Testing](docs/TESTING.md)
- [Deployment and operations](docs/DEPLOYMENT.md)
- [GitHub protocol](docs/GITHUB.md)
- [Agent instructions](AGENTS.md) (each app, package and `infra/` also has its own AGENTS.md)
- Changelogs: `apps/<app>/CHANGELOG.md`
- [Document reviews](docs/reviews/)

## License
MIT. See [LICENSE](LICENSE).
