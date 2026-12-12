#!/usr/bin/env bash
# Purges the CDN cache in front of the optional mirror after a release is
# published (S3-3 purge, S3-6). Follows the shape the landing repo's
# scripts/mirror-purge.sh verified against the Selectel API docs:
#
# Requires MIRROR_CDN_AUTH_JSON:
#   {"token": "<project-scoped IAM token>", "endpoint": "https://api.selectel.ru",
#    "domain": "<cdn or cname domain>", "authHeader": "optional override"}
#
# The purge call is POST {endpoint}/cdn/v3/cache/tasks with
#   {"action":"delete","action_type":"single","domain":"...","paths":["/..."]}
# The exact auth header for project-scoped IAM tokens could not be re-confirmed
# from the provider docs in this iteration; it defaults to
# "Authorization: Bearer <token>" and is overridable through `authHeader` —
# the generic shape, stated as such. Stub-verified only (scripts/test-mirror.sh).
#
# Usage: mirror-purge.sh <tag> <dist-dir> <json-dir>
# Without the secret nothing runs and nothing fails: ONE log line, exit 0.
set -euo pipefail

log() { echo "mirror-purge: $*" >&2; }

if [ -z "${MIRROR_CDN_AUTH_JSON:-}" ]; then
  log "MIRROR_CDN_AUTH_JSON not set — CDN purge disabled, skipping"
  exit 0
fi

if ! command -v python3 >/dev/null 2>&1 || ! command -v curl >/dev/null 2>&1; then
  log "python3/curl not found — skipping"
  exit 0
fi

tag="${1:?tag required}"
dist="${2:?dist dir required}"
json_dir="${3:?json dir required}"
AUTH_JSON="$MIRROR_CDN_AUTH_JSON"

TOKEN="$(printf '%s' "$AUTH_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["token"])')"
ENDPOINT="$(printf '%s' "$AUTH_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("endpoint", "https://api.selectel.ru").rstrip("/"))')"
DOMAIN="$(printf '%s' "$AUTH_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["domain"])')"
AUTH_HEADER="$(printf '%s' "$AUTH_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("authHeader", "Authorization"))')"

# The paths a release just changed: its artifacts under releases/<tag>/ and
# the two manifests at the bucket root.
PATHS=$(
  {
    for f in "$dist"/*.AppImage "$dist"/*.deb "$dist"/*-setup.exe "$dist"/*.dmg "$dist"/SHA256SUMS; do
      [ -f "$f" ] && echo "/releases/$tag/$(basename "$f")"
    done
    [ -f "$json_dir/latest.json" ] && echo "/latest.json"
    [ -f "$json_dir/releases.json" ] && echo "/releases.json"
  } | python3 -c 'import json,sys; print(json.dumps([l.rstrip() for l in sys.stdin if l.strip()]))'
)
BODY="$(printf '%s' "$PATHS" | python3 -c 'import json,sys; print(json.dumps({"action":"delete","action_type":"single","domain":sys.argv[1],"paths":json.loads(sys.stdin.read())}))' "$DOMAIN")"

COUNT="$(printf '%s' "$BODY" | python3 -c 'import json,sys; print(len(json.load(sys.stdin)["paths"]))')"
if [ "$COUNT" -eq 0 ]; then
  log "nothing to purge (no release files found)"
  exit 0
fi

log "purging $COUNT path(s) on domain $DOMAIN via $ENDPOINT"
set +e
RESPONSE="$(curl -sS --max-time 60 -X POST "$ENDPOINT/cdn/v3/cache/tasks" \
  -H "$AUTH_HEADER: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  -d "$BODY")"
STATUS=$?
set -e

if [ $STATUS -ne 0 ]; then
  log "purge request failed (curl exit $STATUS)"
  exit 1
fi

printf '%s' "$RESPONSE" | python3 -c 'import json,sys; d=json.load(sys.stdin); assert d.get("task_id"), "no task_id in response"' \
  || { log "purge rejected by the API: $RESPONSE"; exit 1; }
log "purge task accepted"
