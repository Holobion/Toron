-- When the user gave a task up (doc/DATA_MODEL.md#task). The status is kept, so that resuming
-- the task brings it back as it was. Tasks that already exist are not abandoned.

ALTER TABLE tasks
    ADD COLUMN abandoned_at timestamptz;
