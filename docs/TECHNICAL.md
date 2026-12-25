# Technical Specification

Status: In review | Owner: @bankole2000 | Version: 0.4 | Last updated: 2026-12-25
References: FEATURES.md, PRD.md, DESIGN.md
<!-- review:focus ADR-008, "Mobile capabilities", "The exception is SeaweedFS", ADR-009, "Writes to both stores", "Person photos (M1)", "Consumer auth", "Versioning", "Installed clients", "Forced upgrade", "Authentication", "Google sign-in", "Claimed relationships", "Tree view (TASK-018)", "Recommendation" -->

## Architecture overview
Two clients, one server, two databases (all proposed; see the ADRs below):

```
 web (Vue)          app (Tauri: Vue UI in a native shell; iOS, Android, Windows, macOS, Linux)
     \                 /
      \  HTTPS + JSON, typed client from packages/api-contract
       v               v
        api (Rust) ──────────► object storage (photos, videos)
        /        \
       v          v
 graph database    PostgreSQL
 (Neo4j):          (accounts and auth, roles and memberships, change requests,
                   change history and audit, notifications, reports, type catalogue,
  people, places,   settings, outbox)
  events, media,
  relationships
```

- The api is the only component that talks to the databases and object storage. Clients upload media through the api (or to short-lived upload URLs it issues) and never hold storage credentials.
- Web and app share their UI components through `packages/ui` and their api types through `packages/api-contract`, so a screen is built once for both.

## Components
One row per deployable app in `apps/`, per shared package in `packages/`, and for `infra/` if used. App names match folder names, `app:` labels and release tags. Kinds: web client, mobile client, desktop client, server/API, worker, shared package, infrastructure.

| Component | Path | Kind | Stack and version | Deploys to | Owner | Requirements |
|---|---|---|---|---|---|---|
| web | apps/web | Web client | Vue 3, TypeScript, Vite (ADR-005); tree view drawn with Vue Flow (`@xyflow/vue`) and laid out by generation with `@dagrejs/dagre` (Tree view, below; TASK-018) | {{hosting}} | @bankole2000 | FR-001 to FR-033 |
| app | apps/app | Mobile client, Desktop client | Tauri 2 (Rust shell) with the same Vue 3 and TypeScript front end (ADR-008); minimum OS versions (owner, 2026-11-28, Tauri 2 defaults): iOS 14, Android 7.0 (API 24), Windows 10, macOS 10.15, current Ubuntu LTS | {{App Store / Google Play / desktop distribution}} | @bankole2000 | FR-001 to FR-033, except the admin-only FR-022 and FR-031 review screens (web only) |
| api | apps/api | Server/API | Rust, axum, tokio (ADR-006); Neo4j (ADR-004); PostgreSQL with sqlx (ADR-007) | {{hosting}} | @bankole2000 | FR-001 to FR-033 |
| api-contract | packages/api-contract | Shared package | OpenAPI spec generated from the api (e.g. utoipa), with a TypeScript client generated from it for web and app | Not deployed | @bankole2000 | — |
| ui | packages/ui | Shared package | Vue 3 components shared by web and app, including the tree and graph views | Not deployed | @bankole2000 | — |

