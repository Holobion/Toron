#!/bin/sh
# Creates the PostgreSQL role PowerSync replicates with (see doc/BACKEND.md, "Replication").
# Run by the postgres image on the first start of an empty data volume; safe to run again.
set -eu

: "${POWERSYNC_DB_USER:?POWERSYNC_DB_USER must be set}"
: "${POWERSYNC_DB_PASSWORD:?POWERSYNC_DB_PASSWORD must be set}"
# Same defaults as the postgres image entrypoint
POSTGRES_USER="${POSTGRES_USER:-postgres}"
POSTGRES_DB="${POSTGRES_DB:-$POSTGRES_USER}"

psql --no-psqlrc -v ON_ERROR_STOP=1 \
    --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" \
    -v role_name="$POWERSYNC_DB_USER" \
    -v role_password="$POWERSYNC_DB_PASSWORD" \
    -v table_owner="$POSTGRES_USER" \
    -v database_name="$POSTGRES_DB" <<'SQL'
-- Replication role as recommended by the PowerSync source database setup guide:
-- may stream the WAL and read the public tables (bypassing row-level security), nothing else.
SELECT format('CREATE ROLE %I WITH LOGIN REPLICATION BYPASSRLS', :'role_name')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'role_name') \gexec

SELECT format('ALTER ROLE %I WITH LOGIN REPLICATION BYPASSRLS PASSWORD %L', :'role_name', :'role_password') \gexec

SELECT format('GRANT CONNECT ON DATABASE %I TO %I', :'database_name', :'role_name') \gexec
SELECT format('GRANT USAGE ON SCHEMA public TO %I', :'role_name') \gexec
SELECT format('GRANT SELECT ON ALL TABLES IN SCHEMA public TO %I', :'role_name') \gexec

-- Tables created later by the backend migrations are readable too.
SELECT format(
    'ALTER DEFAULT PRIVILEGES FOR ROLE %I IN SCHEMA public GRANT SELECT ON TABLES TO %I',
    :'table_owner', :'role_name'
) \gexec
SQL
