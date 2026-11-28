# Review: project setup

- Reviewer: Bankole
- Date: 2026-11-28
- Completeness: 9 of 9 required facts
- Review status: Applied

> For agents: apply these facts to every file under "Where to apply", replacing the matching placeholders. Expand per-app tables, columns, jobs and lines to exactly the apps listed (remove the template's example apps that are not listed). Replace each "Resolution: pending" with what you changed. Set "Review status" to Applied when all entries are resolved, or Partially applied otherwise. Follow AGENTS.md "Applying doc reviews". Facts marked _Not set_ stay as placeholders.

## Facts

| Fact | Value |
|---|---|
| Project name | Family Story |
| License | MIT |
| One-line description | A public genealogy platform for graph modeling human relationships and querying data driven life-stories and insights |
| Repository | Bankole2000/family-story |
| Default branch | main |
| GitHub Project number | _Not set_ |
| Document owner | @bankole2000 |
| Release owner | @bankole2000 |
| Default code owner | @bankole2000 |
| Branch naming | 123-short-title |
| Commit convention | Conventional Commits, scoped by app |

## Apps (3)

| App | Path | Kind | Code owner |
|---|---|---|---|
| web | apps/web | Web client | @bankole2000 |
| app | apps/app | Mobile client, Desktop client | @bankole2000 |
| api | apps/api | Server/API | @bankole2000 |

## Shared packages (0)

None listed yet.

## Where to apply (13)

### README.md

Title (project name), one-line description and License. Commands: one block per app (plus blocks for packages with their own checks), named after the app; delete the unused example blocks.

Resolution: Applied 2026-11-28: title "Family Story", one-line description, License set to MIT (added a matching LICENSE file). Commands now has one block each for web, app (with separate mobile and desktop builds) and api; the example blocks are gone. The command values stay placeholders until M0 chooses the stacks.

### AGENTS.md

Project name in Purpose; branch naming and commit convention under "Branches and pull requests".

Resolution: Applied 2026-11-28: project name in Purpose; commit convention set to Conventional Commits. Branch naming `<issue number>-<short-title>` was already the documented convention (no change).

### Document headers in docs/*.md

Set Owner to the document owner and Last updated to the date you apply this review.

Resolution: Applied 2026-11-28: Owner @bankole2000 and Last updated 2026-11-28 in the headers of all 8 docs/*.md files. Status and Version are unchanged.

### docs/GITHUB.md

Repository, Project and Default branch under Configuration; the App labels list (one `app:<name>` per app, plus `app:packages` and `app:repo`).

Resolution: Applied 2026-11-28: Repository Bankole2000/family-story, Default branch main, ruleset with 0 approvals (solo owner). App labels are now `app:web`, `app:app`, `app:api`, `app:packages` and `app:repo`; `app:infra` was removed because infra/ is not used. Project stays a placeholder because the review leaves it _Not set_.

### docs/FEATURES.md

Surfaces table: one row per app (S-01, S-02 …: `apps/web`, `apps/app`, `apps/api`): name, `apps/<app>` path, a short description and priority Must; add SDKs or other packages people use directly as further surfaces. Leave the users, actions, resources, journeys and features for the feature review.

Resolution: Applied 2026-11-28: Surfaces S-01 Web app (apps/web), S-02 Mobile and desktop app (apps/app) and S-03 API (apps/api), each with a short description and priority Must. Users, actions, resources, journeys and features are left for the feature review.

### docs/TECHNICAL.md

Components table: one row per app and package (and infra if used) with name, path, kind and owner. API contracts table: one row per server app and its consumers. Leave stack and hosting placeholders for the team to decide.

Resolution: Applied 2026-11-28: Components rows for web, app (Mobile client, Desktop client) and api, owner @bankole2000; the example package and infra rows were removed. API contracts has one row: api → web, app, compatibility rule "Installed-client window". The contract package name, auth and stacks stay placeholders for the team to decide.

### docs/DEPLOYMENT.md

"Where each app runs": one row per app. Approval: release owner.

Resolution: Applied 2026-11-28: "Where each app runs" has one row each for web, app (mobile and desktop channels) and api. Approval names release owner @bankole2000 for every app.

### docs/TESTING.md

Strategy table: one row per app (and infra if used).

Resolution: Applied 2026-11-28: the Strategy table has rows for web, app (mobile devices/simulators and desktop operating systems) and api; the mobile, desktop and infra example rows were removed.

### .github/CODEOWNERS

Default owner on the `*` line; one line per app and package with its code owner; owners for /infra/, docs/, AGENTS.md and .github/ (default code owner unless told otherwise); the release owner on .github/workflows/release.yml.

Resolution: Applied 2026-11-28: every owner line set to @bankole2000: the `*` default, one line each for /apps/web/, /apps/app/ and /apps/api/, /packages/, /infra/, /docs/, /AGENTS.md, /.github/, the agent guard-rail paths, and the release owner on release.yml.

### .github/workflows/ci.yml.example

One path filter and one job per app, named after the app; remove example jobs for apps not listed (keep the infra job only if infra/ is used); add every job to `ci-ok` needs; set the push branch to the default branch.

Resolution: Applied 2026-11-28: path filters and jobs for web, app and api; the mobile and infra jobs and filters were removed (infra/ is not used). `ci-ok` needs [changes, repo, web, app, api]. The push branch stays main.

### .github/workflows/release.yml.example

One release job per app (one per platform for mobile, one per operating system for desktop), named after the app, each with environment `release-<app>`; remove example jobs for apps not listed. Creating the environments, their secrets and required reviewers (the release owner) is a human step in GitHub settings.

Resolution: Applied 2026-11-28: web (release-web) and api (release-api) are kept. The app has app-android, app-ios and app-desktop (an OS matrix), all with environment release-app; the mobile and desktop example jobs were removed. Creating the release-web, release-app and release-api environments, their secrets and required reviewers remains a human step.

### .github/dependabot.yml.example

Keep only the ecosystems the listed apps use and point directories at their apps.

Resolution: Applied 2026-11-28: the Terraform entry was removed (no infra/), and the Gradle and Swift directories now point at /apps/app/android and /apps/app/ios. github-actions is kept. npm and pip stay until ADR-001 and the Components stacks decide which ecosystems the apps use; a header comment says so.

### GitHub labels, milestones and ruleset (not a file)

A human (or an agent explicitly authorized to change GitHub settings) runs: `bash scripts/setup-github.sh --repo Bankole2000/family-story --apps web,app,api --ruleset --approvals 0` (0 approvals: one person owns everything, and GitHub does not let anyone approve their own pull requests). After CI runs on pull requests, re-run with `--required-check ci-ok`. Milestones come from the docs/ROADMAP.md Milestones table; fill in its slice names first. Record here who ran it.

Resolution: Run by the owner (@bankole2000) on 2026-11-28, in two runs. The first, with `--project-from 7`, copied the template Project as #9 "family-story", linked it, and created the labels and milestones M0 to M6, then stopped on a temporary GitHub API error ("unknown owner type"). The second, `bash scripts/setup-github.sh --all --repo Bankole2000/family-story --apps web,app,api --approvals 0 --project 9`, finished the rest. Verified: ruleset main-guard is active (no deletion, no force-push, pull requests with 0 approvals); auto-merge and delete-branch-on-merge are on; Project #9 has Status (Todo, In Progress, In Review, Blocked, Done), Priority, Complexity, Human Review, AI Ready, Journey (J-01 to J-12, Platform) and Approval. docs/GITHUB.md now says `- Project: Bankole2000 #9`. Still to do: once CI and the risk gate have each run on a pull request, re-run with `--required-check ci-ok,risk-gate`.