## Local development
Defaults that avoid the usual clashes on a developer machine; change them only with a reason.
- **Ports:** uncommon ones, so the apps don't collide with other local tools (3000, 5173, 8000 and 8080 are often taken). Rule (owner, 2026-11-28): take the tool's default port, put a 1 in front and add 4, for services run from the code and from Docker alike, so 5432 becomes 15436 and 8080 becomes 18084. That gives api 18084 (from 8080), web 15177 (Vite, 5173), the app's front-end dev server 11424 (Tauri, 1420), PostgreSQL 15436 (5432), Neo4j Bolt 17691 (7687) and its browser 17478 (7474), SeaweedFS's S3 API 18337 (8333) and its file browser 18892 (8888). Each is a setting with that default. Record each app's port in its `.env.example`.
- **Host:** use `127.0.0.1`, not `localhost`, in URLs and bind addresses. `localhost` can resolve to IPv6 first, which adds a delay to every database connection on some systems and makes some dev servers listen on IPv6 only.
- **Databases and other services** run in `docker-compose.yml` (committed) with trust authentication on `127.0.0.1` for local use and CI only, so no password sits in the repository. The exception is SeaweedFS, the local S3-compatible object storage for photos: S3 requests are always signed, so it uses a local-only access key, `local-dev` with secret `local-dev-secret`, for local development and CI only, refuses unsigned requests and creates its private bucket `family-story` on start. It replaced MinIO, whose images are no longer published (owner, 2026-12-13). Each developer's extra services (caches, queues, other databases) go in a gitignored `docker-compose.override.yml`, which Compose loads automatically; commented-out services there cost nothing until needed. Turn off automatic restarts for local containers.
- **CORS:** each server reads the allowed client origins from configuration (e.g. `API_CORS_ORIGINS`), with defaults for every local client: the web dev server and the desktop and mobile shells.

## Repository and workspace
- Monorepo tooling: see ADR-001. pnpm workspaces for the TypeScript side (`apps/web`, the app's front end, `packages/ui`, `packages/api-contract`) and a Cargo workspace for the Rust side (`apps/api`, the app's `src-tauri`, shared crates); task runner `just`.
- Dependency rules: apps may depend on packages; packages never depend on apps; apps never import from another app's folder.
- {{Naming, code style, generated-code locations}}

