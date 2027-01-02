-- When the user sorted a captured task (doc/DATA_MODEL.md#task). One date for the whole triage
-- missed the tasks captured offline before it and synchronized after it, so each task has its own.
-- Tasks that already exist are still to be sorted.

ALTER TABLE tasks
    ADD COLUMN triaged_at timestamptz;

ALTER TABLE daily_plans
    DROP COLUMN triaged_at;
