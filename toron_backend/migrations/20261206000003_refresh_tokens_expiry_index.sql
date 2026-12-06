-- Lets the cleanup of expired refresh tokens (run at each sign-in) find them without scanning the table.

CREATE INDEX refresh_tokens_expires_at_idx ON refresh_tokens (expires_at);
