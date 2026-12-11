#!/usr/bin/env bash
# Re-run a CI run whose macOS job was cancelled because GitHub found no arm64
# runner — and only that. macos-requeue.yml calls it after every CI run.
#
# A cancelled macOS job is not a code failure ("The job was not acquired by
# Runner of type hosted even after multiple attempts"). It is re-run inside
# the same run, so its successful jobs keep their results, at most twice.
# Never for a commit that a newer push has superseded, and never while any
# other job is not green.
#
# Needs: REPO (owner/name), RUN (run id). Optional: ATTEMPT, SHA, REF.
set -euo pipefail

GH=${GH:-gh}
repo=${REPO:?owner/repo} run=${RUN:?run id}
attempt=${ATTEMPT:-1} sha=${SHA:-} branch=${REF:-}
max_attempts=3

skip() { echo "macOS re-queue: $* — nothing to do"; exit 0; }

[ "$attempt" -lt "$max_attempts" ] || skip "attempt $attempt of $max_attempts was the last"

# id <TAB> name <TAB> conclusion <TAB> labels
jobs=$("$GH" api "repos/$repo/actions/runs/$run/jobs" \
  --jq '.jobs[] | [(.id|tostring), .name, (.conclusion // .status), (.labels | join(","))] | @tsv')

macos=$(printf '%s\n' "$jobs" | awk -F'\t' '$4 ~ /(^|,)macos/ { print $3; exit }')
[ "$macos" = "cancelled" ] || skip "the macOS job is ${macos:-missing}"

others=$(printf '%s\n' "$jobs" \
  | awk -F'\t' '$4 !~ /(^|,)macos/ && $3 != "success" && $3 != "skipped" { print $2 "=" $3 }' | tr '\n' ' ')
[ -z "$others" ] || skip "other jobs are not green: $others"

# a branch whose tip has moved on is a superseded run (a tag has no branch)
if [ -n "$branch" ]; then
  tip=$("$GH" api "repos/$repo/git/ref/heads/$branch" --jq .object.sha 2> /dev/null || true)
  [ -z "$tip" ] || [ "$tip" = "$sha" ] \
    || skip "$branch moved on to ${tip:0:7}; this run is for ${sha:0:7}"
fi

status=$("$GH" api "repos/$repo/actions/runs/$run" --jq .status 2> /dev/null || echo completed)
[ "$status" = "completed" ] || skip "the run is $status (someone is already re-running it)"

"$GH" run rerun "$run" --failed
echo "macOS re-queue: re-running the cancelled job of run $run (attempt $attempt → $((attempt + 1)))"
