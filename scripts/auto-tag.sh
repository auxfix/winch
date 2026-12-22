#!/usr/bin/env bash
# Automatic release tag (REL-CADENCE-01, decision D-14).
#
# Called by the "Auto tag" job in ci.yml on a push to main, only after the
# Frontend, Rust and bundle pipelines and the Release rehearsal are green on
# that commit (the job's `needs:` guarantees the order, so a red rehearsal
# never tags). When the five version manifests agree on a version that has no
# tag yet, the script creates the annotated tag `vX.Y.Z` on the commit, pushes
# it, and dispatches ci.yml on the tag so the normal tag pipeline (Release)
# runs. A commit whose version is already tagged releases nothing.
#
# Why the dispatch: a tag pushed with the default GITHUB_TOKEN does not start
# a workflow run — GitHub suppresses push events created by that token, with
# workflow_dispatch and repository_dispatch as the two exceptions. So the
# script pushes the tag and then dispatches ci.yml on the tag ref; the
# dispatched run checks out the tag commit and the Release job publishes it.
#
# Dry-run by default: without AUTO_TAG_APPLY=1 it only logs what it would do.
# Needs: git push access, and GH_TOKEN for the dispatch in apply mode.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

fail() { echo "AUTO-TAG FAIL — $*"; exit 1; }

# 1. the five version manifests must agree (check-context.mjs checks this too)
version=$(node - <<'NODE'
const fs = require('fs');
const read = (p) => fs.readFileSync(p, 'utf8');
const pkg = JSON.parse(read('package.json')).version;
const lock = JSON.parse(read('package-lock.json'));
const packages = lock.packages && lock.packages[''] ? lock.packages[''].version : undefined;
const tauri = JSON.parse(read('src-tauri/tauri.conf.json')).version;
const cargo = (/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m.exec(read('src-tauri/Cargo.toml')) || [])[1];
const cargoLock = (/^name\s*=\s*"winch"\r?\nversion\s*=\s*"([^"]+)"/m.exec(read('src-tauri/Cargo.lock')) || [])[1];
const all = {
  'package.json': pkg,
  'package-lock.json': lock.version,
  'package-lock packages[""]': packages,
  'tauri.conf.json': tauri,
  'Cargo.toml': cargo,
  'Cargo.lock': cargoLock,
};
const values = [...new Set(Object.values(all))];
if (values.length !== 1 || !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(values[0] || '')) {
  console.error('versions disagree: ' + JSON.stringify(all));
  process.exit(1);
}
process.stdout.write(values[0]);
NODE
) || fail "could not read one version from the five manifests"
tag="v$version"
app_name=$(node -p "require('./brand/brand.json').name")

commit=$(git rev-parse HEAD)
if [ -n "${GITHUB_SHA:-}" ] && [ "$commit" != "$GITHUB_SHA" ]; then
  fail "HEAD $commit is not GITHUB_SHA $GITHUB_SHA"
fi

# 2. an existing tag means this version was already released: nothing to do
if ! existing=$(git ls-remote --tags origin "refs/tags/$tag"); then
  fail "git ls-remote failed — cannot tell whether $tag exists"
fi
if [ -n "$existing" ]; then
  echo "AUTO-TAG: $tag already exists ($(printf '%s\n' "$existing" | head -n 1)) — nothing to do"
  exit 0
fi

# 3. log the plan before doing anything
subject=$(git log -1 --format=%s "$commit")
echo "AUTO-TAG plan: create annotated tag $tag on ${commit} ($subject) and dispatch ci.yml on $tag"
if [ "${AUTO_TAG_APPLY:-0}" != "1" ]; then
  echo "AUTO-TAG dry-run: nothing done (set AUTO_TAG_APPLY=1 to create the tag and dispatch the tag run)"
  exit 0
fi

# 4. annotated tag, push, then dispatch the tag run (see the header for why).
# The dispatch is retried a few times: a freshly pushed tag ref can take a
# moment to become visible to workflow_dispatch, and the tag now exists, so
# the script will never try again on its own.
git -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  tag -a "$tag" -m "$app_name $tag" "$commit"
git push origin "refs/tags/$tag"
delay="${AUTO_TAG_RETRY_DELAY:-5}"
dispatched=0
for attempt in 1 2 3 4 5; do
  if gh workflow run ci.yml --ref "$tag"; then
    dispatched=1
    break
  fi
  echo "AUTO-TAG: dispatch attempt $attempt failed"
  if [ "$attempt" -lt 5 ] && [ "$delay" != "0" ]; then sleep "$delay"; fi
done
if [ "$dispatched" != "1" ]; then
  fail "tag $tag was pushed but dispatching ci.yml on it failed — run: gh workflow run ci.yml --ref $tag"
fi
echo "AUTO-TAG: created $tag on $commit and dispatched the tag run"
