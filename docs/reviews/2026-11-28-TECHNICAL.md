# Review: docs/TECHNICAL.md

- Document: `docs/TECHNICAL.md` (status In review, version 0.2 at time of review)
- Reviewer: Bankole
- Date: 2026-11-28
- Verdict: Approved with changes
- Coverage: 64 of 64 items decided; 2 need action; 0 added; 1 with placeholder values; 2 boilerplate
- Review status: Applied

> For agents: apply every entry under "Action required", "Added items" and "Placeholder values" to `docs/TECHNICAL.md`, then replace each "Resolution: pending" with what you did (or why not). Set "Review status" to Applied when all entries are resolved, or Partially applied otherwise. Leave accepted items unchanged. Line numbers refer to the document as reviewed; find items by ID or text if it has changed. Follow AGENTS.md "Applying doc reviews".

## Action required (2)

### ADR-004 · Modify

Section: Technical decisions · Line 135

Original:

```
| ADR-004 | Graph database: Neo4j or Memgraph, chosen after a short spike in M0 that loads a sample family and runs the FT-037 and FT-038 queries on both | Both speak the Bolt protocol and Cypher, so the api can use one Rust driver (e.g. neo4rs) and keep to the shared Cypher subset. Neo4j: stored on disk, mature, large ecosystem (APOC, Graph Data Science), managed hosting (AuraDB); Community Edition is GPLv3 and single-instance. Memgraph: in memory, so very fast traversals but the whole graph must fit in RAM (durability through snapshots and a write-ahead log); MAGE algorithm library; source-available licence. Media metadata and life updates grow with users, which favours Neo4j on RAM cost | Proposed |
```

**Suggested change:** Let's use Neo4j - size advantage at scale.

Resolution: ADR-004 is now Neo4j (Accepted), with the owner's reason (size advantage at scale) and Memgraph as the alternative; the M0 spike is dropped. The architecture diagram, graph model, api component row and FEATURES.md Gaps now name Neo4j.

### ADR-005 · Modify

Section: Technical decisions · Line 136

Original:

```
| ADR-005 | Web framework: Vue 3 with TypeScript and Vite | The owner leans to Vue. The libraries that matter for drawing trees and graphs (Cytoscape.js, d3, Sigma.js, family-chart) don't depend on a framework, and Vue Flow covers what React Flow does, so Vue loses little on display tooling. React's larger ecosystem is the alternative. The app's front end uses the same choice, so screens are shared | Proposed |
```

**Suggested change:** Let's stick with Vue

Resolution: ADR-005 kept as Vue 3 with TypeScript and Vite, marked Accepted as the owner's choice.

## Added items (0)

None.

## Placeholder values (1)

### ADR-001 · Fill placeholders

Section: Technical decisions · Line 132

- Column "Decision": `{{Turborepo or just}}` → just

Resolution: Filled `just` in ADR-001 and in the same placeholder under Repository and workspace. Dependabot example: pip replaced by cargo, since ADR-001 settles pnpm and Cargo.

## Unfilled placeholders (23)

