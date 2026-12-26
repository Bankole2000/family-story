-- Trees, memberships and the graph outbox (TASK-014; J-01 wave contract, plan #60, Trees and
-- permissions, Write path). IDs are UUIDv7 made by the api.

CREATE TABLE trees (
    id                uuid        PRIMARY KEY,
    name              text        NOT NULL,
    -- Only private trees exist in M1; public trees come later (FT-005).
    visibility        text        NOT NULL DEFAULT 'private' CHECK (visibility IN ('private')),
    requires_approval boolean     NOT NULL DEFAULT true,
    fictional         boolean     NOT NULL DEFAULT false,
    created_by        uuid        NOT NULL REFERENCES accounts (id),
    -- The Person created with the tree: its creator.
    root_person_id    uuid        NOT NULL,
    created_at        timestamptz NOT NULL DEFAULT now()
);

-- Who may do what in a tree (docs/TECHNICAL.md, Relational data). Every permission check
-- reads this table before any graph query.
CREATE TABLE tree_memberships (
    tree_id    uuid        NOT NULL REFERENCES trees (id) ON DELETE CASCADE,
    account_id uuid        NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    role       text        NOT NULL CHECK (role IN ('owner', 'contributor', 'viewer')),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tree_id, account_id)
);

CREATE INDEX tree_memberships_account_id_idx ON tree_memberships (account_id);

-- Graph changes waiting for Neo4j. A row is written in the same transaction as the records it
-- belongs to, applied to Neo4j at once, and retried by the api's worker until it is applied.
-- Rows of one tree are applied in id (time) order.
CREATE TABLE graph_outbox (
    id              uuid        PRIMARY KEY,
    tree_id         uuid        NOT NULL REFERENCES trees (id) ON DELETE CASCADE,
    -- Who made the change; NULL for changes the api makes itself.
    account_id      uuid        REFERENCES accounts (id) ON DELETE SET NULL,
    -- The graph operations, as JSON (`graph::GraphOp`).
    operation       jsonb       NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now(),
    applied_at      timestamptz,
    attempts        integer     NOT NULL DEFAULT 0,
    last_error      text,
    -- When the worker next tries a failed row (OUTBOX_RETRY_SECONDS, with backoff).
    next_attempt_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX graph_outbox_pending_idx ON graph_outbox (next_attempt_at) WHERE applied_at IS NULL;
CREATE INDEX graph_outbox_tree_pending_idx ON graph_outbox (tree_id, id) WHERE applied_at IS NULL;
