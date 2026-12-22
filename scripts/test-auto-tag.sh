#!/usr/bin/env bash
# Stub-verified run of scripts/auto-tag.sh (REL-CADENCE-01): exercises the
# automatic tag against stub `git`/`gh` binaries in a throwaway fixture tree
# that carries the five version manifests. No network, no tags created, no
# workflows dispatched.
#
# Covers: dry-run default (plan only, no mutation), apply (annotated tag with
# the brand name, push, dispatch of ci.yml on the tag), an existing tag (no
# op), disagreeing manifests (fail before any mutation), HEAD != GITHUB_SHA
# (fail), a failing ls-remote (fail), a transient dispatch failure (retried)
# and a persistent one (fails loudly after the tag was pushed).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
stub_bin="$work/bin"
log="$work/calls.log"
fixture="$work/repo"
head_sha="1111111111111111111111111111111111111111"

mkdir -p "$stub_bin" "$fixture/scripts" "$fixture/src-tauri" "$fixture/brand"
cp "$root/scripts/auto-tag.sh" "$fixture/scripts/auto-tag.sh"

cat > "$stub_bin/git" << 'EOF'
#!/usr/bin/env bash
echo "git $*" >> "$STUB_LOG"
args=("$@")
i=0
while [ "${args[$i]:-}" = "-c" ]; do i=$((i + 2)); done
cmd="${args[$i]:-}"
case "$cmd" in
  rev-parse) echo "$STUB_HEAD" ;;
  ls-remote)
    if [ "${STUB_LS_REMOTE_FAIL:-0}" = "1" ]; then exit 128; fi
    if [ -n "${STUB_EXISTING_TAG:-}" ]; then
      printf 'deadbeef\trefs/tags/%s\n' "$STUB_EXISTING_TAG"
    fi ;;
  log) echo "feat: stub commit" ;;
  tag | push) : ;;
esac
EOF
cat > "$stub_bin/gh" << 'EOF'
#!/usr/bin/env bash
echo "gh $*" >> "$STUB_LOG"
if [ -n "${STUB_GH_FAIL_FILE:-}" ] && [ -f "$STUB_GH_FAIL_FILE" ]; then
  n=$(cat "$STUB_GH_FAIL_FILE")
  if [ "$n" = "always" ] || [ "$n" -gt 0 ] 2> /dev/null; then
    if [ "$n" != "always" ]; then echo $((n - 1)) > "$STUB_GH_FAIL_FILE"; fi
    exit 1
  fi
fi
EOF
chmod +x "$stub_bin/git" "$stub_bin/gh"

export PATH="$stub_bin:$PATH"
export STUB_LOG="$log"
export STUB_HEAD="$head_sha"

make_manifests() { # <version>
  printf '{"name":"winch","version":"%s"}\n' "$1" > "$fixture/package.json"
  printf '{"name":"winch","version":"%s","lockfileVersion":3,"packages":{"":{"name":"winch","version":"%s"}}}\n' "$1" "$1" > "$fixture/package-lock.json"
  printf '{"productName":"Winch","version":"%s"}\n' "$1" > "$fixture/src-tauri/tauri.conf.json"
  printf '[package]\nname = "winch"\nversion = "%s"\n' "$1" > "$fixture/src-tauri/Cargo.toml"
  printf '[[package]]\nname = "winch"\nversion = "%s"\n' "$1" > "$fixture/src-tauri/Cargo.lock"
  printf '{"name":"Winch"}\n' > "$fixture/brand/brand.json"
}

fail_count=0
check() { # check <name> <shell condition>
  if eval "$2"; then echo "ok   - $1"; else echo "FAIL - $1"; fail_count=$((fail_count + 1)); fi
}
run_script() { # run_script <env assignments...>
  # isolate from the CI environment: GITHUB_SHA is set on a runner and would
  # make the HEAD check fail the cases that pass their own value (case 6)
  : > "$log"
  set +e
  out=$(cd "$fixture" && env -u GITHUB_SHA -u GITHUB_REF -u GH_TOKEN "$@" bash scripts/auto-tag.sh 2>&1)
  rc=$?
  set -e
}

# 1. dry-run by default: logs the plan, touches nothing -----------------------
make_manifests 9.9.9
run_script AUTO_TAG_APPLY=0 STUB_EXISTING_TAG=
check "dry-run succeeds" '[ "$rc" -eq 0 ]'
check "dry-run logs the plan" 'printf "%s" "$out" | grep -q "AUTO-TAG plan: create annotated tag v9.9.9 on $head_sha (feat: stub commit) and dispatch ci.yml on v9.9.9"'
check "dry-run says nothing was done" 'printf "%s" "$out" | grep -q "AUTO-TAG dry-run: nothing done"'
check "dry-run does not tag, push or dispatch" '! grep -Eq "^git .*( tag | push )|^gh " "$log"'

# 2. apply: annotated tag with the brand name, push, dispatch ----------------
run_script AUTO_TAG_APPLY=1 STUB_EXISTING_TAG=
check "apply succeeds" '[ "$rc" -eq 0 ]'
check "apply creates the annotated tag on the commit" \
  'grep -qF "git -c user.name=github-actions[bot] -c user.email=41898282+github-actions[bot]@users.noreply.github.com tag -a v9.9.9 -m Winch v9.9.9 $head_sha" "$log"'
