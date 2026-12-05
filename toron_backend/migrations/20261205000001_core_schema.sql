-- Core entities of doc/DATA_MODEL.md: users, tasks and contributions.

CREATE TYPE task_status AS ENUM ('backlog', 'todo', 'doing', 'done');

CREATE TABLE users (
    id uuid PRIMARY KEY,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    CONSTRAINT users_updated_after_created CHECK (updated_at >= created_at)
);

CREATE TABLE tasks (
    id uuid PRIMARY KEY,
    owner_id uuid NOT NULL REFERENCES users (id),
    title text NOT NULL,
    description text NOT NULL DEFAULT '',
    status task_status NOT NULL DEFAULT 'backlog',
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    deleted_at timestamptz,
    CONSTRAINT tasks_title_length CHECK (char_length(title) BETWEEN 1 AND 200),
    CONSTRAINT tasks_description_length CHECK (char_length(description) <= 5000),
    CONSTRAINT tasks_updated_after_created CHECK (updated_at >= created_at),
    -- Lets contributions reference (task, owner) so both always share the same owner.
    CONSTRAINT tasks_id_owner_unique UNIQUE (id, owner_id)
);

CREATE INDEX tasks_owner_id_idx ON tasks (owner_id);

CREATE TABLE contributions (
    id uuid PRIMARY KEY,
    task_id uuid NOT NULL,
    owner_id uuid NOT NULL REFERENCES users (id),
    content text NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    deleted_at timestamptz,
    CONSTRAINT contributions_task_same_owner
        FOREIGN KEY (task_id, owner_id) REFERENCES tasks (id, owner_id),
    CONSTRAINT contributions_content_length CHECK (char_length(content) BETWEEN 1 AND 5000),
    CONSTRAINT contributions_updated_after_created CHECK (updated_at >= created_at)
);

CREATE INDEX contributions_task_id_created_at_idx ON contributions (task_id, created_at);
CREATE INDEX contributions_owner_id_idx ON contributions (owner_id);
