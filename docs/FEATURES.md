# Features

Status: Approved | Owner: @bankole2000 | Version: 0.7 | Last updated: 2026-11-28
References: PRD.md (requirements FR-), ROADMAP.md (milestones)
<!-- review:ignore-columns Requirements, Milestone, Status -->

## How this file works
This file is the list of everything the product lets someone do. It is drafted first and feeds the other documents: when it changes, the PRD requirements, DESIGN, TECHNICAL, TESTING and ROADMAP are updated to match, and they refer back to these IDs.

1. **Lists first.** Users, actions, resources and surfaces are short lists with stable IDs. Every feature is built from them, so the same thing always has the same name. Their details feed the other documents: users become roles and permissions, resources the data model and glossary, actions the api operations and audit events, surfaces the apps.
2. **A feature is one sentence:** *user* + *action* + *resource*, with a *scope* where it matters ("own posts only"), on one or more *surfaces*. Its *outcome* is what the user sees when it worked; it becomes the acceptance criterion.
3. **Journeys** group features in the order a user meets them. Milestones are cut from journeys, so each milestone delivers whole journeys end to end (ROADMAP.md).
4. **Status** records the decision only: `proposed`, `approved`, `deferred` or `out-of-scope`. Whether a feature is built is tracked in GitHub through its tasks, not here.
5. **Effective priority** is the lower of the feature's priority and its surface's priority (a Must feature on a Should surface is a Should there).
6. **IDs are stable:** never renumber or reuse them. Mark removed items `out-of-scope` instead of deleting them.
7. **Only humans approve.** Agents add new ideas as `proposed` and never change a status.
8. **Adding features:** open this file in `tools/doc-reviewer.html`, choose Review and use "+ Add item". "Build from lists" picks the user, action, resource, surfaces and journey from dropdowns ("+ New" adds a list item on the spot); "Describe in words" takes a sentence that an agent turns into a row.
9. **Generated columns:** the Requirements column (from the PRD), the journeys' Milestone column (from ROADMAP.md) and the coverage matrix are written by `node scripts/check-features.mjs --write`. Don't edit them by hand; CI fails when they are out of date.

## Users
Kinds: `person`, `app` (another program using the product), `agent` (a script or AI agent acting for someone) or `system` (the product itself: checks, calculations, scheduled jobs).

| ID | Name | Kind | Description | Priority |
|---|---|---|---|---|
| U-01 | Visitor | person | Anyone not signed in. Browses and searches public family trees and reads the life stories of people who have died. | Must |
| U-02 | Member | person | A signed-in user. Builds their own family trees, contributes to trees they have joined, records life events and shares life updates. | Must |
| U-03 | System | system | The product itself: checks on every request, calculations and scheduled jobs. | Must |
| U-04 | Tree owner | person | A member who created a tree, or was made an owner of it. Decides who can see and change the tree, and approves contributors' changes when the tree requires approval. | Must |
| U-05 | Platform admin | person | Staff who handle reports about public content and hide content that breaks the rules. | Should |

## Actions
Common verbs are listed; add the ones this product needs (e.g. `requests`, `accepts`, `pays`, `invites`) and remove those it doesn't.

| ID | Verb | Meaning | Writes data |
|---|---|---|---|
| A-01 | creates | Adds a new record. | yes |
| A-02 | views | Lists records or opens one. | no |
| A-03 | edits | Changes fields of an existing record, including its status. | yes |
| A-04 | archives | Hides a record without deleting it; can be undone. | yes |
| A-05 | removes | Deletes a record permanently. | yes |
| A-06 | searches | Finds records by text. | no |
| A-07 | filters | Narrows a list to records matching a field. | no |
| A-08 | signs in | Starts a session. | yes |
| A-09 | signs out | Ends a session. | yes |
| A-10 | rejects | Refuses a request that breaks a rule, with a stable error code. | no |
| A-11 | records | Stores a record as a side effect of another action (e.g. an audit entry). | yes |
| A-12 | requests | Asks for something that someone else must approve (joining a tree, a change to it). | yes |
| A-13 | approves | Accepts a pending request, which then takes effect. | yes |
| A-14 | declines | Turns down a pending request, with an optional note to the requester. | yes |
| A-15 | invites | Asks someone, by email or a link, to join with a given role. | yes |
| A-16 | queries | Asks a question of the relationship graph and gets derived results. | no |
| A-17 | claims | Links their own account to the person in a tree who represents them. | yes |
| A-18 | reports | Flags content to the platform admins as breaking the rules. | yes |
| A-19 | tags | Marks who appears in a piece of media, and links it to a place or life event. | yes |

