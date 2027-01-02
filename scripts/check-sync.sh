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

# Signs up a new account and prints its user id and access token, separated by a space.
new_account() {
    local email="check-sync-$1-$run_id@example.org"
    local body
    body="$(printf '{"email":"%s","password":"%s"}' "$email" "$password")"
    curl -fsS -o /dev/null -H 'content-type: application/json' -d "$body" "$backend/api/auth/register"
    curl -fsS -H 'content-type: application/json' -d "$body" "$backend/api/auth/login" |
        python3 -c 'import json, sys; session = json.load(sys.stdin); print(session["user_id"], session["access_token"])'
}

# Prints the id of the daily plan of user $1 for day $2 (see doc/DATA_MODEL.md#dailyplan).
daily_plan_id() {
    python3 -c 'import sys, uuid; print(uuid.uuid5(uuid.UUID(sys.argv[1]), "daily-plan:" + sys.argv[2]))' "$1" "$2"
}

# Prints the id of the reminder of user $1 to plan the next day, due at $2 (see
# doc/DATA_MODEL.md#reminder).
planning_reminder_id() {
    python3 -c 'import sys, uuid; print(uuid.uuid5(uuid.UUID(sys.argv[1]), "reminder:planning@" + sys.argv[2]))' "$1" "$2"
}

# Prints the first seconds of the sync stream of the user owning token $1.
read_sync_stream() {
    # The stream never ends on its own: curl stops after the timeout (exit code 28).
    curl -s -N --max-time 4 -X POST \
        -H "Authorization: Token $1" -H 'content-type: application/json' \
        -d '{"raw_data":true}' "$powersync/sync/stream" || [ $? -eq 28 ]
}

read -r owner_id owner_token <<<"$(new_account owner)"
read -r _ other_token <<<"$(new_account other)"
task_id="$(python3 -c 'import uuid; print(uuid.uuid4())')"
title="Replicated task $run_id"

curl -fsS -o /dev/null -X PUT \
    -H "authorization: Bearer $owner_token" -H 'content-type: application/json' \
    -d "$(printf '{"title":"%s","status":"todo","schedule":"at:2027-01-02T14:00","priority":"p1","to_deepen_since":"2026-02-03T04:05:06Z","created_at":"2026-01-31T09:30:00Z","updated_at":"2026-01-31T09:30:00Z"}' "$title")" \
    "$backend/api/tasks/$task_id"

plan_day="2027-01-02"
plan_id="$(daily_plan_id "$owner_id" "$plan_day")"
curl -fsS -o /dev/null -X PUT \
    -H "authorization: Bearer $owner_token" -H 'content-type: application/json' \
    -d "$(printf '{"day":"%s","top_task_id":"%s","completed_at":"2027-01-01T19:05:00Z","created_at":"2027-01-01T19:00:00Z","updated_at":"2027-01-01T19:00:00Z"}' "$plan_day" "$task_id")" \
    "$backend/api/daily-plans/$plan_id"

reminder_due="2027-01-01T18:00"
reminder_id="$(planning_reminder_id "$owner_id" "$reminder_due")"
curl -fsS -o /dev/null -X PUT \
    -H "authorization: Bearer $owner_token" -H 'content-type: application/json' \
    -d "$(printf '{"due_at":"%s","shown_at":"%s"}' "$reminder_due" "$(date -u +%Y-%m-%dT%H:%M:%SZ)")" \
    "$backend/api/reminders/$reminder_id"

for attempt in 1 2 3 4 5; do
    owner_stream="$(read_sync_stream "$owner_token")"
    if grep -q "$title" <<<"$owner_stream" && grep -q "$plan_id" <<<"$owner_stream" \
        && grep -q "$reminder_id" <<<"$owner_stream"; then
        grep -q 'at:2027-01-02T14:00' <<<"$owner_stream" || fail "the task arrived without its schedule"
        grep -q 'priority[^,]*p1' <<<"$owner_stream" || fail "the task arrived without its priority"
        grep -q '2026-02-03T04:05:06' <<<"$owner_stream" || fail "the task arrived without its mark to deepen"
        echo "check-sync: the owner receives the task, the daily plan and the reminder"
        break
    fi
    [ "$attempt" -lt 5 ] || fail "the owner never received the task $task_id, the daily plan $plan_id and the reminder $reminder_id"
    sleep 2
done

other_stream="$(read_sync_stream "$other_token")"
if grep -q -e "$task_id" -e "$plan_id" -e "$reminder_id" <<<"$other_stream"; then
    fail "another user received the task $task_id, the daily plan $plan_id or the reminder $reminder_id"
fi
echo "check-sync: another user does not receive them"

status="$(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'content-type: application/json' -d '{}' "$powersync/sync/stream")"
[ "$status" = "401" ] || fail "a sync stream without a token answered $status instead of 401"
echo "check-sync: a sync stream without a token is refused"
