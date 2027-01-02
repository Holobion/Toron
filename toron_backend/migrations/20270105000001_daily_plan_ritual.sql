-- What the daily ritual settles for a day besides sorting captures: the most important task, and
-- that the planning is finished (doc/DATA_MODEL.md#dailyplan).

ALTER TABLE daily_plans
    ADD COLUMN top_task_id uuid,
    ADD COLUMN completed_at timestamptz,
    ADD CONSTRAINT daily_plans_top_task_of_owner
        FOREIGN KEY (top_task_id, owner_id) REFERENCES tasks (id, owner_id);
