-- The reminders already shown to a user (doc/DATA_MODEL.md#reminder), so that their other devices
-- do not show them again. The id is derived from the owner, the task and the moment.

CREATE TABLE reminders (
    id uuid PRIMARY KEY,
    owner_id uuid NOT NULL REFERENCES users (id),
    -- NULL for the reminder to plan the next day.
    task_id uuid,
    -- A local date and time, without a time zone, like tasks.schedule.
    due_at text NOT NULL,
    shown_at timestamptz NOT NULL,
    CONSTRAINT reminders_task_of_owner
        FOREIGN KEY (task_id, owner_id) REFERENCES tasks (id, owner_id),
    CONSTRAINT reminders_due_at_valid CHECK (
        CASE
            WHEN due_at ~ '^(19[7-9][0-9]|[2-9][0-9]{3})-[0-9]{2}-[0-9]{2}T([01][0-9]|2[0-3]):[0-5][0-9]$' THEN
                due_at::timestamp IS NOT NULL
            ELSE
                false
        END
    )
);

CREATE INDEX reminders_owner_shown_idx ON reminders (owner_id, shown_at);

ALTER PUBLICATION powersync ADD TABLE reminders;
