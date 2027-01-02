-- Since when a task or an idea is marked "to deepen" (doc/DATA_MODEL.md#marking-a-task-to-deepen).
-- Tasks that already exist are not.

ALTER TABLE tasks
    ADD COLUMN to_deepen_since timestamptz;