- "web" (line 34): `{{chosen in M0, e.g. Cytoscape.js, d3, Vue Flow}}`, `{{hosting}}`
- "app" (line 35): `{{minimum OS versions}}`, `{{App Store / Google Play / desktop distribution}}`
- "api" (line 36): `{{hosting}}`
- "**Ports:** uncommon ones, so the apps don't collide with other local tools (3000, 5173, 8…" (line 42): `{{e.g. api 18080, web 13000}}`
- "Monorepo tooling: see ADR-001. pnpm workspaces for the TypeScript side (`apps/web`, the a…" (line 48): `{{Turborepo or just}}`
- "{{Naming, code style, generated-code locations}}" (line 50): `{{Naming, code style, generated-code locations}}`
- "{{Component}}" (line 59): `{{Component}}`, `{{Module}}`, `{{Purpose}}`, `{{Dependencies}}`
- API-001 (line 85): `{{Method/path or operation}}`, `{{Contract}}`, `{{Policy/errors}}`
- "{{External integrations, timeouts, retries, idempotency, events/workflows where needed}}" (line 87): `{{External integrations, timeouts, retries, idempotency, events/workflows where needed}}`
- "api" (line 94): `{{user sessions/tokens}}`
- "Versioning: {{e.g. additive changes only within /v1; breaking changes need /v2}}." (line 98): `{{e.g. additive changes only within /v1; breaking changes need /v2}}`
- "Installed clients (mobile, desktop) cannot be force-updated instantly. A provider with in…" (line 99): `{{N months / N versions}}`
- "Forced upgrade: {{how an installed client learns its version is unsupported, e.g. a minim…" (line 102): `{{how an installed client learns its version is unsupported, e.g. a minimum-version endpoint checked at startup}}`
- "Tool and layout: see ADR-002 and `infra/AGENTS.md`. {{e.g. modules/ plus environments/<en…" (line 105): `{{e.g. modules/ plus environments/<env>/}}`
- "What it manages: {{networks, databases, hosting, DNS, queues, secret store entries; per e…" (line 106): `{{networks, databases, hosting, DNS, queues, secret store entries; per environment}}`
- "What it does not manage: {{e.g. app stores, third-party SaaS configured by hand; list the…" (line 107): `{{e.g. app stores, third-party SaaS configured by hand; list them so nothing is forgotten}}`
- "State: {{remote backend and locking}}. Applying changes is a release step (DEPLOYMENT.md)." (line 108): `{{remote backend and locking}}`
- "{{Service}}" (line 113): `{{Service}}`, `{{component}}`, `{{Purpose}}`, `{{Free / paid tier}}`, `{{Estimate}}`, `{{Quotas, exit path}}`
- "{{How errors are classified, surfaced to users (messages, codes) and to developers; retry…" (line 116): `{{How errors are classified, surfaced to users (messages, codes) and to developers; retry and fallback rules; offline behavior for mobile and desktop; what must never be shown to users}}`
- "{{What each component logs and at which level, structured format, request/correlation IDs…" (line 121): `{{What each component logs and at which level, structured format, request/correlation IDs passed from client to server and between services, crash reporting for mobile and desktop, what must never be logged (secrets, personal data), metrics and tracing. Alerting and dashboards are in DEPLOYMENT.md.}}`
- "{{Identity, permissions, input validation, secrets storage, sensitive data, threat mitiga…" (line 127): `{{Identity, permissions, input validation, secrets storage, sensitive data, threat mitigations, retention}}`
- ADR-002 (line 133): `{{tool, or "none: managed hosting configured by hand"}}`, `{{Alternatives and tradeoffs; state storage}}`
- "{{Human approver, revision, unresolved risks}}" (line 142): `{{Human approver, revision, unresolved risks}}`

## Accepted (62)

57 of these were accepted in bulk ("Accept all"), without being opened one by one.

