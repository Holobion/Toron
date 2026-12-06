-- Sign-in credentials of a user (story 3.2). Server-only: this table is NOT in the
-- `powersync` publication, so password hashes are never replicated to PowerSync.

CREATE TABLE credentials (
    user_id uuid PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    -- Trimmed and lowercased by the backend; one account per address.
    email text NOT NULL,
    -- Argon2id hash in PHC string format.
    password_hash text NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    CONSTRAINT credentials_email_unique UNIQUE (email),
    CONSTRAINT credentials_email_normalized
        CHECK (email = lower(btrim(email)) AND char_length(email) BETWEEN 3 AND 254),
    CONSTRAINT credentials_password_hash_argon2 CHECK (password_hash LIKE '$argon2%'),
    CONSTRAINT credentials_updated_after_created CHECK (updated_at >= created_at)
);