## Resources
Kinds: `stored` (kept in the database) or `derived` (calculated from stored data, e.g. a report or a total).

| ID | Name | Kind | Belongs to | Description |
|---|---|---|---|---|
| R-01 | Family tree | stored | — | A collection of people and the relationships between them. Fields: name, description, visibility (private or public), approval setting (whether contributors' changes need an owner's approval), owners. |
| R-02 | Person | stored | R-01 | Someone (or a pet) in a tree. Fields: kind (human or pet), names, birth and death dates (exact, approximate or unknown), living or not, photo, notes. |
| R-03 | Relationship | stored | R-02 | A typed link between two people. Family types: parent, child, partner or spouse, sibling. Other types: friend, lover, pet owner, and others from a configurable list. Optional start and end dates. |
| R-04 | Place | stored | — | Somewhere events happen. Fields: name, type (school, workplace, city, place of worship, hospital and others), address or region, coordinates. Shared between trees so the same school is one place. |
| R-05 | Life event | stored | R-02 | "*Event* happened to *person* at *place*": type (birth, school, graduation, job, move, marriage, death and others), date or date range, place, the people involved with their roles, description, and any media of it (R-15). Kept as its own record so one event can involve several people, a place and media. |
| R-06 | Change request | stored | R-01 | A contributor's add, edit or removal in a tree that requires approval. Fields: the proposed change, requester, status (pending, approved, declined), owner's note. |
| R-07 | Life update | stored | R-02 | A post by a member about themselves or a relative: text and media (R-15), shared with the members of the tree. |
| R-08 | Tree membership | stored | R-01 | A member's access to a tree. Fields: role (owner, contributor, viewer), status (invited, requested, active). |
| R-09 | Account | stored | — | A member's sign-in and profile, optionally linked to the person who represents them in each tree. |
| R-10 | Connection insight | derived | R-01 | An answer from the relationship graph: relatives who share a place, how two people are related, who was where in a period. |
| R-11 | Life story | derived | R-02 | One person's life events in date order, with places and the other people involved. |
| R-12 | Change history | stored | R-01 | Every change applied to a tree: who made it, what changed, when, and the change request that approved it, if any. |
| R-13 | Notification | stored | R-09 | A message to a member about something that needs them or concerns them (join requests, change requests and decisions). |
| R-14 | Content report | stored | — | A report that a public tree, person, media or life update breaks the rules. Fields: what is reported, reason, reporter, status. |
| R-15 | Media | stored | R-01 | A photo or video. Fields: type, file, caption, date taken, place, the people shown (tags), the life event it records. Each one is its own record, linked to the people, place and event, so it can be found from any of them. |
| R-16 | Tree link | stored | R-01 | A link between two trees, through a person in both or a relationship between their people (e.g. a marriage). Fields: the two trees, the linking people, status (pending, active), what each side lets the other see. Both sides confirm it. |
| R-17 | Type | stored | — | An entry in the catalogue of relationship, event and entity types (e.g. friend, graduation, pet). Fields: kind, name, status (proposed, active, retired), who proposed it. Platform admins maintain the catalogue; members propose additions. |

## Surfaces
Where a feature is offered: one row per app in `apps/` (from the project setup), plus SDKs or other packages people use directly.

| ID | Name | App or package | Description | Priority |
|---|---|---|---|---|
| S-01 | Web app | apps/web | The public website, where anyone browses and builds family trees and reads life stories in a browser | Must |
| S-02 | Mobile and desktop app | apps/app | The installed app for phones, tablets and computers, offering the same family trees and life stories | Must |
| S-03 | API | apps/api | The server behind the web and installed apps: stores the relationship graph and answers queries about people, families and life stories | Must |

## Journeys
A journey is what one user does to reach a goal, as features in order. The Milestone column is generated from ROADMAP.md, where each milestone lists the journeys it delivers.

