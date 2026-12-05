-- Publication PowerSync replicates from (logical replication). It lists exactly the
-- synchronized tables; a migration that adds a synchronized table adds it here too.

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_publication WHERE pubname = 'powersync') THEN
        ALTER PUBLICATION powersync SET TABLE users, tasks, contributions;
    ELSE
        CREATE PUBLICATION powersync FOR TABLE users, tasks, contributions;
    END IF;
END
$$;
