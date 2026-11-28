# Product Requirements Document

Status: Approved | Owner: @bankole2000 | Version: 0.7 | Last updated: 2026-11-28
References: FEATURES.md (users U-, resources R-, surfaces S-, journeys J-, features FT-)

FEATURES.md feeds this document. When features are approved or changed there, the requirements below are updated to match, and each requirement lists the features it covers.

## Vision and problem
Family Story is a public genealogy platform that models human relationships as a graph and turns them into data-driven life stories and insights. Members build family trees, private or public, or contribute to existing ones, with owners approving changes where they choose to. Beyond family ties, the graph holds friends, partners and pets, and life events ("this happened to this person at this place") with their photos and videos. That makes questions such as "which of my relatives went to the same school?" easy to answer. Members share life updates, which enrich the family's story over time. The tone is social, closer to Instagram or Facebook than to formal genealogy research, and trees can be of fictional families too (characters from books or films, or made up for fun).

## Users
The user list (U-) lives in FEATURES.md. Summarize here who they are and what each needs most.

- **Members (U-02)** are the main users. They build family trees (real or fictional) or contribute to existing ones, record people, relationships, places, life events and media, share life updates, and discover how relatives are connected (J-01, J-02, J-03, J-05, J-06, J-09). They need control over who sees what they share and over the records about themselves (J-11), and can propose new relationship and event types (J-12).
- **Tree owners (U-04)** are members who govern a tree: its visibility, its members and their roles, the approval rules for contributors' changes, and links to other trees (J-04, J-10).
- **Visitors (U-01)** browse and search public trees and read the life stories of people who have died, without an account (J-07).
- **Platform admins (U-05)** review reports about public content, hide content that breaks the rules, and maintain the catalogue of relationship, event and entity types (J-08, J-12).
- **The system (U-03)** enforces access and validity rules, records change history, sends notifications and suggests discoveries.

## Platforms
The surfaces each feature is offered on (S-) are listed in FEATURES.md. Record here why the MVP ships on these platforms and which are deliberately deferred.

The MVP ships as the web app (S-01) and the installed mobile and desktop app (S-02), both served by the api (S-03). Admin screens for reports and the type catalogue are on the web app only. {{Which mobile and desktop operating systems and why; platforms deliberately deferred}}

## Objectives and success criteria
- OBJ-001: {{objective and measurable success criterion}}

## MVP scope and functional requirements
Priority uses MoSCoW: Must, Should, Could, Won't. IDs are stable: never renumber or reuse them; mark removed requirements as deprecated.

The Features column lists the FEATURES.md features (FT-) each requirement covers; every approved feature appears in at least one requirement. A requirement that isn't a feature (e.g. "works on every supported platform") writes —. `node scripts/check-features.mjs` checks these links and copies them into FEATURES.md.