| ID | Name | Main user | Goal | Features, in order | Milestone |
|---|---|---|---|---|---|
| J-01 | Start a family tree | U-02 | Sign up and build a first tree of family members, partners, friends and pets | FT-001, FT-002, FT-003, FT-004, FT-005, FT-006, FT-007, FT-008, FT-009, FT-010, FT-011, FT-012, FT-013, FT-059, FT-060, FT-061, FT-081 | M1 |
| J-02 | Record life stories | U-02 | Capture what happened to each person, where and with whom, and read it back as a life story | FT-014, FT-015, FT-016, FT-017, FT-018, FT-019 | M1 |
| J-03 | Contribute to an existing tree | U-02 | Find a relative's tree, join it and add what they know | FT-020, FT-021, FT-022, FT-023, FT-024 | M2 |
| J-04 | Govern a tree | U-04 | Control who sees and changes a tree, and review contributors' changes | FT-025, FT-026, FT-027, FT-028, FT-029, FT-030, FT-031, FT-032, FT-033, FT-034, FT-035, FT-036, FT-067, FT-068, FT-069, FT-079, FT-082 | M2 |
| J-05 | Discover connections | U-02 | Learn how relatives are connected, e.g. which of them went to the same school | FT-037, FT-038, FT-039, FT-040, FT-041 | M4 |
| J-06 | Share life updates | U-02 | Tell the family what is happening and have it become part of the family story | FT-042, FT-043, FT-044, FT-045, FT-080 | M3 |
| J-07 | Explore public trees | U-01 | Browse public family trees and life stories without an account | FT-046, FT-047, FT-048, FT-049 | M2 |
| J-08 | Moderate public content | U-05 | Keep public trees and updates within the rules | FT-050, FT-051, FT-052 | M4 |
| J-09 | Preserve family media | U-02 | Keep the family's photos and videos, and find them by who is in them, where and at which event | FT-053, FT-054, FT-055, FT-056, FT-057, FT-058, FT-073 | M3 |
| J-10 | Link family trees | U-04 | Connect their tree to another family's, e.g. after a marriage, while each side controls what the other sees | FT-062, FT-063, FT-064, FT-065, FT-066 | M6 |
| J-11 | Manage my account and data | U-02 | Control the records about themselves, including leaving the platform | FT-070, FT-071, FT-072 | M4 |
| J-12 | Propose new types | U-02 | Get a new kind of relationship or event added so they can record it | FT-074, FT-075, FT-076, FT-077, FT-078 | M4 |

