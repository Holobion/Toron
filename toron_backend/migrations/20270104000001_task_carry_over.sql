-- The day a task was first planned for, once it was carried over to a later one
-- (doc/DATA_MODEL.md#carrying-a-task-over). Tasks that already exist were not.

ALTER TABLE tasks
    ADD COLUMN carried_from date;