Commands are listed in the README [Commands](../README.md#commands) section, not here.

## Modules
Significant modules within each component.

| Component | Module | Responsibility | Dependencies | Requirements |
|---|---|---|---|---|
| {{Component}} | {{Module}} | {{Purpose}} | {{Dependencies}} | FR-001 |

## Domain and data model
Start from the resources (R-) in FEATURES.md: each stored resource becomes an entity, "Belongs to" becomes a relationship, and derived resources become queries or views. The users (U-) and the actions each may take (the coverage matrix) become the roles and permissions.

### Graph model (proposed, ADR-003)
The api owns a graph database (ADR-004) for people, places, life events and media. Each FEATURES.md resource is a node; relationships between them are edges.

- **Nodes:** `Tree` (R-01), `Person` (R-02, with `kind` human or pet, and the `account_id` of the member who claimed it, if any), `Place` (R-04), `Event` (R-05), `Media` (R-15), `LifeUpdate` (R-07). Accounts live in PostgreSQL (below). Each event node also has a label for its type (e.g. `:Schooling`, `:Employment`, `:Marriage`, `:Birth`), from a configurable list.
- **Person to person:** typed edges for R-03: `PARENT_OF`, `PARTNER_OF`, `SIBLING_OF`, `FRIEND_OF`, `LOVER_OF`, `OWNS_PET`, each with optional `from` and `to` dates.
- **Life events are nodes, not single edges:** `(Person)-[:PARTICIPATED_IN {role}]->(Event)-[:AT]->(Place)`. An edge such as `(Person)-[:SCHOOLED_AT]->(Place)` can connect only two nodes, and in Neo4j nothing can point at an edge. An event node can have many participants (a wedding: spouses, witnesses), media, sources and life updates linked to it.
- **Shortcut edges (optional):** for frequent queries, the api may derive edges such as `(Person)-[:SCHOOLED_AT {from, to}]->(Place)` from the event nodes and keep them in step when events change. They are never edited directly.
- **Media:** `(Media)-[:DEPICTS]->(Person)`, `(Media)-[:TAKEN_AT]->(Place)`, `(Media)-[:OF]->(Event)`. The file itself lives in object storage; the node holds its metadata and storage key. Limits are settings: `MEDIA_MAX_IMAGE_MB` (default 20), `MEDIA_MAX_VIDEO_MB` (default 500), `MEDIA_MAX_VIDEO_SECONDS` (default 600).
- **Person photos (M1)** (owner, 2026-11-29): a simple upload through the api (multipart, no resumable or background upload yet) to S3-compatible object storage: SeaweedFS locally (`weed mini`), with its S3 API on port 18337 and its file browser on 18892 (from 8333 and 8888, per the local port rule). The api stores the object key and serves the photo through short-lived presigned URLs (`PHOTO_URL_TTL_SECONDS`, default 3600); clients never get storage credentials. Settings: `S3_ENDPOINT` (default `http://127.0.0.1:18337`), `S3_BUCKET` (default `family-story`), `S3_ACCESS_KEY` and `S3_SECRET_KEY` (local defaults `local-dev` and `local-dev-secret`; real values come from the deployment's secrets).
- **Trees and access:** every Person, Event, Media and LifeUpdate belongs to one Tree (`IN_TREE`). Memberships, roles and tree links are in PostgreSQL: the api first works out which trees (and which parts of linked trees) the caller may view, then passes those tree IDs into every graph query as a parameter (FT-049). Places are shared between trees.
- **Example (FT-037):** relatives who went to the same school:
  `MATCH (t:Tree {id: $tree})<-[:IN_TREE]-(a:Person)-[:PARTICIPATED_IN]->(:Schooling)-[:AT]->(s:Place)<-[:AT]-(:Schooling)<-[:PARTICIPATED_IN]-(b:Person)-[:IN_TREE]->(t) WHERE a <> b RETURN s, collect(DISTINCT a) + collect(DISTINCT b) AS people`, then filtered to people related by a kinship path.

### Relational data (proposed, ADR-007)
PostgreSQL holds everything that isn't relationship data: accounts and sign-in (R-09), roles and tree memberships (R-08), tree links and what each side shares (R-16), change requests (R-06), change history and other audit entries (R-12), notifications (R-13), content reports (R-14), the type catalogue (R-17) and settings. Graph records refer to these by ID (e.g. `account_id`, `tree_id`), and the api checks every permission in PostgreSQL before it queries the graph.

- **Writes to both stores** (J-01 wave contract, M1; owner to confirm in this review): the two databases can't share a transaction. A graph change is saved in PostgreSQL as an outbox row in the same transaction as its records. The api applies it to Neo4j at once and marks the row done; if Neo4j fails, the api's worker retries it (`OUTBOX_RETRY_SECONDS`, default 5) until it is applied. Change history therefore never records a change the graph doesn't eventually have, and the graph never has a change that change history doesn't. Graph queries take the caller's allowed tree IDs as parameters.
- **Logs:** audit and activity entries are kept in PostgreSQL (above). Application logs (requests, errors) are structured output collected by the hosting platform, not database rows (see Logging and observability).

## API and integrations
| ID | Operation | Input/output | Auth and errors | Requirement |
|---|---|---|---|---|
| API-001 | {{Method/path or operation}} | {{Contract}} | {{Policy/errors}} | FR-001 |

{{External integrations, timeouts, retries, idempotency, events/workflows where needed}}

### API contracts
Every server app has a contract package. List every consumer, including other servers.

| Provider | Contract | Consumers | Consumer auth | Compatibility rule |
|---|---|---|---|---|
| api | packages/api-contract | web, app (mobile, desktop) | Session cookie (web), bearer session token (app) | Installed-client window (below) |

### API compatibility
- Clients and servers use generated or shared types from the contract package; they don't hand-write request shapes.
- Versioning (owner, 2026-11-29): additive changes only within `/v1`; breaking changes need `/v2`.
- Installed clients (mobile, desktop) cannot be force-updated instantly. A provider with installed-client consumers supports every client version for 6 months after its release (owner, 2026-11-29).
- Server-to-server: services deploy independently, so for the duration of a rollout both the old and new version of each service are live. Every change must work with the previous version of each consumer and provider.
- Breaking a field or endpoint: add the replacement → release consumers that use it → wait out the compatibility window → remove the old one. Record each step in an ADR.
- Forced upgrade (owner, 2026-11-29): at startup the app reads `min_app_version` from `GET /v1/meta` (public) and, when its own version is older, blocks with "Update required". The api's `MIN_APP_VERSION` setting (default `0.0.0`) sets it.

## Infrastructure
- Tool and layout: see ADR-002 and `infra/AGENTS.md`. {{e.g. modules/ plus environments/<env>/}}
- What it manages: {{networks, databases, hosting, DNS, queues, secret store entries; per environment}}
- What it does not manage: {{e.g. app stores, third-party SaaS configured by hand; list them so nothing is forgotten}}
- State: {{remote backend and locking}}. Applying changes is a release step (DEPLOYMENT.md).

## Third-party services and costs
| Service | Used by | Purpose | Plan / tier | Expected monthly cost | Limits and lock-in notes |
|---|---|---|---|---|---|
| {{Service}} | {{component}} | {{Purpose}} | {{Free / paid tier}} | {{Estimate}} | {{Quotas, exit path}} |

## Error handling
{{How errors are classified, surfaced to users (messages, codes) and to developers; retry and fallback rules; offline behavior for mobile and desktop; what must never be shown to users}}

## Logging and observability
Proposed (ADR-007): audit and activity entries in PostgreSQL; application logs as structured output from the api, collected by the hosting platform.

{{What each component logs and at which level, structured format, request/correlation IDs passed from client to server and between services, crash reporting for mobile and desktop, what must never be logged (secrets, personal data), metrics and tracing. Alerting and dashboards are in DEPLOYMENT.md.}}

## Security and privacy
- Client apps (web, mobile, desktop) are public: their code and configuration ship to users. They hold no secrets; anything they can access, an attacker can too. All authorization is enforced server-side.
- Internal apps (e.g. admin, ops) are still public on the internet unless the network says otherwise; they rely on server-side authorization like any other client.
- Server-to-server calls use service credentials scoped to what the caller needs, never a forwarded user token.
- **Authentication** (owner, 2026-11-29; ADR-009): the api has its own authentication, with no identity provider. Passwords are hashed with argon2id. Sessions are an httpOnly cookie for the web and a bearer token for the app, which keeps it in the OS keychain. Session tokens are stored only as hashes, so a database leak doesn't give working sessions.
- **Google sign-in** (owner, 2026-11-29 and 2026-12-11): Google is the only social sign-in in M1, on the web and Android. Sign in with Apple is a release prerequisite for the first iOS release (ADR-009). Google sign-in with an email that matches a password account signs in to that account and links Google to it, behind `GOOGLE_LINK_BY_EMAIL` (default true; when false the api refuses with `account_exists`).
- **Open security item, to resolve before launch:** email verification doesn't exist yet, so account emails are unverified. Linking Google by email then trusts an address nobody has confirmed: someone can sign up with another person's email and a password they know, and when that person later signs in with Google they land in, and add their data to, an account the other party can also sign in to. Decide email verification (and whether linking requires it) before launch.
- **Claimed relationships** (FT-059; owner, 2026-11-29 and 2026-12-11): the proposer chooses the other member by email address. The api answers every claim the same way, with no response or timing difference, whether or not the address has an account. On accepting, the accepter is represented in the proposer's tree by the existing person there linked to their account, otherwise by a new person made from their profile. "My relatives" (FT-061) lets the proposer read, not edit, the accepter's immediate family (parents, partners, siblings, children) from the trees the accepter owns.
- {{Permissions, input validation, secrets storage, sensitive data, threat mitigations, retention}}

## Technical decisions
| ID | Decision | Rationale | Status |
|---|---|---|---|
| ADR-001 | Monorepo tooling: pnpm workspaces plus a Cargo workspace, with `just` as the task runner | The stack is TypeScript (web, app front end, shared packages) and Rust (api, Tauri shell), so each side uses its native workspace tool. Tauri's mobile builds generate Android (Gradle) and iOS (Xcode) projects inside the app, which the Cargo and pnpm tools leave alone | Accepted |
| ADR-002 | Infrastructure-as-code tool: {{tool, or "none: managed hosting configured by hand"}} | {{Alternatives and tradeoffs; state storage}} | Proposed |
| ADR-003 | Graph model: people, places, life events and media are nodes; a life event is a node linked to its participants and place, not a single edge | Events with several people, media and sources need a node to attach to (nothing can point at an edge). Alternative: events as edges (`SCHOOLED_AT`), simpler but limited to two nodes; shortcut edges can be derived from event nodes where queries need them | Accepted |
| ADR-004 | Graph database: Neo4j | Chosen by the owner for its advantage at scale: data is stored on disk, so the graph doesn't have to fit in RAM as Memgraph's does, while media metadata and life updates grow with users. Also mature, with a large ecosystem (APOC, Graph Data Science) and managed hosting (AuraDB); Community Edition is GPLv3 and single-instance. The api uses a Bolt driver (e.g. neo4rs) and Cypher. Memgraph (in memory, faster traversals, source-available) was the alternative; no M0 spike is needed | Accepted |
| ADR-005 | Web framework: Vue 3 with TypeScript and Vite | Chosen by the owner. The libraries that matter for drawing trees and graphs (Cytoscape.js, d3, Sigma.js, family-chart) don't depend on a framework, and Vue Flow covers what React Flow does, so Vue loses little on display tooling. React's larger ecosystem is the alternative. The app's front end uses the same choice, so screens are shared | Accepted |
| ADR-006 | API: Rust with axum and tokio; OpenAPI generated from the code into packages/api-contract | Owner's choice of Rust; axum is the most widely used Rust web framework and works with the async database drivers (sqlx for PostgreSQL, a Bolt driver for the graph). Generating the spec from the code keeps the contract and the server in step | Accepted |
| ADR-007 | Two databases: a graph database for relationship data (ADR-004) and PostgreSQL for accounts, authorization, audit and other records | Each kind of data goes where it fits: traversals in the graph; transactions, constraints and relational queries for authorization and audit in PostgreSQL. Costs: two databases to run and back up, and writes to both coordinated through an outbox. Alternative: everything in the graph database, simpler to run but weaker for authorization and audit | Accepted |
| ADR-008 | App: Tauri 2 for iOS, Android, Windows, macOS and Linux, with the shared Vue front end | One code base for five platforms, reusing the web UI, with a Rust shell that matches the api's language. Tauri's mobile support is newer than its desktop support: check camera and photo-library access, background media upload and push notifications in M0 (findings: Mobile capabilities, below). Alternatives: Capacitor (web UI, more mature mobile plugins) or separate native apps | Accepted |
| ADR-009 | Authentication: the api's own accounts and sessions (argon2id password hashes; httpOnly session cookie for the web, bearer token in the OS keychain for the app; session tokens stored only as hashes), with Google as the only social sign-in in M1 (web and Android). Release prerequisite: Sign in with Apple before the first iOS release | Owner's decision, 2026-11-29. Keeps accounts in PostgreSQL with the rest of authorization and adds no identity-provider dependency or cost. App Store rules require Sign in with Apple in an iOS app that offers other social sign-in. Alternative: a hosted identity provider (e.g. Cognito, Auth0), less code to own but another service and vendor lock-in. Open before launch: email verification (Security and privacy) | Accepted |

### Mobile capabilities (ADR-008, TASK-009)
M0 check, 2026-11-29, against Tauri 2.12 (wry 0.57.4).

- **How it was checked:** by reading each plugin's documentation and its Android (Kotlin) and iOS (Swift) source. It was not run on an emulator or a device: the owner chose to skip the emulator to save compute. Each row says what is still to be confirmed on a device.
- **Effort** below is one developer's working days, for both platforms.

| Capability | Result | How (plugin, version) | Limits | Fallback and effort | Still to confirm on a device |
|---|---|---|---|---|---|
| Take a photo or video | Works with limits (from source) | No plugin: the WebView's `<input type="file" accept="image/*" capture>` (or `video/*`). On Android, wry's file chooser opens the system camera (`ACTION_IMAGE_CAPTURE`, `ACTION_VIDEO_CAPTURE`) and asks for the camera permission if the manifest declares it. On iOS, WKWebView offers the camera for `capture` itself | Uses the system camera app, with no in-app viewfinder or control over resolution or length. Android falls back to the file picker if no camera app is installed | A custom camera plugin (Kotlin CameraX, Swift AVFoundation) if M3 needs an in-app camera: about 3–5 days | Capture a photo and a video on Android and iOS, and check the file reaches the page |
| Pick from the photo library | Works with limits (from source) | `tauri-plugin-dialog` 2.8.4, `open({ pickerMode: 'media', multiple: true })` | Android uses `ACTION_GET_CONTENT` (the system picker, not Android's newer photo picker) and returns `content://` URIs. iOS uses `PHPicker` and copies each item into the app's sandbox, so large videos take time and space before the page gets a `file://` path | None needed. Android's photo picker (`PickVisualMedia`) through a small custom plugin, if wanted: about 1 day | Pick several photos and a large video on each platform |
| Upload a large file in the background | Doesn't work in the background (from source) | `tauri-plugin-upload` 2.5.0 streams the file over HTTP from Rust (reqwest), with progress | The upload runs only while the app's process is alive: Android stops it when it kills the app, and iOS suspends it seconds after the app leaves the screen. It takes a file path, so Android's `content://` URIs from the picker must be copied to a file first. No resume after a failure | A custom plugin: Android WorkManager (a foreground service with a notification for long uploads) and iOS background `URLSession`, ideally with resumable (chunked) uploads in the api. About 5–8 days | Owner check on a real device: start a large upload, leave the app, and see whether it finishes |
| Receive a push notification | Pending: no push provider chosen | Candidate: community plugin `tauri-plugin-notifications` 0.5 (MIT), with FCM on Android and APNs on iOS behind an opt-in push feature. The official `tauri-plugin-notification` 2.8.1 shows local notifications only | {{Push provider and its limits: FCM and APNs directly, or a service on top of them; owner decision}}. The approved requirements ask only for in-app (FR-013) and email (FR-032) notifications, so push needs a feature in FEATURES.md first | A custom plugin around the provider's Android and iOS SDKs: about 5 days. Setting up the candidate plugin once a provider is chosen: about 1–2 days, plus a Firebase project and an Apple push key (owner) | {{Run once the provider is chosen: device token registration and receiving a push on a real Android device and iPhone}} |

- **iOS:** {{Not checked on iOS yet. It needs a Mac to run `tauri ios init` and the simulator, or an iPhone for push and background upload; the iOS rows above come from the plugins' Swift source only}}.
- **Overall:** nothing found so far needs Capacitor. Background upload needs custom native code in either framework, and push waits for the provider choice. The owner decides whether ADR-008 stands.

### Tree view (TASK-018)
Spike, 2026-12-14, re-run 2026-12-25. Throwaway Vue 3 pages for each candidate on the same synthetic tree: 4 generations, partners with a divorce, siblings, a friend and a pet, plus a 500-person tree. The code is on the unmerged branch `38-tree-view-spike-code` (`spikes/tree-view`; its README says how to open the pages).

- **Layout approach** (every layered candidate): each partnership, or a single parent, becomes a small "union" node, so partner → union → child. Each generation then takes two layers, and partners share a row. Friends, pets and other non-family links are never in the layout: they are placed next to the person they belong to afterwards and drawn as an overlay. Showing or hiding them never moves the family (tested for every candidate).
- **How it was measured:** layout in Node, median of 3 runs after a warm-up (`pnpm run test`), and bundle size minified and gzipped (`pnpm run bundle-size`). Rendering, pan and zoom, and touch weren't measured: agents don't open browsers or devices, so the owner checks the pages (`pnpm run dev`, with `--host 0.0.0.0` for a phone). Timings vary by about 2× between runs; the 2026-12-25 run is shown.
- **"Partners adjacent"** means no other person sits between a couple on their row. "Left out" means people the layout doesn't show.

| Candidate | Layout by generation, partners side by side (500 people) | Non-family links as an overlay | Pan, zoom, centre on a person | Touch in a mobile WebView | Layout / re-layout, 500 people | Render, 500 people | Bundle, gzipped | Licence | Maintenance (2026-12) |
|---|---|---|---|---|---|---|---|---|---|
| Cytoscape.js + dagre | All on generation rows; partners adjacent 88% (180/204); none left out | Yes | Built in (`cy.animate({ center })`) | Built in (pinch, drag); not tested on a device | 1.8 s / 2.1 s | Not tested (no browser) | 167 KB | MIT | Active: 3.35.1, pushed 2026-12-09, 11k stars |
| Cytoscape.js + ELK | All on rows; partners adjacent 70% | Yes | Built in | Built in; not tested on a device | 3.2 s / 2.1 s | Not tested | 621 KB | MIT; elkjs EPL-2.0 | Active |
| d3-dag + SVG + d3-zoom | "medium": partners adjacent 92%; "fast": 13% | Yes | d3-zoom; centring is a few lines | d3-zoom (pinch, drag); not tested on a device | medium 1.9 s / 3.2 s; fast 0.17 s / 0.12 s | Not tested | 71 KB | MIT | Active but one maintainer: 2.0.0, pushed 2026-12-01, 1.5k stars |
| Vue Flow (`@xyflow/vue`) + elkjs | All on rows; partners adjacent 70% | Yes | Built in (`setCenter`, `fitView`) | Built in (d3-zoom inside); not tested on a device | 1.6 s / 1.8 s | Not tested | 547 KB | MIT; elkjs EPL-2.0 or GPL-3.0 | Active: xyflow pushed 2026-12-23, 39k stars; elkjs pushed 2026-12-18 |
| **Vue Flow (`@xyflow/vue`) + `@dagrejs/dagre`** | All on rows; partners adjacent 88%; none left out | Yes | Built in | Built in; not tested on a device | 0.35 s / 0.76 s | Not tested | 86 KB | MIT | Active: `@xyflow/vue` 2.1.0 (2026-12-10), dagre 3.1.5 (2026-12-11) |
| family-chart | Partners adjacent 92%, but it shows only the main person's ancestors and descendants: 32 of 477 left out; centring re-roots and re-lays out the tree | Yes (overlay) | Built in, but centring re-roots | d3-zoom; not tested on a device | 0.06 s / 0.11 s | Not tested | 53 KB | ISC on npm, MIT in the repository | Slower: 0.9.0 (2025-10), pushed 2026-04-08, 813 stars |

- **Recommendation:** Vue Flow (`@xyflow/vue`) for drawing, `@dagrejs/dagre` for the layout, with the union-node approach above, in `packages/ui`, so web and the app share it.
  - **Nodes are Vue components:** person cards, photos, focus and keyboard handling come from `packages/ui` rather than from a canvas.
  - **Fast and small:** layout is under a second at 500 people, and the bundle is the second smallest (86 KB). Pan, zoom, centre and touch are built in.
  - **Both libraries are MIT and actively maintained.**
  - The layout sits behind one function (`layout(tree) → positions`), so the engine can change without touching the drawing.
- **Main risk:** dagre doesn't keep every couple together. 12% (24 of 204) had a sibling or cousin between them. The tree view needs a post-pass that reorders each row to put partners next to each other, or a switch to d3-dag "medium" (92%, but 2 to 4 s at 500 people, so in a Web Worker). Re-layout after an edit also takes about 0.8 s at 500 people. Run it off the main thread, or lay out only the changed branch, if that's felt in use.
- **Not chosen:**
  - **family-chart:** leaves people out and re-roots on centring, which doesn't fit a whole-family view.
  - **ELK variants:** about 480 KB more to download, with EPL or GPL licensing.
  - **Cytoscape.js:** canvas nodes, slower, 167 KB.
- **To confirm in TASK-021:** render time and touch on a phone or the Android WebView.
- **Owner's choice:** merging this section picks the recommendation. To pick another candidate, ask for changes and name it.

## Open decisions and approval
Revision 0.3 approved by Bankole on 2026-11-28 (docs/reviews/2026-11-28-TECHNICAL.md). Revision 0.4 (the owner's M1 decisions of 2026-11-29 and 2026-12-11, TASK-010) is in review. The tree-view library (TASK-018) is picked when the owner merges its PR. Unresolved: ADR-002 (infrastructure-as-code tool), hosting, email verification before launch, and the remaining placeholders.