| ID | Features | Requirement | Acceptance criterion | Priority |
|---|---|---|---|---|
| FR-001 | FT-001, FT-002, FT-003 | People can create an account, sign in and sign out on the web and installed apps. | A new member can sign up, sign out and sign back in, and sees their trees after signing in. | Must |
| FR-002 | FT-004, FT-007 | Members can create family trees and view the trees they own or belong to. | A new tree is private, requires approval, has its creator as owner and first person, and can be panned, zoomed and centred on a person. | Must |
| FR-003 | FT-005, FT-008, FT-009, FT-012 | Members can add, edit and remove people, human or pet, in trees they can edit. | Changes to a person show everywhere they appear; removing a person also removes their relationships and their part in events, after a confirmation. | Must |
| FR-004 | FT-006, FT-010, FT-011, FT-013 | Members can link people with family relationships and other relationships (friend, lover, pet owner and more from a configurable list), and change or remove them. Impossible links are refused. | The tree lays itself out by generation; non-family links have their own style and can be hidden; a person cannot become their own ancestor or have a parent born after them. | Must |
| FR-005 | FT-014, FT-019 | Members can add places, shared between trees, and see who was at a place and when. | Similar existing places are suggested before a new one is created; a place's page lists the events and people from trees the member can view. | Must |
| FR-006 | FT-015, FT-016 | Members can record life events: a type, a date or date range, a place and the people involved with their roles. | An event appears in the life story of every person involved, and edits show in all of them. | Must |
| FR-007 | FT-017, FT-018 | Members can read a person's life story as a timeline and filter it. | Events appear in date order with their place, other people and media; filters by type, place and period narrow the timeline. | Must |
| FR-008 | FT-020, FT-021, FT-028, FT-029 | Members can find public trees and ask to join them; owners approve or decline. | A join request notifies the owners; approval makes the requester a contributor, and a decline gives no access. Both notify the requester. | Must |
| FR-009 | FT-022, FT-023, FT-026, FT-030, FT-031 | When a tree requires approval, contributors' changes become change requests that owners approve or decline; owners can turn the requirement off. | A pending change is visible to the contributor and owners but not applied; approval applies it, a decline discards it with the owner's note; with approval off, changes apply at once. Owners' own changes never need approval. | Must |
| FR-010 | FT-024 | Members can claim the person in a tree who represents them, once an owner confirms. | Their profile links to that person, and their life updates appear in that person's story. | Should |
| FR-011 | FT-025, FT-049 | Owners choose whether a tree is private or public; private trees are invisible to non-members. | A public tree appears in search; any request for a private tree or its contents by a non-member answers "not found". | Must |
| FR-012 | FT-027, FT-032 | Owners invite people as viewers or contributors, and change roles (including making owners) or remove members. | An invitee joins with the given role after accepting; role changes take effect at once. | Must |
| FR-013 | FT-033 | Members get in-app notifications about join requests, change requests and decisions. | An unread count shows; opening a notification goes to its request or tree. | Must |
| FR-014 | FT-034, FT-035 | Every change applied to a tree is recorded, and owners can read the history. | Each entry shows who changed what, when, and who approved it. | Should |
| FR-015 | FT-036 | Owners can archive a tree and restore it. | An archived tree is hidden from everyone, including search, until restored. | Should |
| FR-016 | FT-037, FT-039, FT-040 | Members can ask the graph which relatives share a place, who was where in a period, and which social ties relatives share. | Results group relatives by place or shared person, with overlapping dates highlighted, limited to trees the member can view. | Must |
| FR-017 | FT-038 | Members can see how two people in a tree are related. | The path is highlighted on the tree and named in words, e.g. "second cousin once removed". | Must |
| FR-018 | FT-041 | The product suggests discoveries for each tree on a configurable schedule. | The tree's home shows cards such as "3 relatives attended the same school". | Could |
| FR-019 | FT-042, FT-043, FT-045 | Members can post life updates with text, photos and videos, read a feed of their trees, and edit or remove their own updates. | An update appears in the feed of the tree's members, newest first; edits and removals show at once. | Must |
| FR-020 | FT-044 | Members can turn a life update into a life event. | Tagging the type, date and place adds the event to the person's life story, linked to the update. | Should |
| FR-021 | FT-046, FT-047, FT-048 | Visitors can search and view public trees and the life stories of people who have died, without seeing living people's details. | Living people show as "Living person", with no details and no media showing them. | Must |
| FR-022 | FT-050, FT-051, FT-052 | Members can report public content; platform admins review reports and can hide trees that break the rules. | A report reaches the admins' queue; a hidden tree disappears from search and visitors, and its owners are told why. | Should |
| FR-023 | FT-053, FT-055, FT-057, FT-058 | Members can upload, view, edit and remove photos and videos within configurable size and length limits. | Media appears in the tree's album and galleries; files over the limits or of unsupported types are refused with the limit named. | Must |
| FR-024 | FT-054, FT-056 | Members can tag the people, place and event in media, and find media where chosen people appear together. | Tagged media shows in each person's life story and on the place's and event's pages; a search for two people returns the media they share. | Must |
| FR-025 | FT-059, FT-060, FT-061 | Relationships claimed with another member, such as friendships, need that member's confirmation, and they choose what the proposer sees of their family. | A pending relationship shows only to the proposer; once accepted it shows to everyone who can see both people; once declined nobody else ever sees it; the proposer sees only what the other member allowed. | Must |
| FR-026 | FT-062, FT-063, FT-064, FT-065, FT-066 | Owners can link their tree to another family's tree; both sides confirm, and each side chooses what the other sees. | Linked trees share people and events within each side's limits; removing the link stops sharing at once; insights can include linked trees. | Should |
| FR-027 | FT-067, FT-068, FT-069 | Owners set approval rules per kind of change and per contributor, and the number of approvals a change request needs; a tree always keeps an owner. | A change applies once it has the configured number of approvals (0 to the number of owners, default 1); the last owner cannot leave or be removed before appointing another. | Must |
| FR-028 | FT-070, FT-071 | Members can delete their account, choosing which records about themselves are deleted with it. | The account and the chosen records are deleted; kept person records show as "Deleted user". | Must |
| FR-029 | FT-072 | People represented in a tree can ask for their person record to be removed, without having consented to being added. | The tree's owners and the platform admins are notified, and the requester can follow the request. | Must |
| FR-030 | FT-073 | People tagged in media can remove their tag or hide the media. | The tag is gone, or the media no longer shows to others in the tree. | Must |
| FR-031 | FT-074, FT-075, FT-076, FT-077, FT-078 | Platform admins maintain the catalogue of relationship, event and entity types; members propose new types, which admins approve or decline, with configurable auto-approval. | An approved type is available to everyone; retired types stay on existing records; auto-approved kinds skip the admin. | Must |
| FR-032 | FT-079 | People get email notifications for invitations, connection requests, tree link requests and media tags, and choose which emails they get. | The email links to the request or media; unsubscribed kinds send no email. | Should |
| FR-033 | FT-080 | Members choose who sees each life update. | Only the chosen audience (public, all of a tree, chosen trees, minus chosen people) sees the update. | Must |
| FR-034 | FT-081 | Members can create trees of fictional characters, labelled as fictional; living-person rules don't apply to them, and they can be linked to fictional or real trees. | A fictional tree and its people carry a "Fictional" label everywhere, including search; its characters show in full on public trees. | Should |
| FR-035 | FT-082 | Owners can approve or decline each item of a change request (a created record, an updated field, a removed field or record) on its own, with an optional note per item, or the whole request at once. | Only the approved items are applied; the contributor sees which items were declined and each note. | Should |

