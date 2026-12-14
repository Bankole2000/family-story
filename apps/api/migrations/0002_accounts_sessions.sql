-- Accounts and sessions (TASK-012; docs/TECHNICAL.md, Authentication). IDs are UUIDv7 made
-- by the api. Passwords are stored only as argon2id hashes and session tokens only as their
-- SHA-256 hash, so a database leak gives neither passwords nor working sessions.

CREATE TABLE accounts (
    id                uuid        PRIMARY KEY,
    email             text        NOT NULL,
    display_name      text        NOT NULL,
    -- NULL for accounts that only sign in with Google (TASK-013).
    password_hash     text,
    google_sub        text        UNIQUE,
    -- Placeholder: nothing sets it until email verification exists (M4).
    email_verified_at timestamptz,
    created_at        timestamptz NOT NULL DEFAULT now()
);

-- Email addresses are unique regardless of case.
CREATE UNIQUE INDEX accounts_email_lower_key ON accounts (lower(email));

CREATE TABLE sessions (
    -- SHA-256 of the session token; the token itself is never stored.
    token_hash   bytea       PRIMARY KEY CHECK (octet_length(token_hash) = 32),
    account_id   uuid        NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    -- How the client holds the session: the `fs_session` cookie (web) or a bearer token (app).
    client_kind  text        NOT NULL CHECK (client_kind IN ('cookie', 'token')),
    created_at   timestamptz NOT NULL DEFAULT now(),
    last_seen_at timestamptz NOT NULL DEFAULT now(),
    expires_at   timestamptz NOT NULL
);

CREATE INDEX sessions_account_id_idx ON sessions (account_id);
CREATE INDEX sessions_expires_at_idx ON sessions (expires_at);
