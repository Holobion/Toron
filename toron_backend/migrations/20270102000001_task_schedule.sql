-- When a task is to be done (doc/DATA_MODEL.md#taskschedule), in one text value so that a
-- schedule always changes as a whole. Dates and times are local (no time zone).
-- Tasks that already exist get `whenever`.

ALTER TABLE tasks
    ADD COLUMN schedule text NOT NULL DEFAULT 'whenever',
    -- The casts refuse dates that do not exist, such as 2027-02-30.
    ADD CONSTRAINT tasks_schedule_valid CHECK (
        CASE
            WHEN schedule = 'whenever' THEN
                true
            WHEN schedule ~ '^deadline:(19[7-9][0-9]|[2-9][0-9]{3})-[0-9]{2}-[0-9]{2}$' THEN
                substr(schedule, 10)::date IS NOT NULL
            WHEN schedule ~ '^at:(19[7-9][0-9]|[2-9][0-9]{3})-[0-9]{2}-[0-9]{2}T([01][0-9]|2[0-3]):[0-5][0-9]$' THEN
                substr(schedule, 4)::timestamp IS NOT NULL
            WHEN schedule ~ '^window:(19[7-9][0-9]|[2-9][0-9]{3})-[0-9]{2}-[0-9]{2}T([01][0-9]|2[0-3]):[0-5][0-9]/(19[7-9][0-9]|[2-9][0-9]{3})-[0-9]{2}-[0-9]{2}T([01][0-9]|2[0-3]):[0-5][0-9]$' THEN
                split_part(substr(schedule, 8), '/', 1)::timestamp
                    < split_part(substr(schedule, 8), '/', 2)::timestamp
            ELSE
                false
        END
    );
