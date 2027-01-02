-- How important a task is, from `p1` (most) to `p5` (least), see doc/DATA_MODEL.md#taskpriority.
-- Tasks that already exist get `p3`, the middle.

CREATE TYPE task_priority AS ENUM ('p1', 'p2', 'p3', 'p4', 'p5');

ALTER TABLE tasks
    ADD COLUMN priority task_priority NOT NULL DEFAULT 'p3';