## Features
| ID | User | Action | Resource | Scope | Surfaces | Outcome | Priority | Depends on | Journey | Requirements | Status |
|---|---|---|---|---|---|---|---|---|---|---|---|
| FT-001 | U-01 Visitor | A-01 creates | R-09 Account | Email and password, or a social sign-in | S-01, S-02 | They are signed in and see "Start a family tree" | Must | — | J-01 | FR-001 | approved |
| FT-002 | U-02 Member | A-08 signs in | R-09 Account | — | S-01, S-02 | They see their trees and their family feed | Must | FT-001 | J-01 | FR-001 | approved |
| FT-003 | U-02 Member | A-09 signs out | R-09 Account | This device only | S-01, S-02 | The session ends and private trees are no longer shown on this device | Must | FT-002 | J-01 | FR-001 | approved |
| FT-004 | U-02 Member | A-01 creates | R-01 Family tree | Private by default, with approval required; the creator becomes its owner | S-01, S-02 | The new tree opens with the member as its first person | Must | FT-002 | J-01 | FR-002 | approved |
| FT-005 | U-02 Member | A-01 creates | R-02 Person | Kind human, in a tree they can edit | S-01, S-02 | The person appears on the tree with their name, dates and photo | Must | FT-004 | J-01 | FR-003 | approved |
| FT-006 | U-02 Member | A-01 creates | R-03 Relationship | Family types (parent, child, partner or spouse, sibling), in a tree they can edit | S-01, S-02 | A line joins the two people and the tree lays itself out by generation | Must | FT-005 | J-01 | FR-004 | approved |
| FT-007 | U-02 Member | A-02 views | R-01 Family tree | Trees they own or belong to | S-01, S-02 | They can pan, zoom, centre on any person and open that person's details | Must | FT-005 | J-01 | FR-002 | approved |
| FT-008 | U-02 Member | A-03 edits | R-02 Person | In a tree they can edit | S-01, S-02 | The change shows everywhere the person appears | Must | FT-005 | J-01 | FR-003 | approved |
| FT-009 | U-02 Member | A-05 removes | R-02 Person | In a tree they can edit; also removes their relationships and their part in events, after a confirmation | S-01, S-02 | The person is gone from the tree, life stories and insights | Should | FT-005 | J-01 | FR-003 | approved |
| FT-010 | U-02 Member | A-03 edits | R-03 Relationship | Type and start and end dates (e.g. marriage and divorce), or removal, in a tree they can edit | S-01, S-02 | The line changes or disappears, and the tree lays itself out again | Must | FT-006 | J-01 | FR-004 | approved |
| FT-011 | U-02 Member | A-01 creates | R-03 Relationship | Non-family types: friend, lover, pet owner and others from a configurable list | S-01, S-02 | The link shows in its own style and can be shown or hidden in the tree view | Must | FT-006 | J-01 | FR-004 | approved |
| FT-012 | U-02 Member | A-01 creates | R-02 Person | Kind pet | S-01, S-02 | The pet appears linked to its owners | Should | FT-005 | J-01 | FR-003 | approved |
| FT-013 | U-03 System | A-10 rejects | R-03 Relationship | Impossible ones: a person as their own ancestor, a duplicate link, a parent born after their child | S-03 | The member sees why the link was refused, and nothing is saved | Should | FT-006 | J-01 | FR-004 | approved |
| FT-014 | U-02 Member | A-01 creates | R-04 Place | With type and location; existing places with a similar name are suggested first | S-01, S-02 | The place can be picked for events, and the same school or city isn't entered twice | Must | FT-002 | J-02 | FR-005 | approved |
| FT-015 | U-02 Member | A-01 creates | R-05 Life event | Type, date or date range (exact, approximate or unknown), place, one or more people with their roles, in a tree they can edit | S-01, S-02 | The event shows in the life story of every person involved | Must | FT-005, FT-014 | J-02 | FR-006 | approved |
| FT-016 | U-02 Member | A-03 edits | R-05 Life event | Any field, or removal, in a tree they can edit | S-01, S-02 | Every life story the event appears in is updated | Must | FT-015 | J-02 | FR-006 | approved |
| FT-017 | U-02 Member | A-02 views | R-11 Life story | A person in a tree they can view | S-01, S-02 | The person's events in date order on a timeline, each with its place, the other people involved and its media | Must | FT-015 | J-02 | FR-007 | approved |
| FT-018 | U-02 Member | A-07 filters | R-11 Life story | By event type, place or period | S-01, S-02 | The timeline shows only the matching events | Should | FT-017 | J-02 | FR-007 | approved |
| FT-019 | U-02 Member | A-02 views | R-04 Place | Events and people from trees they can view | S-01, S-02 | The place's page lists who was there, when and for what | Should | FT-014 | J-02 | FR-005 | approved |
| FT-020 | U-02 Member | A-06 searches | R-01 Family tree | Public trees, by tree, family or person name | S-01, S-02 | Matching public trees, each with its owner and number of people | Must | FT-002 | J-03 | FR-008 | approved |
| FT-021 | U-02 Member | A-12 requests | R-08 Tree membership | To contribute to a tree they found | S-01, S-02 | They see "Request sent", and the owners are notified | Must | FT-020 | J-03 | FR-008 | approved |
| FT-022 | U-02 Member | A-12 requests | R-06 Change request | Adds, edits and removals in a tree they contribute to, when the tree requires approval | S-01, S-02 | The change shows as "awaiting approval" to them and to the owners; it isn't applied yet | Must | FT-021 | J-03 | FR-009 | approved |
| FT-023 | U-02 Member | A-02 views | R-06 Change request | Their own requests | S-01, S-02 | Each request shows as pending, approved or declined, with the owner's note | Must | FT-022 | J-03 | FR-009 | approved |
| FT-024 | U-02 Member | A-17 claims | R-02 Person | The person in a tree who is them; an owner confirms | S-01, S-02 | Their profile links to that person, and their life updates appear in that person's story | Should | FT-021 | J-03 | FR-010 | approved |
| FT-025 | U-04 Tree owner | A-03 edits | R-01 Family tree | Visibility: private or public | S-01, S-02 | A private tree is seen only by its members; a public one appears in search and to visitors | Must | FT-004 | J-04 | FR-011 | approved |
| FT-026 | U-04 Tree owner | A-03 edits | R-01 Family tree | Approval setting: whether contributors' changes need an owner's approval (on by default); owners' own changes never do | S-01, S-02 | When on, contributors' changes become change requests; when off, they apply at once | Must | FT-004 | J-04 | FR-009 | approved |
| FT-027 | U-04 Tree owner | A-15 invites | R-08 Tree membership | By email or link, as viewer or contributor | S-01, S-02 | The invitee joins with that role once they accept | Must | FT-004 | J-04 | FR-012 | approved |
| FT-028 | U-04 Tree owner | A-13 approves | R-08 Tree membership | Requests to join their tree | S-01, S-02 | The requester becomes a contributor and is notified | Must | FT-021 | J-04 | FR-008 | approved |
| FT-029 | U-04 Tree owner | A-14 declines | R-08 Tree membership | Requests to join their tree, with an optional note | S-01, S-02 | The requester is notified and gets no access | Must | FT-021 | J-04 | FR-008 | approved |
| FT-030 | U-04 Tree owner | A-13 approves | R-06 Change request | Pending requests in their tree | S-01, S-02 | The change is applied to the tree and the contributor is notified | Must | FT-022 | J-04 | FR-009 | approved |
| FT-031 | U-04 Tree owner | A-14 declines | R-06 Change request | Pending requests in their tree, with an optional note | S-01, S-02 | The change is discarded and the contributor sees the note | Must | FT-022 | J-04 | FR-009 | approved |
| FT-032 | U-04 Tree owner | A-03 edits | R-08 Tree membership | Change a member's role (including making them an owner) or remove them | S-01, S-02 | The member's access changes at once | Must | FT-027 | J-04 | FR-012 | approved |
| FT-033 | U-02 Member | A-02 views | R-13 Notification | Their own: join requests, change requests and decisions | S-01, S-02 | An unread count; opening a notification goes to its request or tree | Must | FT-002 | J-04 | FR-013 | approved |
| FT-034 | U-03 System | A-11 records | R-12 Change history | Every change applied to a tree | S-03 | Each entry shows who changed what and when, and the request that approved it | Should | FT-005 | J-04 | FR-014 | approved |
| FT-035 | U-04 Tree owner | A-02 views | R-12 Change history | Trees they own | S-01, S-02 | A list of changes, newest first, with who made and who approved each | Should | FT-034 | J-04 | FR-014 | approved |
| FT-036 | U-04 Tree owner | A-04 archives | R-01 Family tree | Trees they own; can be restored | S-01, S-02 | The tree is hidden from everyone, including search, until restored | Should | FT-004 | J-04 | FR-015 | approved |
| FT-037 | U-02 Member | A-16 queries | R-10 Connection insight | Relatives who share a place (same school, workplace, city or place of worship), in a tree they can view | S-01, S-02 | Relatives grouped by place, with overlapping dates highlighted | Must | FT-015 | J-05 | FR-016 | approved |
| FT-038 | U-02 Member | A-16 queries | R-10 Connection insight | How two people in a tree they can view are related | S-01, S-02 | The path is highlighted on the tree and named in words, e.g. "second cousin once removed" | Must | FT-006 | J-05 | FR-017 | approved |
| FT-039 | U-02 Member | A-16 queries | R-10 Connection insight | Events by place and period across a tree, e.g. who lived in a city in the 1980s | S-01, S-02 | The people and events that match, on a timeline or map | Should | FT-015 | J-05 | FR-016 | approved |
| FT-040 | U-02 Member | A-16 queries | R-10 Connection insight | Social ties across a family, e.g. which relatives share a friend | S-01, S-02 | The relatives and the people or pets they share | Should | FT-011 | J-05 | FR-016 | approved |
| FT-041 | U-03 System | A-01 creates | R-10 Connection insight | Suggested discoveries for each tree, refreshed on a configurable schedule | S-03 | Cards on the tree's home page, e.g. "3 relatives attended the same school" | Could | FT-037 | J-05 | FR-018 | approved |
| FT-042 | U-02 Member | A-01 creates | R-07 Life update | About themselves or a person they can edit; text, photos and videos; shared with the tree's members | S-01, S-02 | The update appears in the tree's feed | Must | FT-005 | J-06 | FR-019 | approved |
| FT-043 | U-02 Member | A-02 views | R-07 Life update | The feed of trees they belong to, newest first | S-01, S-02 | Updates from their family trees in one feed | Must | FT-042 | J-06 | FR-019 | approved |
| FT-044 | U-02 Member | A-01 creates | R-05 Life event | From a life update, by tagging its type, date and place | S-01, S-02 | The event joins the person's life story, linked to the update | Should | FT-042, FT-015 | J-06 | FR-020 | approved |
| FT-045 | U-02 Member | A-03 edits | R-07 Life update | Their own updates, including removal | S-01, S-02 | The feed shows the changed update, or no longer shows it | Should | FT-042 | J-06 | FR-019 | approved |
| FT-046 | U-01 Visitor | A-06 searches | R-01 Family tree | Public trees, by tree, family or person name | S-01, S-02 | Matching public trees | Must | — | J-07 | FR-021 | approved |
| FT-047 | U-01 Visitor | A-02 views | R-01 Family tree | Public trees; living people show as "Living person" with no details, and media showing them is hidden | S-01, S-02 | The tree with full details of people who have died | Must | FT-046 | J-07 | FR-021 | approved |
| FT-048 | U-01 Visitor | A-02 views | R-11 Life story | People in public trees who have died | S-01, S-02 | The person's life story, read only | Should | FT-047 | J-07 | FR-021 | approved |
| FT-049 | U-03 System | A-10 rejects | R-01 Family tree | Any view of a private tree, or of its people, events or updates, by someone who isn't a member | S-03 | They get "not found", so nothing shows that the tree exists | Must | FT-004 | J-07 | FR-011 | approved |
| FT-050 | U-02 Member | A-18 reports | R-14 Content report | A public tree, person, media or life update, with a reason | S-01, S-02 | They see "Report sent", and the admins see it in their queue | Should | — | J-08 | FR-022 | approved |
| FT-051 | U-05 Platform admin | A-02 views | R-14 Content report | Open reports | S-01 | A queue of reports, oldest first, each linking to the reported content | Should | FT-050 | J-08 | FR-022 | approved |
| FT-052 | U-05 Platform admin | A-04 archives | R-01 Family tree | A public tree that breaks the rules; the owners are notified with the reason | S-01 | The tree is hidden from search and visitors until an admin restores it | Should | FT-051 | J-08 | FR-022 | approved |
| FT-053 | U-02 Member | A-01 creates | R-15 Media | Photos and videos, in a tree they can edit; file size and video length limits are configurable | S-01, S-02 | The media appears in the tree's album | Must | FT-004 | J-09 | FR-023 | approved |
| FT-054 | U-02 Member | A-19 tags | R-15 Media | The people shown, the place and the life event, in a tree they can edit | S-01, S-02 | The media shows in each tagged person's life story and on the place's and event's pages | Must | FT-053, FT-005 | J-09 | FR-024 | approved |
| FT-055 | U-02 Member | A-02 views | R-15 Media | Of a person, place or event, in a tree they can view | S-01, S-02 | A gallery of the matching photos and videos, newest or by date taken | Must | FT-054 | J-09 | FR-023 | approved |
| FT-056 | U-02 Member | A-16 queries | R-10 Connection insight | Media in which two or more chosen people appear together | S-01, S-02 | The photos and videos they share, with the places and events | Should | FT-054 | J-09 | FR-024 | approved |
| FT-057 | U-02 Member | A-03 edits | R-15 Media | Caption, date, tags, or removal, in a tree they can edit | S-01, S-02 | Every page the media appears on is updated | Should | FT-053 | J-09 | FR-023 | approved |
| FT-058 | U-03 System | A-10 rejects | R-15 Media | Files over the configurable size or length limits, or of unsupported types | S-03 | The member sees which limit was exceeded, and nothing is stored | Should | FT-053 | J-09 | FR-023 | approved |
| FT-059 | U-02 Member | A-13 approves | R-03 Relationship | Relationships another member claims with them (e.g. friend, lover). Until confirmed, the link shows only to the proposer, marked "Pending". Which types need confirmation is a setting (default: all non-family types) | S-01, S-02 | Once accepted, the link shows to everyone who can see both people | Must | FT-011 | J-01 | FR-025 | approved |
| FT-060 | U-02 Member | A-14 declines | R-03 Relationship | Relationships another member claims with them | S-01, S-02 | The proposer sees it was declined, and nobody else ever sees the link | Must | FT-011 | J-01 | FR-025 | approved |
| FT-061 | U-02 Member | A-03 edits | R-03 Relationship | When accepting a relationship, what the proposer may see of their family (e.g. not their other relatives) | S-01, S-02 | The proposer sees only what was allowed through that connection | Should | FT-059 | J-01 | FR-025 | approved |
| FT-062 | U-04 Tree owner | A-12 requests | R-16 Tree link | Between their tree and another, through a person in both or a relationship between their people | S-01, S-02 | The other tree's owners are notified; the link shows as pending | Should | FT-025 | J-10 | FR-026 | approved |
| FT-063 | U-04 Tree owner | A-13 approves | R-16 Tree link | Requests to link with their tree, choosing what the other tree's members can see | S-01, S-02 | Each tree's members see the other's people and events, as far as each side allows | Should | FT-062 | J-10 | FR-026 | approved |
| FT-064 | U-04 Tree owner | A-14 declines | R-16 Tree link | Requests to link with their tree, with an optional note | S-01, S-02 | The requesting owners are notified and nothing is shared | Should | FT-062 | J-10 | FR-026 | approved |
| FT-065 | U-04 Tree owner | A-05 removes | R-16 Tree link | Links of a tree they own, from either side | S-01, S-02 | The trees stop sharing at once; each keeps its own people | Should | FT-063 | J-10 | FR-026 | approved |
| FT-066 | U-02 Member | A-16 queries | R-10 Connection insight | Across linked trees, within what each link allows | S-01, S-02 | Insights such as shared schools include relatives from linked trees | Could | FT-063, FT-037 | J-10 | FR-026 | approved |
| FT-067 | U-04 Tree owner | A-03 edits | R-01 Family tree | Finer approval rules: per kind of change (adding, editing, removing; people, relationships, events, media) and per contributor (trusted contributors' changes apply directly) | S-01, S-02 | Each change follows the rule that matches it; the rest follow the tree's approval setting | Should | FT-026 | J-04 | FR-027 | approved |
| FT-068 | U-04 Tree owner | A-03 edits | R-01 Family tree | Number of owner approvals a change request needs: from 0 up to the number of owners, default 1 | S-01, S-02 | A change applies once it has that many approvals; a number above the owner count is refused | Must | FT-026, FT-032 | J-04 | FR-027 | approved |
| FT-069 | U-03 System | A-10 rejects | R-08 Tree membership | The last owner leaving, or being removed, before another owner is appointed | S-03 | The owner is asked to appoint a new owner first; a tree never has no owner | Must | FT-032 | J-04 | FR-027 | approved |
| FT-070 | U-02 Member | A-05 removes | R-09 Account | Before deleting, they choose which records about themselves to delete too: their person records, the relationships tied to them, and events and media that involve only them or would be left with no other connections | S-01, S-02 | The account and the chosen records are deleted; records they keep stay in the trees | Must | FT-002 | J-11 | FR-028 | approved |
| FT-071 | U-03 System | A-03 edits | R-02 Person | Person records of a deleted account that were kept | S-03 | They show as "Deleted user" wherever the person was in the tree and graph | Should | FT-070 | J-11 | FR-028 | approved |
| FT-072 | U-02 Member | A-12 requests | R-06 Change request | Removal of a person record that represents them, in any tree they can view; living people don't have to consent to being added, but can ask to be removed | S-01, S-02 | The tree's owners and the platform admins are notified, and the request shows in their own list | Must | FT-022 | J-11 | FR-029 | approved |
| FT-073 | U-02 Member | A-03 edits | R-15 Media | Media they are tagged in: remove their tag, or hide the media | S-01, S-02 | Their tag is gone, or the media no longer shows to others in the tree | Must | FT-054 | J-09 | FR-030 | approved |
| FT-074 | U-02 Member | A-12 requests | R-17 Type | A new relationship, event or entity type | S-01, S-02 | The admins are notified; once approved, the type is available to everyone | Should | FT-002 | J-12 | FR-031 | approved |
| FT-075 | U-05 Platform admin | A-13 approves | R-17 Type | Proposed types | S-01 | The type is added to the catalogue and the proposer is notified | Should | FT-074 | J-12 | FR-031 | approved |
| FT-076 | U-05 Platform admin | A-14 declines | R-17 Type | Proposed types, with an optional note | S-01 | The proposer is notified with the note | Should | FT-074 | J-12 | FR-031 | approved |
| FT-077 | U-05 Platform admin | A-03 edits | R-17 Type | The catalogue: add, rename or retire relationship, event and entity types | S-01 | Members see the updated lists; retired types stay on existing records | Must | — | J-12 | FR-031 | approved |
| FT-078 | U-05 Platform admin | A-03 edits | R-17 Type | Auto-approval of proposals: off, on for all, or on for chosen kinds | S-01 | Matching proposals are approved without an admin | Could | FT-075 | J-12 | FR-031 | approved |
| FT-079 | U-03 System | A-01 creates | R-13 Notification | By email, for invitations, family and friend connection requests, tree link requests and being tagged in media; members choose which emails they get | S-03 | The person gets an email with a link to the request or media | Should | FT-033 | J-04 | FR-032 | approved |
| FT-080 | U-02 Member | A-03 edits | R-07 Life update | Who sees each update: public, all of a tree, chosen trees, and excluding chosen people | S-01, S-02 | Only the chosen audience sees the update | Must | FT-042 | J-06 | FR-033 | approved |
| FT-081 | U-02 Member | A-01 creates | R-01 Family tree | Fictional: characters from books, films or games, or made up for fun; marked as fictional when created | S-01, S-02 | The tree and its people carry a "Fictional" label everywhere they appear, including search | Should | FT-004 | J-01 | FR-034 | approved |
| FT-082 | U-04 Tree owner | A-13 approves | R-06 Change request | In part: each item in a request (a created record, an updated field, a removed field or record) is approved or declined on its own, with an optional note per item; approving or declining all at once stays possible | S-01, S-02 | Only the approved items are applied; the contributor sees which items were declined and why | Should | FT-030 | J-04 | FR-035 | approved |

## Coverage matrix
Generated from the Features table (approved and proposed features only); don't edit it by hand. Each cell lists the actions a user can take on a resource. An empty cell is not an error, but it is worth a look: who can change or remove this resource?

<!-- matrix:start -->
| User \ Resource | Family tree | Person | Relationship | Place | Life event | Change request | Life update | Tree membership | Account | Connection insight | Life story | Change history | Notification | Content report | Media | Tree link | Type |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| U-01 Visitor | searches, views |  |  |  |  |  |  |  | creates |  | views |  |  |  |  |  |  |
| U-02 Member | creates, views, searches | creates, edits, removes, claims | creates, edits, approves, declines | creates, views | creates, edits | requests, views | creates, views, edits | requests | signs in, signs out, removes | queries | views, filters |  | views | reports | creates, tags, views, edits |  | requests |
| U-03 System | rejects | edits | rejects |  |  |  |  | rejects |  | creates |  | records | creates |  | rejects |  |  |
| U-04 Tree owner | edits, archives |  |  |  |  | approves, declines |  | invites, approves, declines, edits |  |  |  | views |  |  |  | requests, approves, declines, removes |  |
| U-05 Platform admin | archives |  |  |  |  |  |  |  |  |  |  |  |  | views |  |  | approves, declines, edits |
<!-- matrix:end -->

## Gaps
Questions found while building the lists that the features don't answer yet. Each needs a decision: add a feature (as `proposed`), or note here that it is intentionally missing.

Decided in the 2026-11-28 review (docs/reviews/2026-11-28-FEATURES.md):
- **Living people's privacy** (review:privacy): living people don't have to consent to being added (e.g. parents add their children, someone adds a long-lost friend), but they can ask to be removed (FT-072). Relationships claimed with another member, such as friendships, need that member's confirmation and show only to the proposer until then (FT-059, FT-060). Public trees still show living people as "Living person" (FT-047). Still open: who counts as living (proposed: no death date and born within a configurable number of years, default 100), who decides removal requests and how the requester's identity is checked, and a privacy and legal review (e.g. GDPR) before launch.
- **Deleting an account and its data:** before deleting, the member chooses which records about themselves to delete too (FT-070); records they keep can show as "Deleted user" (FT-071).
- **Linking trees:** trees can be linked once both sides confirm, and each side controls what the other sees (J-10). Someone confirming a connection can also limit what the proposer sees of their family (FT-061).
- **Approval settings:** finer rules per kind of change and per contributor (FT-067), and a configurable number of approvals per change request, from 0 to the number of owners, default 1 (FT-068). Approval per change request means reviewing each item in a request (a created record, an updated field, a removed field) and accepting or declining it on its own or all together (FT-082, from the owner on 2026-11-28).
- **Several owners:** the number of approvals is set per tree (FT-068); the last owner must appoint another owner before leaving (FT-069).
- **Pets:** kept as people of kind "pet" (R-02); a separate Pet resource was considered and not chosen.
- **Relationship, event and entity types:** platform admins maintain the catalogue (FT-077); members propose new types for admins to approve (FT-074 to FT-076), with optional auto-approval (FT-078).
- **Sources and documents:** not a priority, because the platform is also for family trees of fictional characters (from books or films, or purely for entertainment), not only formal genealogy research. It is social, closer to Instagram or Facebook. Documents may later become another media type (R-15); no feature yet. Fictional trees are drafted as FT-081.
- **Tagging living people in media:** anyone in a tree can tag a living person; that person can remove the tag or hide the media (FT-073).
- **Media storage costs:** storage limits are part of the monetization model, which isn't decided yet (PRD, Open decisions). Size and length limits stay configurable settings (TECHNICAL.md).
- **Notifications by email:** for invitations, connection requests, tree link requests and media tags (FT-079).
- **Fictional trees** (FT-081): the living-person rules (FT-047, FT-072) don't apply to fictional characters. Fictional trees can be linked to other fictional trees and to real ones, e.g. to show that a film character is played by a real actor, or a cartoon character voiced by a real person. Fictional people appear in insights about a real family only as far as the person who created them can access that family, and the real family's tree settings (visibility, members, tree links and what they share) decide which insights are granted (from the owner, docs/reviews/2026-11-28-FEATURES-4.md).
- **Graph database:** Neo4j, a technical decision (TECHNICAL.md, ADR-004), not a feature.
- **Life update privacy:** each update has its own audience (FT-080); FT-042's "shared with the tree's members" is the default.

Still open:
- **GEDCOM import and export:** the standard genealogy file format. Not drafted; likely wanted soon after launch so people can bring existing trees.
- **Comments and reactions on life updates:** intentionally missing for now.

## Not features
Requirements that are not user + action + resource stay in the PRD: quality targets (NFR-), constraints, and "works on every surface" requirements, which the Surfaces list covers.

## Approval
Revision 0.5 approved by Bankole on 2026-11-28 (docs/reviews/2026-11-28-FEATURES-3.md). Revision 0.7 approved by Bankole on 2026-11-28 (docs/reviews/2026-11-28-FEATURES-4.md).
