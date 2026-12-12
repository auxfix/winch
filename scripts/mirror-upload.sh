#!/usr/bin/env bash
# Uploads release artifacts to the optional S3 mirror and checks the public
# URLs (assignment S3-1..S3-5). Generic S3: any endpoint the AWS CLI speaks.
#
# Secrets (same names in both repos):
#   MIRROR_S3_ENDPOINT, MIRROR_S3_BUCKET, MIRROR_S3_ACCESS_KEY_ID,
#   MIRROR_S3_SECRET_ACCESS_KEY, MIRROR_PUBLIC_BASE_URL.
#
# Usage:
#   mirror-upload.sh artifacts <dist-dir> <tag>
#       uploads every file of dist/ to s3://<bucket>/releases/<tag>/ with
#       `Cache-Control: immutable`, then HEAD/GET-checks each public URL and
#       prints one `name<TAB>url<TAB>ok|fail` row per file on stdout
#       (log lines go to stderr). A mirror link enters the release manifest
#       only from an `ok` row (S3-4) — ci-release.sh runs this BEFORE the
#       manifest is built.
#   mirror-upload.sh manifests <json-dir>
#       uploads latest.json / releases.json to the bucket root (the manifest
#       only exists after the release is published) and checks them.
#
# Without the secrets nothing runs and nothing fails: ONE log line, exit 0.
# Verified against stub aws/curl only (scripts/test-mirror.sh) — the repo has
# no S3 account; this is stub-verified, not proven against Selectel.
set -euo pipefail

log() { echo "mirror-upload: $*" >&2; }

mode="${1:-}"
if [ "$mode" != "artifacts" ] && [ "$mode" != "manifests" ]; then
  log "usage: mirror-upload.sh artifacts <dist-dir> <tag> | manifests <json-dir>"
  exit 2
fi

if [ -z "${MIRROR_S3_ENDPOINT:-}" ] || [ -z "${MIRROR_S3_BUCKET:-}" ]; then
  log "MIRROR_S3_ENDPOINT/MIRROR_S3_BUCKET not set — mirror disabled, skipping"
  exit 0
fi

if ! command -v aws >/dev/null 2>&1; then
  log "aws CLI not found — skipping"
  exit 0
fi

# Standard AWS credential names, so the AWS CLI picks them up.
export AWS_ACCESS_KEY_ID="${AWS_ACCESS_KEY_ID:-${MIRROR_S3_ACCESS_KEY_ID:-}}"
export AWS_SECRET_ACCESS_KEY="${AWS_SECRET_ACCESS_KEY:-${MIRROR_S3_SECRET_ACCESS_KEY:-}}"
if [ -z "$AWS_ACCESS_KEY_ID" ] || [ -z "$AWS_SECRET_ACCESS_KEY" ]; then
  log "S3 credentials not set — skipping"
  exit 0
fi

public_base="${MIRROR_PUBLIC_BASE_URL%/}"

# HEAD, then GET fallback (some CDNs answer 405 to HEAD). 2xx/3xx answers.
check_url() {
  code=$(curl -sS -o /dev/null -w '%{http_code}' --max-time 30 -I "$1" 2> /dev/null || echo 000)
  case "$code" in 2*|3*) return 0 ;; esac
  code=$(curl -sS -o /dev/null -w '%{http_code}' --max-time 30 "$1" 2> /dev/null || echo 000)
  case "$code" in 2*|3*) return 0 ;; esac
  return 1
}

if [ "$mode" = "artifacts" ]; then
  dist="${2:?dist dir required}"
  tag="${3:?tag required}"
  [ -d "$dist" ] || { log "dist dir '$dist' missing"; exit 1; }
  dest="s3://${MIRROR_S3_BUCKET}/releases/${tag}/"
  log "uploading $dist/* to $dest (endpoint $MIRROR_S3_ENDPOINT)"
  # installers + SHA256SUMS, immutable: a tag's bytes never change
  for f in "$dist"/*.AppImage "$dist"/*.deb "$dist"/*-setup.exe "$dist"/*.dmg "$dist"/SHA256SUMS; do
    [ -f "$f" ] || continue
    name=$(basename "$f")
    aws s3 cp "$f" "$dest$name" \
      --endpoint-url "$MIRROR_S3_ENDPOINT" \
      --cache-control "public, max-age=31536000, immutable"
    url="$public_base/releases/$tag/$name"
    if [ -n "$public_base" ] && check_url "$url"; then
      printf '%s\t%s\tok\n' "$name" "$url"
    else
      printf '%s\t%s\tfail\n' "$name" "$url"
      log "public URL did not answer: $url"
    fi
  done
  exit 0
fi

json_dir="${2:?json dir required}"
[ -d "$json_dir" ] || { log "json dir '$json_dir' missing"; exit 1; }
dest="s3://${MIRROR_S3_BUCKET}/"
log "uploading manifest(s) from $json_dir to $dest (endpoint $MIRROR_S3_ENDPOINT)"
status=0
for f in "$json_dir"/latest.json "$json_dir"/releases.json; do
  [ -f "$f" ] || continue
  name=$(basename "$f")
  aws s3 cp "$f" "$dest$name" \
    --endpoint-url "$MIRROR_S3_ENDPOINT" \
    --cache-control "public, max-age=300, must-revalidate"
  if [ -n "$public_base" ]; then
    if check_url "$public_base/$name"; then
      log "public URL answered: $public_base/$name"
    else
      log "warning: manifest URL did not answer: $public_base/$name"
    fi
  fi
done
exit "$status"
