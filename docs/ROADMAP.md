# Development Roadmap

Status: Approved | Owner: @bankole2000 | Version: 0.6 | Last updated: 2026-12-11
References: FEATURES.md, PRD.md, DESIGN.md, TECHNICAL.md, TESTING.md

## Milestones
This table is the source of truth for milestone names; GitHub milestones must match exactly. `scripts/setup-github.sh` reads them from here.

M0 (foundation) comes first and the launch milestone last. The milestones in between are slices of the journeys in FEATURES.md: each one delivers whole journeys end to end, so it ends with something a user can try. Cut them from the approved features by priority (Must first) and by "Depends on", then name each one for what a user can do when it is done.

Managing milestones: a milestone is the set of journeys in its Journeys column. To add, split or move one, edit this table (a journey belongs to at most one milestone), then run `node scripts/check-features.mjs --write`. It updates the journeys' Milestone column in FEATURES.md, fails if a feature depends on one in a later milestone, and prints what each milestone delivers. Then `bash scripts/setup-github.sh --milestones` creates new milestones on GitHub and keeps their descriptions (outcome and journeys) in step. A journey too large for one milestone is split into two journeys in FEATURES.md first.

| Milestone | Outcome | Journeys | Exit criteria |
|---|---|---|---|
| M0 - Foundation | Runnable skeleton of every app | — | The M0 checklist below is done; TC-000 passes on a fresh clone |
| M1 - Families can build their tree | A member can build a tree of family, friends and pets, and record life events at places as life stories | J-01, J-02 | Features of these journeys pass their acceptance tests (TC-001 to TC-003, TC-013, TC-022) on web and app |
| M2 - Families can build trees together | Members join and contribute to trees, owners control access and approvals, and visitors explore public trees | J-03, J-04, J-07 | Features of these journeys pass their acceptance tests (TC-004 to TC-008, TC-014, TC-021, TC-023) on web and app |
| M3 - Families can share their story | Members post life updates and keep tagged photos and videos | J-06, J-09 | Features of these journeys pass their acceptance tests (TC-009, TC-010, TC-017, TC-019) on web and app |
| M4 - Families can discover connections | Members find how relatives are connected and control their own data; admins moderate public content and the type catalogue | J-05, J-08, J-11, J-12 | Features of these journeys pass their acceptance tests (TC-011, TC-012, TC-015, TC-016, TC-018) on web and app |
| M5 - Hardening and launch | Reliable, deployed product | — | Acceptance and security checks pass; release checklist approved |
| M6 - Post-launch (stretch) | Families can link their trees, and other improvements | J-10 | TC-020 passes on web and app; the rest defined per release |

### M0 checklist
Every project with a client and a server needs these in M0; drop the ones that don't apply.
- [x] Workspaces and toolchain versions pinned (ADR-001); apps and packages created from `templates/`.
- [x] Each server answers a health check that includes its database, with request IDs and the standard error body.
- [x] Local defaults (TECHNICAL.md, Local development): uncommon ports, `127.0.0.1`, trust-auth database in `docker-compose.yml`, a gitignored `docker-compose.override.yml` for personal services.
- [x] Each app's `.env.example` documents every variable; clients get the server URL from public configuration.
- [x] CORS on each server for every client origin (browser, desktop and mobile shells), from configuration.
- [x] Generated contracts (API spec, typed clients) are committed, with checks that fail when they are out of date. Generators write their own output files.
- [x] An api client collection (e.g. Bruno) for manual testing, with a check that it matches the spec.
- [x] CI runs per app with path filters and one required `ci-ok` check; Dependabot configured.
- [x] TC-000: on a fresh clone, every README step and command works, and each client shows live data from the server. A human checks each client in a browser or the app, including the browser console. Passed on 2026-12-11, checked by the owner.

## Work breakdown
| Task key | Outcome | App | Features | Requirement IDs | Tests | Milestone | Depends on | Priority | Issue |
|---|---|---|---|---|---|---|---|---|---|
| TASK-001 | {{Small testable outcome}} | {{app}} | FT-001 | FR-001 | TC-001 | M1 | {{None or task keys}} | High | TBD |

## Planning rules
- Plan only the next useful milestone in detail; split large tasks. FEATURES.md is the whole map; tasks are created only for the next slice.
- Plan from approved features (FEATURES.md, status `approved`) and their requirements, never from features that are only proposed.
- Each task belongs to one app (or `packages`/`infra`/`repo`). A feature spanning apps becomes one task per app, ordered infrastructure → contract → servers → clients (see GITHUB.md, Multi-app work).
- Tasks that build on a shared interface several tasks use (an api contract, a shared UI component): write the interface down in the milestone's parent issue first ("wave contract"), so the tasks can run in parallel.
- Mobile releases include store review time, and desktop releases need signing certificates and store accounts that can take days to weeks to obtain (see DEPLOYMENT.md). Start those early enough for the launch milestone.
- Set up the release workflow and each app's release environment before its first release, not during it.
- Map every implementation issue to feature IDs, requirement IDs and acceptance tests (TC IDs).
- Record dependencies and issue URLs; GitHub is the source of truth for task status.
- Reconcile scope changes with FEATURES.md and the approved PRD before generating new tasks.

## Approval
Revision 0.6 approved as drafted by Bankole on 2026-11-28 (docs/reviews/2026-11-28-ROADMAP-2.md).