## Out of scope / stretch
- Comments and reactions on life updates: intentionally left out for now (FEATURES.md, Gaps).
- Sources and documents: not a priority; documents may later become a media type (FEATURES.md, Gaps).
- GEDCOM import and export: not drafted; likely wanted soon after launch (FEATURES.md, Gaps).
- Linking family trees (J-10): approved, planned for M6, after launch (ROADMAP.md).

## Business rules and glossary
Resources (R-) in FEATURES.md are the main glossary terms; define them here once, with their rules.

- BR-001: Private trees: anyone who isn't a member gets "not found" for the tree and everything in it, so nothing shows that it exists (FT-049).
- BR-002: Living people don't have to consent to being added (e.g. parents add their children, someone adds a long-lost friend), but they can ask to be removed (FT-072). On public trees, living people show as "Living person", with no details and no media showing them (FT-047). Who counts as living is an open decision.
- BR-003: A relationship claimed with another member needs that member's confirmation; until then only the proposer sees it, marked "Pending". Which types need confirmation is a setting, by default all non-family types (FT-059, FT-060).
- BR-004: Contributors' changes need owner approval when the tree requires it (on by default). The number of approvals is set per tree, from 0 up to the number of owners, default 1, and finer rules can apply per kind of change and per contributor. Owners' own changes never need approval (FT-026, FT-067, FT-068).
- BR-005: A tree always has at least one owner: the last owner must appoint another before leaving or being removed (FT-069).
- BR-006: Fictional trees are labelled as fictional everywhere; living-person rules don't apply to them; they can be linked to fictional and real trees (FT-081). Fictional people appear in insights about a real family only as far as their creator can access that family, within what the real family's tree settings grant.
- BR-007: Two trees are linked only when both sides confirm, and each side chooses what the other sees (FT-062, FT-063).
- BR-008: When a member deletes their account, they choose which records about themselves to delete with it; person records they keep show as "Deleted user" (FT-070, FT-071).
- BR-009: A person tagged in media can remove the tag or hide the media (FT-073).
- BR-010: Media file size and video length limits are configurable settings (FT-058).
- Family tree (R-01): a collection of people and the relationships between them, private or public, real or fictional, with owners and an approval setting.
- Person (R-02): someone in a tree, human or pet.
- Relationship (R-03): a typed link between two people: family (parent, child, partner or spouse, sibling) or other (friend, lover, pet owner and more from the type catalogue).
- Place (R-04): somewhere events happen, such as a school, workplace or city; shared between trees.
- Life event (R-05): "event happened to person at place": a type, a date or date range, a place, the people involved with their roles, and its media.
- Change request (R-06): a contributor's proposed addition, edit or removal in a tree that requires approval, or a person's request to be removed.
- Life update (R-07): a post by a member about themselves or a relative, with its own audience.
- Tree membership (R-08): a member's role on a tree: owner, contributor or viewer.
- Account (R-09): a member's sign-in and profile.
- Connection insight (R-10): an answer from the relationship graph, e.g. relatives who share a place or how two people are related.
- Life story (R-11): one person's life events in date order.
- Change history (R-12): the record of every change applied to a tree.
- Notification (R-13): an in-app or email message about something that needs or concerns a member.
- Content report (R-14): a report that public content breaks the rules.
- Media (R-15): a photo or video, linked to the people, place and event it shows.
- Tree link (R-16): a confirmed link between two trees.
- Type (R-17): an entry in the catalogue of relationship, event and entity types.

## Non-functional requirements
- NFR-001: {{Performance target and measurement}}
- {{Accessibility, reliability, privacy, security, data retention targets}}

## Constraints and risks
- Domain and legal: the product stores personal data about living people who haven't consented to it, including children (BR-002). It needs a privacy and legal review (e.g. GDPR) before public trees ship in M2.
- {{Budget, time and dependencies}}

## Open decisions
- Monetization model, including storage limits for media (FEATURES.md, Gaps). Owner: @bankole2000. Needed before launch (M5).
- Who counts as a living person, who decides removal requests and how the requester's identity is checked; privacy and legal review (e.g. GDPR). Owner: @bankole2000. Needed before public trees ship (M2).

## Approval
Revision 0.7 approved by Bankole on 2026-11-28 (docs/reviews/2026-11-28-PRD.md).