check "apply pushes the tag ref" 'grep -qF "git push origin refs/tags/v9.9.9" "$log"'
check "apply dispatches ci.yml on the tag" 'grep -qF "gh workflow run ci.yml --ref v9.9.9" "$log"'
check "the plan is logged before the action" \
  'printf "%s\n" "$out" | awk "/AUTO-TAG plan:/{p=NR} /AUTO-TAG: created v9.9.9/{c=NR} END{exit !(p && c && p < c)}"'

# 3. an existing tag: no-op even in apply mode --------------------------------
run_script AUTO_TAG_APPLY=1 STUB_EXISTING_TAG=v9.9.9
check "existing tag exits 0" '[ "$rc" -eq 0 ]'
check "existing tag logs nothing to do" 'printf "%s" "$out" | grep -q "AUTO-TAG: v9.9.9 already exists"'
check "existing tag does not tag, push or dispatch" '! grep -Eq "^git .*( tag | push )|^gh " "$log"'

# 4. disagreeing manifests fail before any mutation ---------------------------
make_manifests 9.9.9
printf '{"name":"winch","version":"9.9.8"}\n' > "$fixture/package.json"
run_script AUTO_TAG_APPLY=1 STUB_EXISTING_TAG=
check "mismatched manifests fail" '[ "$rc" -ne 0 ]'
check "mismatched manifests name the disagreement" 'printf "%s" "$out" | grep -q "AUTO-TAG FAIL" && printf "%s" "$out" | grep -q "versions disagree"'
check "mismatched manifests do not tag, push or dispatch" '! grep -Eq "^git .*( tag | push )|^gh " "$log"'

# 5. a lockfile packages[\"\"].version mismatch is caught too -----------------
make_manifests 9.9.9
printf '{"name":"winch","version":"9.9.9","lockfileVersion":3,"packages":{"":{"name":"winch","version":"9.9.0"}}}\n' > "$fixture/package-lock.json"
run_script AUTO_TAG_APPLY=1 STUB_EXISTING_TAG=
check "lockfile root-package mismatch fails" '[ "$rc" -ne 0 ] && printf "%s" "$out" | grep -q "versions disagree"'

# 6. HEAD != GITHUB_SHA fails --------------------------------------------------
make_manifests 9.9.9
run_script AUTO_TAG_APPLY=1 GITHUB_SHA=2222222222222222222222222222222222222222 STUB_EXISTING_TAG=
check "HEAD != GITHUB_SHA fails" '[ "$rc" -ne 0 ] && printf "%s" "$out" | grep -q "AUTO-TAG FAIL"'
check "HEAD mismatch does not tag, push or dispatch" '! grep -Eq "^git .*( tag | push )|^gh " "$log"'

# 7. a failing ls-remote fails instead of assuming no tag ----------------------
run_script AUTO_TAG_APPLY=1 STUB_LS_REMOTE_FAIL=1 STUB_EXISTING_TAG=
check "failed ls-remote fails" '[ "$rc" -ne 0 ] && printf "%s" "$out" | grep -q "git ls-remote failed"'
check "failed ls-remote does not tag, push or dispatch" '! grep -Eq "^git .*( tag | push )|^gh " "$log"'

# 8. a transient dispatch failure is retried ----------------------------------
make_manifests 9.9.9
printf 2 > "$work/ghfail"
run_script AUTO_TAG_APPLY=1 AUTO_TAG_RETRY_DELAY=0 STUB_EXISTING_TAG= STUB_GH_FAIL_FILE="$work/ghfail"
check "transient dispatch failure is retried" '[ "$rc" -eq 0 ] && printf "%s" "$out" | grep -q "AUTO-TAG: created v9.9.9 on $head_sha and dispatched the tag run"'
check "the retry logs the failed attempt" 'printf "%s" "$out" | grep -q "AUTO-TAG: dispatch attempt 1 failed"'
check "the dispatch was attempted three times" '[ "$(grep -c "^gh workflow run ci.yml --ref v9.9.9$" "$log")" -eq 3 ]'

# 9. a persistent dispatch failure fails loudly after the tag was pushed -------
printf always > "$work/ghfail"
run_script AUTO_TAG_APPLY=1 AUTO_TAG_RETRY_DELAY=0 STUB_EXISTING_TAG= STUB_GH_FAIL_FILE="$work/ghfail"
check "persistent dispatch failure fails" '[ "$rc" -ne 0 ] && printf "%s" "$out" | grep -q "AUTO-TAG FAIL — tag v9.9.9 was pushed but dispatching ci.yml on it failed"'
check "the tag was pushed before the dispatch gave up" 'grep -qF "git push origin refs/tags/v9.9.9" "$log"'
rm -f "$work/ghfail"

if [ "$fail_count" -gt 0 ]; then
  echo "test-auto-tag: $fail_count check(s) FAILED"
  exit 1
fi
echo "test-auto-tag: OK — all checks passed"
