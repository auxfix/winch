#!/usr/bin/env bash
# Run one CI step with a saved log, a one-line job summary, and a failure
# tail for the CI report (published to the `ci-report` branch).
#
# Usage: ci-step.sh <name> <command> [args...]
set -uo pipefail

name="$1"
shift
# every job saves its step logs here; the "CI report" job publishes the
# directory to the `ci-report` branch, readable without a token
dir="${CI_REPORT_DIR:-${RUNNER_TEMP:-/tmp}/ci-report}"
dir="${dir//\\//}" # RUNNER_TEMP is "D:\a\_temp" on Windows; bash wants slashes
mkdir -p "$dir"
log="$dir/$name.log"

start=$(date +%s)
"$@" 2>&1 | tee "$log"
rc=${PIPESTATUS[0]}
secs=$(( $(date +%s) - start ))

if [ "$rc" -eq 0 ]; then
  echo "- ✅ $name — ok (${secs}s)" >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
  exit 0
fi

{
  echo "- ❌ $name — FAILED (exit $rc, ${secs}s)"
  echo
  echo '```'
  tail -n 40 "$log"
  echo '```'
} >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
{
  echo "### $name — FAILED (exit $rc)"
  echo
  echo '```'
  tail -n "${CI_STEP_TAIL:-200}" "$log"
  echo '```'
} > "$dir/$name.fail"
exit "$rc"