- "Two clients, one server, two databases (all proposed; see the ADRs below):" (line 8)
- "web (Vue) app (Tauri: Vue UI in a native shell; iOS, Android, Windows, macOS, Linux)" (line 10)
- "The api is the only component that talks to the databases and object storage. Clients upl…" (line 26)
- "Web and app share their UI components through `packages/ui` and their api types through `…" (line 27)
- "One row per deployable app in `apps/`, per shared package in `packages/`, and for `infra/…" (line 30)
- "web" (line 34)
- "app" (line 35)
- "api" (line 36)
- "api-contract" (line 37)
- "ui" (line 38)
- "Defaults that avoid the usual clashes on a developer machine; change them only with a rea…" (line 41)
- "**Ports:** uncommon ones, so the apps don't collide with other local tools (3000, 5173, 8…" (line 42)
- "**Host:** use `127.0.0.1`, not `localhost`, in URLs and bind addresses. `localhost` can r…" (line 43)
- "**Databases and other services** run in `docker-compose.yml` (committed) with trust authe…" (line 44)
- "**CORS:** each server reads the allowed client origins from configuration (e.g. `API_CORS…" (line 45)
- "Monorepo tooling: see ADR-001. pnpm workspaces for the TypeScript side (`apps/web`, the a…" (line 48)
- "Dependency rules: apps may depend on packages; packages never depend on apps; apps never …" (line 49)
- "{{Naming, code style, generated-code locations}}" (line 50)
- "Commands are listed in the README [Commands](../README.md#commands) section, not here." (line 52)
- "Significant modules within each component." (line 55)
- "{{Component}}" (line 59)
- "Start from the resources (R-) in FEATURES.md: each stored resource becomes an entity, "Be…" (line 62)
- "The api owns a graph database (ADR-004) for people, places, life events and media. Each F…" (line 65)
- "**Nodes:** `Tree` (R-01), `Person` (R-02, with `kind` human or pet, and the `account_id` …" (line 67)
- "**Person to person:** typed edges for R-03: `PARENT_OF`, `PARTNER_OF`, `SIBLING_OF`, `FRI…" (line 68)
- "**Life events are nodes, not single edges:** `(Person)-[:PARTICIPATED_IN {role}]->(Event)…" (line 69)
- "**Shortcut edges (optional):** for frequent queries, the api may derive edges such as `(P…" (line 70)
- "**Media:** `(Media)-[:DEPICTS]->(Person)`, `(Media)-[:TAKEN_AT]->(Place)`, `(Media)-[:OF]…" (line 71)
- "**Trees and access:** every Person, Event, Media and LifeUpdate belongs to one Tree (`IN_…" (line 72)
- "**Example (FT-037):** relatives who went to the same school:" (line 73)
- "PostgreSQL holds everything that isn't relationship data: accounts and sign-in (R-09), ro…" (line 77)
- "**Writes to both stores:** the two databases can't share a transaction. Proposed: a chang…" (line 79)
- "**Logs:** audit and activity entries are kept in PostgreSQL (above). Application logs (re…" (line 80)
- API-001 — {{Method/path or operation}} (line 85)
- "{{External integrations, timeouts, retries, idempotency, events/workflows where needed}}" (line 87)
- "Every server app has a contract package. List every consumer, including other servers." (line 90)
- "api" (line 94)
- "Clients and servers use generated or shared types from the contract package; they don't h…" (line 97)
- "Versioning: {{e.g. additive changes only within /v1; breaking changes need /v2}}." (line 98)
- "Installed clients (mobile, desktop) cannot be force-updated instantly. A provider with in…" (line 99)
- "Server-to-server: services deploy independently, so for the duration of a rollout both th…" (line 100)
- "Breaking a field or endpoint: add the replacement → release consumers that use it → wait …" (line 101)
- "Forced upgrade: {{how an installed client learns its version is unsupported, e.g. a minim…" (line 102)
- "Tool and layout: see ADR-002 and `infra/AGENTS.md`. {{e.g. modules/ plus environments/<en…" (line 105)
- "What it manages: {{networks, databases, hosting, DNS, queues, secret store entries; per e…" (line 106)
- "What it does not manage: {{e.g. app stores, third-party SaaS configured by hand; list the…" (line 107)
- "State: {{remote backend and locking}}. Applying changes is a release step (DEPLOYMENT.md)." (line 108)
- "{{Service}}" (line 113)
- "{{How errors are classified, surfaced to users (messages, codes) and to developers; retry…" (line 116)
- "Proposed (ADR-007): audit and activity entries in PostgreSQL; application logs as structu…" (line 119)
- "{{What each component logs and at which level, structured format, request/correlation IDs…" (line 121)
- "Client apps (web, mobile, desktop) are public: their code and configuration ship to users…" (line 124)
- "Internal apps (e.g. admin, ops) are still public on the internet unless the network says …" (line 125)
- "Server-to-server calls use service credentials scoped to what the caller needs, never a f…" (line 126)
- "{{Identity, permissions, input validation, secrets storage, sensitive data, threat mitiga…" (line 127)
- ADR-001 — Monorepo tooling: pnpm workspaces plus a Cargo workspace, with {{Turborepo or just}} as t… (line 132)
- ADR-002 — Infrastructure-as-code tool: {{tool, or "none: managed hosting configured by hand"}} (line 133)
- ADR-003 — Graph model: people, places, life events and media are nodes; a life event is a node link… (line 134)
- ADR-006 — API: Rust with axum and tokio; OpenAPI generated from the code into packages/api-contract (line 137)
- ADR-007 — Two databases: a graph database for relationship data (ADR-004) and PostgreSQL for accoun… (line 138)
- ADR-008 — App: Tauri 2 for iOS, Android, Windows, macOS and Linux, with the shared Vue front end (line 139)
- "{{Human approver, revision, unresolved risks}}" (line 142)

