#!/usr/bin/env bash
# Stub-verified run of the optional mirror scripts (S3-5): exercises
# mirror-upload.sh and mirror-purge.sh against stub `aws`/`curl` binaries
# that record every call. No network, no cloud resources, no secrets.
#
# Covers: the skip path (no secrets -> one line, exit 0, no aws call), the
# artifact upload + public-URL check table, the manifest upload to the
# bucket root, the CDN purge call — and the not-answering URL case (a
# `fail` row that must NOT become a manifest mirror link, S3-4).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
stub_bin="$work/bin"
log="$work/calls.log"
dist="$work/dist"
dist2="$work/dist2"
json="$work/json"
mkdir -p "$stub_bin" "$dist" "$dist2" "$json"

# stub aws: record and succeed
cat > "$stub_bin/aws" << 'EOF'
#!/usr/bin/env bash
echo "aws $*" >> "$AWS_CALL_LOG"
exit 0
EOF

# stub curl: record; answer 200, 404 for the URL in $FAIL_URL, and a purge
# task body for -X POST. Real curl consumes a value after -o/-w/--max-time/
# -H/-X/-d; the URL is the remaining bare argument.
cat > "$stub_bin/curl" << 'EOF'
#!/usr/bin/env bash
echo "curl $*" >> "$AWS_CALL_LOG"
case "$*" in *"-X POST"*) printf '{"task_id":"stub-task-1"}'; exit 0 ;; esac
url=""
skip=0
for a in "$@"; do
  if [ "$skip" = 1 ]; then skip=0; continue; fi
  case "$a" in
    -o | -w | --max-time | -H | -d) skip=1 ;;
    -sS | -I | -s | -S) ;;
    *) url="$a" ;;
  esac
done
if [ -n "${FAIL_URL:-}" ] && [ "$url" = "$FAIL_URL" ]; then printf '404'; else printf '200'; fi
EOF

chmod +x "$stub_bin/aws" "$stub_bin/curl"

export AWS_CALL_LOG="$log"
fail_count=0
check() { # check <name> <shell condition>
  if eval "$2"; then echo "ok   - $1"; else echo "FAIL - $1"; fail_count=$((fail_count + 1)); fi
}

make_fixtures() {
  printf 'deb bytes here' > "$dist/Winch_0.1.0_amd64.deb"
  printf 'appimage bytes here' > "$dist/Winch_0.1.0_x64.AppImage"
  printf 'exe bytes here' > "$dist/Winch_0.1.0_x64-setup.exe"
  printf 'dmg bytes here' > "$dist/Winch_0.1.0.dmg"
  printf 'a-sums-file\n' > "$dist/SHA256SUMS"
  printf '{"schema":1}\n' > "$json/latest.json"
  printf '{"schema":1}\n' > "$json/releases.json"
}
make_fixtures
printf 'old bytes' > "$dist2/Winch_0.1.0_amd64.deb"

# 1. no secrets: one log line, exit 0, nothing recorded ----------------------
out="$(bash "$root/scripts/mirror-upload.sh" artifacts "$dist" v0.1.0 2>&1)"
check "upload without secrets skips with one line" \
  '[ "$(printf "%s" "$out" | grep -c "mirror disabled, skipping")" -eq 1 ]'
out="$(bash "$root/scripts/mirror-purge.sh" v0.1.0 "$dist" "$json" 2>&1)"
check "purge without secrets skips with one line" \
  '[ "$(printf "%s" "$out" | grep -c "purge disabled, skipping")" -eq 1 ]'
check "stub aws never called without secrets" '! grep -q aws "$log" 2> /dev/null'

# 2. artifacts mode: uploads, immutable cache-control, ok table --------------
: > "$log"
export MIRROR_S3_ENDPOINT="https://s3.ru-1.storage.selcloud.ru"
export MIRROR_S3_BUCKET="winch-releases"
export MIRROR_S3_ACCESS_KEY_ID="stub-key"
export MIRROR_S3_SECRET_ACCESS_KEY="stub-secret"
export MIRROR_PUBLIC_BASE_URL="https://cdn.example.com"
export PATH="$stub_bin:$PATH"
table="$(bash "$root/scripts/mirror-upload.sh" artifacts "$dist" v0.1.0 2> /dev/null)"
check "every artifact + SHA256SUMS uploaded under releases/<tag>/" \
  '[ "$(grep -c "aws s3 cp .* s3://winch-releases/releases/v0.1.0/" "$log")" -eq 5 ]'
check "immutable Cache-Control on artifacts" \
  '[ "$(grep -c -- "--cache-control public, max-age=31536000, immutable" "$log")" -eq 5 ]'
check "endpoint flag passed" \
  '[ "$(grep -c -- "--endpoint-url https://s3.ru-1.storage.selcloud.ru" "$log")" -eq 5 ]'
check "table has 5 ok rows" '[ "$(printf "%s\n" "$table" | grep -c "ok$")" -eq 5 ]'
check "table columns are name<TAB>url<TAB>ok" \
  '[ "$(printf "%s\n" "$table" | grep -c "Winch_0.1.0_amd64.deb	https://cdn.example.com/releases/v0.1.0/Winch_0.1.0_amd64.deb	ok")" -eq 1 ]'

# 3. a URL that does not answer must produce a fail row (S3-4) ---------------
export FAIL_URL="https://cdn.example.com/releases/v0.1.0/Winch_0.1.0_amd64.deb"
table2="$(bash "$root/scripts/mirror-upload.sh" artifacts "$dist2" v0.1.0 2> /dev/null)"
unset FAIL_URL
check "dead URL yields a fail row" \
  '[ "$(printf "%s\n" "$table2" | grep -c "Winch_0.1.0_amd64.deb.*fail$")" -eq 1 ]'

# 4. manifests mode: bucket root, revalidate cache-control -------------------
: > "$log"
bash "$root/scripts/mirror-upload.sh" manifests "$json" 2> /dev/null
check "latest.json + releases.json uploaded to the bucket root" \
  '[ "$(grep -c "aws s3 cp .* s3://winch-releases/latest.json" "$log")" -eq 1 ] && [ "$(grep -c "aws s3 cp .* s3://winch-releases/releases.json" "$log")" -eq 1 ]'
check "manifest cache-control is must-revalidate, not immutable" \
  '[ "$(grep -c -- "--cache-control public, max-age=300, must-revalidate" "$log")" -eq 2 ]'

# 5. purge: POST to the CDN API with domain + release paths ------------------
: > "$log"
export MIRROR_CDN_AUTH_JSON='{"token":"stub-token","endpoint":"https://api.selectel.ru","domain":"cdn.example.com"}'
out="$(bash "$root/scripts/mirror-purge.sh" v0.1.0 "$dist" "$json" 2>&1)"
check "purge POSTs to the CDN cache/tasks endpoint" \
  '[ "$(grep -c "curl -sS --max-time 60 -X POST https://api.selectel.ru/cdn/v3/cache/tasks" "$log")" -eq 1 ]'
check "purge uses the configured auth header" \
  '[ "$(grep -c "Authorization: Bearer stub-token" "$log")" -eq 1 ]'
check "purge covers /releases/<tag>/ and /latest.json" \
  'grep -q "releases/v0.1.0/Winch_0.1.0_amd64.deb" "$log" && grep -q " -d {.*latest.json" "$log"'
check "purge reports the task accepted" 'printf "%s" "$out" | grep -q "purge task accepted"'

echo "test-mirror: $fail_count failure(s)"
[ "$fail_count" -eq 0 ]
