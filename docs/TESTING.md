# Testing and Acceptance

Status: In review | Owner: @bankole2000 | Version: 0.5 | Last updated: 2026-11-28
References: FEATURES.md, PRD.md, TECHNICAL.md
<!-- review:focus TC-002, TC-005, TC-006, TC-008, TC-013, TC-015, TC-016 -->

## Strategy
Test layers per app:

| App | Unit | Integration | End-to-end | Tools |
|---|---|---|---|---|
| web | {{scope}} | {{scope}} | {{scope}} | {{tools}} |
| app | {{scope}} | {{scope}} | {{scope, mobile devices/simulators and each desktop operating system}} | {{tools}} |
| api | {{scope}} | {{scope, e.g. against a real test database}} | — | {{tools}} |

Contract tests: one per provider–consumer pair in the API contracts table (TECHNICAL.md), including server-to-server pairs. {{How each pair is checked against its contract package, e.g. schema validation of responses in provider tests and generated client types in consumers}}. Providers with installed-client consumers (mobile, desktop) also test against the oldest supported contract version.

Test data: isolated per environment; synthetic only.

## Acceptance tests
| ID | Requirement | Features | Apps | Scenario | Expected result |
|---|---|---|---|---|---|
| TC-000 | M0 | — | all | Fresh clone: follow the README setup, run the "All apps" checks and start every app | Every check passes; each client shows live data from the server. A human checks each client in a browser or the app, including the browser console |
| TC-001 | FR-001, FR-002, FR-003, FR-004 | FT-001, FT-002, FT-004, FT-005, FT-006, FT-007, FT-011, FT-012 | web, app, api | J-01: sign up, create a tree, add parents, a partner, a friend and a pet, and link them | The tree shows generations; the friend link has its own style and can be hidden; the pet is linked to its owner; signing out and in again shows the tree |
| TC-002 | FR-004 | FT-013 | api, web | Try to make a person their own ancestor, link a parent born after their child, and add a duplicate link | Each is refused with a stable error code and a message; nothing is saved |
| TC-003 | FR-005, FR-006, FR-007 | FT-014, FT-015, FT-017, FT-018, FT-019 | web, app, api | J-02: add a school, then a schooling event at it with two people; add a similarly named school | The similar school is suggested first; the event shows in both people's life stories in date order; filtering by place leaves only it; the school's page lists both people |
| TC-004 | FR-008, FR-009, FR-013 | FT-020, FT-021, FT-022, FT-023, FT-028, FT-030, FT-031, FT-033 | web, app, api | J-03 and J-04: member B finds A's public tree and asks to join; A approves; B adds two people; A approves one change and declines the other with a note | B is notified of each decision; the approved person is in the tree, the declined one is not, and B sees A's note |
| TC-005 | FR-009 | FT-026 | api, web | On a tree that requires approval, the owner adds a person; then the owner turns approval off and a contributor adds a person | The owner's change applies at once; with approval off, the contributor's change applies at once with no change request |
| TC-006 | FR-011 | FT-025, FT-049 | api | A non-member and a signed-out visitor request a private tree, one of its people, events and life updates, by ID and through search | Every request answers "not found" and the response holds no data from the tree; making the tree public makes it appear in search |
| TC-007 | FR-012 | FT-027, FT-032 | web, app, api | An owner invites a viewer, who accepts and tries to edit; the owner makes them a contributor, then removes them | The viewer can't edit; as a contributor they can; after removal they can't open the private tree |
| TC-008 | FR-021 | FT-046, FT-047, FT-048 | web, app, api | J-07: a visitor searches for and opens a public tree with living and deceased people and media tagged with a living person | Living people show as "Living person" with no details and their media is hidden; deceased people's life stories are readable |
| TC-009 | FR-019 | FT-042, FT-043, FT-045 | web, app, api | J-06: a member posts a life update with a photo, then edits it; another member of the tree opens their feed | The update shows in the other member's feed, newest first, with the edit |
| TC-010 | FR-023, FR-024 | FT-053, FT-054, FT-055, FT-056, FT-058 | web, app, api | J-09: upload a photo, tag two people, a place and an event; upload a video over the configured limit | The photo shows in both people's life stories and on the place's page, and a search for the two people returns it; the video is refused naming the limit |
| TC-011 | FR-016, FR-017 | FT-037, FT-038 | web, app, api | J-05: with three relatives who attended the same school at overlapping times, query shared places and the relationship between two cousins | The school lists the three relatives with overlapping dates highlighted; the cousins' path is highlighted and named correctly |
| TC-012 | FR-022 | FT-050, FT-051, FT-052 | web, api | J-08: a member reports a public tree; an admin opens the queue and hides the tree | The report is in the queue; the tree disappears from search and visitors, and its owners are notified with the reason |
| TC-013 | FR-025 | FT-059, FT-060, FT-061 | web, app, api | Member A says they are friends with member B; a third member C opens A's and B's people before and after B responds; B accepts but hides their relatives from A; in a second run B declines | Before B responds only A sees the link, marked "Pending"; after accepting C sees it and A can't see B's relatives; after declining only A sees that it was declined |
| TC-014 | FR-027 | FT-067, FT-068, FT-069 | web, api | A tree with two owners requires 2 approvals; a contributor proposes a change; one owner approves, then the other; an owner tries to set 3 approvals; the last remaining owner tries to leave | The change applies only after the second approval; 3 is refused; the last owner is asked to appoint another owner first |
| TC-015 | FR-028 | FT-070, FT-071 | web, app, api | A member with person records, relationships, an event only they are in and a shared event deletes their account, choosing to delete their person records; a second member deletes theirs keeping everything | First member: the account, person record, its relationships and the solo event are gone and the shared event remains for the others. Second member: their person shows as "Deleted user" |
| TC-016 | FR-029 | FT-072 | web, api | A member finds themselves added to a tree they don't belong to and asks for removal | The tree's owners and the admins are notified; the request shows in the member's list with its status |
| TC-017 | FR-030 | FT-073 | web, app, api | A member tagged in a photo removes the tag; in another photo they hide the media | The first photo no longer shows in their life story; the second no longer shows to others in the tree |
| TC-018 | FR-031 | FT-074, FT-075, FT-076, FT-077, FT-078 | web, api | A member proposes a new event type; an admin approves it; the admin retires an existing type and turns on auto-approval for relationship types; the member proposes a relationship type | The approved event type is offered to everyone; existing records keep the retired type; the relationship type is approved without an admin |
| TC-019 | FR-033 | FT-080 | web, app, api | A member posts an update to one of two trees they belong to, excluding one relative, and another update as public | Members of the chosen tree see the first update except the excluded relative; members of the other tree don't; a visitor sees only the public update |
| TC-020 | FR-026 | FT-062, FT-063, FT-064, FT-065, FT-066 | web, api | Owners of two trees link them through a marriage, each limiting what the other sees; then one side removes the link | Each tree's members see the other's people within the limits, and a shared-school insight includes linked relatives; after removal neither sees the other's people |
| TC-021 | FR-032 | FT-079 | api | Invite a person by email, tag a member in a photo, and send a member a connection request after they turned off connection emails | The invitation and tag emails arrive with working links; no connection email is sent |
| TC-022 | FR-034 | FT-081 | web, app, api | A member creates a public fictional tree with characters who have no death date; a visitor searches for and opens it | The tree and its characters show the "Fictional" label in search and on the tree; the characters show in full, not as "Living person" |
| TC-023 | FR-035 | FT-082 | web, app, api | A contributor submits one change request that adds a person, edits a field of another and removes a third person's field; the owner approves the first two items and declines the third with a note | The added person and the edited field are applied; the removed field is still there; the contributor sees the declined item with the owner's note |

A feature's outcome (FEATURES.md) is the starting point for its expected result. Each journey (J-) gets at least one end-to-end test that walks its features in order. Cover failure cases, validation, authorization and critical user journeys. Use synthetic data; never production secrets or personal data. A journey that crosses apps is tested end to end at least once.

## Validation commands
See the README [Commands](../README.md#commands) section. Record here only how and when each check runs (locally, in CI, before release).

## Definition of done
- [ ] Acceptance criteria met and linked to tests
- [ ] For UI changes: a human checked the change in a browser or the app, including that the browser console shows no errors or warnings (such as hydration mismatches); agents report what to check rather than checking it themselves
- [ ] Automated checks passed for every changed app and every app depending on a changed package
- [ ] No unrelated changes or exposed secrets (including in client app configuration)
- [ ] Documentation and the affected apps' CHANGELOG.md updated where user-visible
- [ ] PR reviewed and merged by authorized human

## Release acceptance
{{Per app: critical journeys, security checks, performance targets, supported browsers/devices/OS versions, known limitations, human sign-off}}

## Approval
{{Human approver, revision, date}}