## Not shown (2)

- 2 boilerplate items (document header, introduction, "How this file works", "Approval"), approved with the document.

## Not reviewed (0)

None.

<!-- review-baseline {"text|Architecture overview|4d253722":"4d253722","text|Architecture overview|09d2b448":"09d2b448","list|Architecture overview|ee3dbe10":"ee3dbe10","list|Architecture overview|91644156":"91644156","text|Components|fceda1c7":"fceda1c7","row|Components|7cb005a9":"7cb005a9","row|Components|456b52b5":"456b52b5","row|Components|95e77004":"95e77004","row|Components|2b0d9659":"2b0d9659","row|Components|27bd50df":"27bd50df","text|Local development|159a3856":"159a3856","list|Local development|64d6070b":"64d6070b","list|Local development|351cb8c1":"351cb8c1","list|Local development|ef24e9cd":"ef24e9cd","list|Local development|42b98ccd":"42b98ccd","list|Repository and workspace|df5e744b":"df5e744b","list|Repository and workspace|15a279ee":"15a279ee","list|Repository and workspace|50521851":"50521851","text|Repository and workspace|ae57bfc6":"ae57bfc6","text|Modules|366c2890":"366c2890","row|Modules|9432d0bf":"9432d0bf","text|Domain and data model|15d83ca2":"15d83ca2","text|Domain and data model › Graph model (proposed, ADR-003)|910f6634":"910f6634","list|Domain and data model › Graph model (proposed, ADR-003)|b733648d":"b733648d","list|Domain and data model › Graph model (proposed, ADR-003)|8a5db9b7":"8a5db9b7","list|Domain and data model › Graph model (proposed, ADR-003)|f542ee91":"f542ee91","list|Domain and data model › Graph model (proposed, ADR-003)|2d5763ff":"2d5763ff","list|Domain and data model › Graph model (proposed, ADR-003)|de3a29fb":"de3a29fb","list|Domain and data model › Graph model (proposed, ADR-003)|4103e69f":"4103e69f","list|Domain and data model › Graph model (proposed, ADR-003)|d420e363":"d420e363","text|Domain and data model › Relational data (proposed, ADR-007)|468d20fa":"468d20fa","list|Domain and data model › Relational data (proposed, ADR-007)|28943cce":"28943cce","list|Domain and data model › Relational data (proposed, ADR-007)|9b323262":"9b323262","API-001":"66c95058","text|API and integrations|f7327d0a":"f7327d0a","text|API and integrations › API contracts|e596ca9b":"e596ca9b","row|API and integrations › API contracts|14508765":"14508765","list|API and integrations › API compatibility|a7e07f4a":"a7e07f4a","list|API and integrations › API compatibility|ef3fc35a":"ef3fc35a","list|API and integrations › API compatibility|a20203b9":"a20203b9","list|API and integrations › API compatibility|5ac9e0e0":"5ac9e0e0","list|API and integrations › API compatibility|961d1ade":"961d1ade","list|API and integrations › API compatibility|83b78623":"83b78623","list|Infrastructure|277079da":"277079da","list|Infrastructure|900d8167":"900d8167","list|Infrastructure|f0a65619":"f0a65619","list|Infrastructure|0ee7ad77":"0ee7ad77","row|Third-party services and costs|50d4e878":"50d4e878","text|Error handling|acde69e5":"acde69e5","text|Logging and observability|5b9880d2":"5b9880d2","text|Logging and observability|8a94fc9b":"8a94fc9b","list|Security and privacy|f16d23e3":"f16d23e3","list|Security and privacy|e2d6ed00":"e2d6ed00","list|Security and privacy|c014d2fb":"c014d2fb","list|Security and privacy|345e4073":"345e4073","ADR-001":"420051b5","ADR-002":"c45cbb31","ADR-003":"1f0d95b9","ADR-006":"2dd78997","ADR-007":"efb35223","ADR-008":"f23d7bc4","text|Open decisions and approval|03decef5":"03decef5"} -->
