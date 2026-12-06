#!/bin/sh
# Creates the database PowerSync keeps its bucket storage in (see doc/DEVOPS.md#powersync).
# Run by the postgres image on the first start of an empty data volume; safe to run again.
set -eu

: "${POWERSYNC_STORAGE_DB:?POWERSYNC_STORAGE_DB must be set}"
POSTGRES_USER="${POSTGRES_USER:-postgres}"
POSTGRES_DB="${POSTGRES_DB:-$POSTGRES_USER}"

psql --no-psqlrc -v ON_ERROR_STOP=1 \
    --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" \
    -v storage_db="$POWERSYNC_STORAGE_DB" <<'SQL'
SELECT format('CREATE DATABASE %I', :'storage_db')
WHERE NOT EXISTS (SELECT 1 FROM pg_database WHERE datname = :'storage_db') \gexec
SQL
