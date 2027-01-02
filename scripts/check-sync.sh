#!/usr/bin/env bash
# Checks that a running Toron stack replicates through PowerSync, user by user
# (see doc/DEVOPS.md#powersync). Needs curl and python3.
#
# Usage: scripts/check-sync.sh [backend URL] [PowerSync URL]
# Defaults: http://localhost:3000 and http://localhost:8080 (the published Compose ports).
set -euo pipefail

backend="${1:-http://localhost:3000}"
powersync="${2:-http://localhost:8080}"
password="correct horse battery staple"
run_id="$(date +%s)-$$"

fail() {
    echo "check-sync: $*" >&2
    exit 1
}

json_field() {
    python3 -c 'import json, sys; print(json.load(sys.stdin)[sys.argv[1]])' "$1"
}

# Signs up a new account and prints its access token.
new_account_token() {
    local email="check-sync-$1-$run_id@example.org"
    local body
    body="$(printf '{"email":"%s","password":"%s"}' "$email" "$password")"
    curl -fsS -o /dev/null -H 'content-type: application/json' -d "$body" "$backend/api/auth/register"
    curl -fsS -H 'content-type: application/json' -d "$body" "$backend/api/auth/login" | json_field access_token
}

# Prints the first seconds of the sync stream of the user owning token $1.
read_sync_stream() {
    # The stream never ends on its own: curl stops after the timeout (exit code 28).
    curl -s -N --max-time 4 -X POST \
        -H "Authorization: Token $1" -H 'content-type: application/json' \
        -d '{"raw_data":true}' "$powersync/sync/stream" || [ $? -eq 28 ]
}

owner_token="$(new_account_token owner)"
other_token="$(new_account_token other)"
task_id="$(python3 -c 'import uuid; print(uuid.uuid4())')"
title="Replicated task $run_id"

curl -fsS -o /dev/null -X PUT \
    -H "authorization: Bearer $owner_token" -H 'content-type: application/json' \
    -d "$(printf '{"title":"%s","status":"todo","schedule":"at:2027-01-02T14:00","priority":"p1","created_at":"2026-01-31T09:30:00Z","updated_at":"2026-01-31T09:30:00Z"}' "$title")" \
    "$backend/api/tasks/$task_id"

for attempt in 1 2 3 4 5; do
    owner_stream="$(read_sync_stream "$owner_token")"
    if grep -q "$title" <<<"$owner_stream"; then
        grep -q 'at:2027-01-02T14:00' <<<"$owner_stream" || fail "the task arrived without its schedule"
        grep -q 'priority[^,]*p1' <<<"$owner_stream" || fail "the task arrived without its priority"
        echo "check-sync: the owner receives the task"
        break
    fi
    [ "$attempt" -lt 5 ] || fail "the owner never received the task $task_id"
    sleep 2
done

other_stream="$(read_sync_stream "$other_token")"
if grep -q "$task_id" <<<"$other_stream"; then
    fail "another user received the task $task_id"
fi
echo "check-sync: another user does not receive it"

status="$(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'content-type: application/json' -d '{}' "$powersync/sync/stream")"
[ "$status" = "401" ] || fail "a sync stream without a token answered $status instead of 401"
echo "check-sync: a sync stream without a token is refused"
