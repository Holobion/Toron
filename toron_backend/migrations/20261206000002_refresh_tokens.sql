-- Refresh tokens (story 3.5). Server-only: this table is NOT in the `powersync`
-- publication. Only the SHA-256 digest of a token is stored, so the table cannot be replayed.

CREATE TABLE refresh_tokens (
    id uuid PRIMARY KEY,
    -- Tokens issued from one sign-in, rotation after rotation; revoked together.
    family_id uuid NOT NULL,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash bytea NOT NULL,
    created_at timestamptz NOT NULL,
    expires_at timestamptz NOT NULL,
    -- Set when the token was exchanged for its successor (single use).
    rotated_at timestamptz,
    -- Set on sign-out or when a reused token reveals a theft.
    revoked_at timestamptz,
    CONSTRAINT refresh_tokens_hash_unique UNIQUE (token_hash),
    CONSTRAINT refresh_tokens_hash_sha256 CHECK (octet_length(token_hash) = 32),
    CONSTRAINT refresh_tokens_expire_after_creation CHECK (expires_at > created_at)
);

CREATE INDEX refresh_tokens_family_idx ON refresh_tokens (family_id);
CREATE INDEX refresh_tokens_user_idx ON refresh_tokens (user_id);
