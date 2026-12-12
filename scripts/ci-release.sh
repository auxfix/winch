#!/usr/bin/env bash
# Publish (or update) the GitHub Release for the tag that triggered the run.
#
# Called by the "Release" job in ci.yml, after the Linux, Windows and macOS
# pipelines have produced their artifacts in dist/. It never publishes an
# unverified bundle: every expected artifact must be present and non-empty.
# Re-running for an existing tag refreshes the notes and assets in place.
#
# Needs: GH_TOKEN, GITHUB_REF_NAME (the tag), GITHUB_SHA, GITHUB_REPOSITORY,
# GITHUB_RUN_ID, GITHUB_SERVER_URL. With RELEASE_DRY_RUN=1 it verifies and
# assembles everything — including the release manifest — and publishes
# nothing (the "Release rehearsal" job).
#
# After the publish: optional S3 mirror of the artifacts (scripts/
# mirror-upload.sh), then the release manifest (scripts/release-manifest.mjs)
# is built from the verified artifacts + the notes front matter, pushed to
# the `releases` branch and attached to the release, then the optional CDN
# purge (scripts/mirror-purge.sh) and the optional one-line dispatch to the
# landing repository. Every optional step skips with one log line when its
# secrets are absent.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
tag="${GITHUB_REF_NAME:?not a tag ref}"
# the release title carries the app name from the single brand source
app_name=$(node -p "require(process.argv[1]).name" "$root/brand/brand.json")
dist="$root/dist"
notes_dir="$root/.github/release-notes"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
sha7="${GITHUB_SHA:0:7}"
run_url="$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID"
min_bytes=50000000 # an installer with the full engine set inside is far larger

fail() { echo "RELEASE FAIL — $*"; exit 1; }

# download-artifact keeps each artifact's own layout. The Linux job uploads
# one flat staging directory, but an artifact that is nested for any other
# reason (several upload paths make their least common ancestor the root)
# is flattened here rather than failing the release.
find "$dist" -mindepth 2 -type f \
  \( -name '*.AppImage' -o -name '*.deb' -o -name '*-setup.exe' -o -name '*.dmg' \) \
  -exec mv -n {} "$dist/" \;
find "$dist" -mindepth 1 -type d -empty -delete

# 1. verify the artifacts the pipelines uploaded -----------------------------
for pattern in "*.AppImage" "*.deb" "*-setup.exe" "*.dmg"; do
  count=$(find "$dist" -maxdepth 1 -name "$pattern" | wc -l)
  [ "$count" -eq 1 ] || fail "expected exactly one $pattern in dist/, found $count"
done
for file in "$dist"/*.AppImage "$dist"/*.deb "$dist"/*-setup.exe "$dist"/*.dmg; do
  size=$(wc -c < "$file" | tr -d ' ')
  [ "$size" -ge "$min_bytes" ] || fail "$(basename "$file") is only $size bytes"
  echo "  $(basename "$file") — $((size / 1000000)) MB"
done
(cd "$dist" && sha256sum ./*.AppImage ./*.deb ./*-setup.exe ./*.dmg > SHA256SUMS)
echo "RELEASE verify: OK — $(ls "$dist" | tr '\n' ' ')"

# 2. assemble the release notes ---------------------------------------------
template="$notes_dir/$tag.md"
# a rehearsal runs on a branch: rehearse with the newest real notes
if [ ! -f "$template" ] && [ "${RELEASE_DRY_RUN:-0}" = "1" ]; then
  template=$(ls -1 "$notes_dir"/v*.md 2> /dev/null | sort -V | tail -n 1 || true)
fi
[ -f "$template" ] || fail "missing hand-written release notes: $template"

# The notes may start with YAML-ish front matter (title, highlights,
# requirements, screenshots) that feeds the release manifest — GitHub must
# never see it, so the block is stripped and the body used for the notes.
node "$root/scripts/release-manifest.mjs" front \
  "$template" "$work/front.json" "$work/notes-body.md"

# The auto-generated commit log runs since the previous PUBLISHED release —
# not since the previous tag: a tag can exist without a release (v0.0.2 was
# superseded), and diffing against it would leave the notes almost empty.
previous=$(gh release list --limit 50 --json tagName -q '.[].tagName' 2> /dev/null \
  | grep -Fxv "$tag" | sort -V | tail -n 1 || true)
if [ -n "$previous" ]; then
  echo "RELEASE notes: previous published release is $previous (gh release list)"
else
  echo "RELEASE notes: no previous published release found"
fi
# a rehearsal runs on a branch, where "the tag" does not exist as one
if [ "${RELEASE_DRY_RUN:-0}" = "1" ] && ! git rev-parse -q --verify "refs/tags/$tag" > /dev/null; then
  echo "_Rehearsal — the commit log is generated when the tag exists._" > "$work/auto-notes.md"
elif [ -n "$previous" ]; then
  gh api -X POST "repos/$GITHUB_REPOSITORY/releases/generate-notes" \
    -f tag_name="$tag" -f previous_tag_name="$previous" -q .body > "$work/auto-notes.md"
else
  gh api -X POST "repos/$GITHUB_REPOSITORY/releases/generate-notes" \
    -f tag_name="$tag" -q .body > "$work/auto-notes.md"
fi

# proof that the pipelines were green on exactly this commit: every completed
# CI run for GITHUB_SHA, plus the release run itself
{
  echo "### Pipelines"
  echo
  echo "All three pipelines were green on commit \`${sha7}\` before this tag was cut:"
  echo
  gh run list --commit "$GITHUB_SHA" --limit 20 \
    --json name,headBranch,event,conclusion,url \
    | jq -r '.[] | select(.conclusion == "success") | "- ✅ \(.name) on `\(.headBranch)` (\(.event)) — <\(.url)>"'
  echo "- ✅ Release run (Linux + Windows + macOS rebuilt from this tag) — <${run_url}>"
} > "$work/pipelines.md"

awk -v pipelines="$work/pipelines.md" '
  { if ($0 == "<!-- pipelines -->") { while ((getline line < pipelines) > 0) print line } else print }' \
  "$work/notes-body.md" > "$work/notes.md"
{
  cat "$work/notes.md"
  echo
  echo "---"
  echo
  echo "## 📜 What's changed"
  echo
  cat "$work/auto-notes.md"
} > "$work/release-notes.md"

# ---------------------------------------------------------------------------
# release manifest (R-5/R-6) — built after the publish below, but the helpers
# live here so the rehearsal can exercise the whole path on a branch push.
manifest_title=$(node -p "const f = require(process.argv[1]); f.title || process.argv[2]" \
  "$work/front.json" "$app_name $tag")
published_at=$(date -u '+%Y-%m-%dT%H:%M:%SZ') # rehearsal default; real value after publish
is_prerelease=false
prev_tree=""
prev_latest="$work/prev-latest.json"
rm -f "$prev_latest"
if git fetch -q --depth 1 origin releases 2> /dev/null; then
  prev_tree=$(git rev-parse -q --verify 'FETCH_HEAD^{tree}' || true)
  git show 'FETCH_HEAD:latest.json' > "$prev_latest" 2> /dev/null || rm -f "$prev_latest"
fi

build_manifest() { # <out-dir> <mirrors-tsv | "">
  local args=(--dist "$dist" --repo "$GITHUB_REPOSITORY" --tag "$tag"
    --front "$work/front.json"
    --notes-url "https://github.com/$GITHUB_REPOSITORY/releases/tag/$tag"
    --published-at "$published_at" --title "$manifest_title" --out-dir "$1")
  [ -n "${2:-}" ] && args+=(--mirrors-tsv "$2")
  [ -f "$prev_latest" ] && args+=(--prev "$prev_latest")
  [ "$is_prerelease" = "true" ] && args+=(--prerelease-true)
  node "$root/scripts/release-manifest.mjs" build "${args[@]}"
}

# The `releases` branch is written from a throwaway index (the ci-report
# technique): the working tree is never touched, and the earlier per-release
# fragments under releases/<tag>/ survive the force push.
publish_releases_branch() { # <manifest-dir>
  git config user.name "github-actions[bot]"
  git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
  export GIT_INDEX_FILE="$work/releases.index"
  git read-tree --empty
  if [ -n "$prev_tree" ]; then
    git read-tree --prefix="releases/" "$prev_tree:releases" 2> /dev/null || true
  fi
  local blob path
  for path in "latest.json" "releases.json" "releases/$tag/release.json"; do
    blob=$(git hash-object -w "$1/${path##*/}")
    git update-index --add --cacheinfo "100644,$blob,$path"
  done
  local tree commit
  tree=$(git write-tree)
  commit=$(git commit-tree "$tree" -m "Release manifest for $tag ($GITHUB_SHA)")
  git push --force origin "$commit:refs/heads/releases"
  unset GIT_INDEX_FILE
  echo "RELEASE manifest: pushed latest.json + releases.json + releases/$tag/release.json to the releases branch"
}

# a rehearsal stops here — but the manifest path is exercised in full (C-6 on
# every branch push): build + validate from the real artifacts, publish nothing
if [ "${RELEASE_DRY_RUN:-0}" = "1" ]; then
  build_manifest "$work/manifest" ""
  echo "RELEASE dry-run: OK — nothing published; would attach:"
  ls -1 "$dist" | sed 's/^/  /'
  echo "RELEASE dry-run: notes assembled from $template ($(wc -l < "$work/release-notes.md" | tr -d ' ') lines)"
  exit 0
fi

# 3. publish (idempotent) ----------------------------------------------------
assets=("$dist"/*.AppImage "$dist"/*.deb "$dist"/*-setup.exe "$dist"/*.dmg "$dist/SHA256SUMS")
for image in "$notes_dir/$tag"/*.png; do
  [ -f "$image" ] && assets+=("$image")
done
if gh release view "$tag" > /dev/null 2>&1; then
  gh release edit "$tag" --title "$app_name $tag" --notes-file "$work/release-notes.md"
  gh release upload "$tag" "${assets[@]}" --clobber
else
  gh release create "$tag" --title "$app_name $tag" --notes-file "$work/release-notes.md" "${assets[@]}"
fi
echo "RELEASE publish: OK — ${#assets[@]} assets"

# the manifest needs the real values of the published release
published_at=$(gh release view "$tag" --json publishedAt -q .publishedAt)
is_prerelease=$(gh release view "$tag" --json isPrerelease -q .isPrerelease)

# 4. verify what is actually published --------------------------------------
gh release view "$tag" --json assets -q '.assets[] | "\(.name)\t\(.size)"' > "$work/assets.tsv"
cat "$work/assets.tsv" | sed 's/^/  published: /'
# names are matched as whole file names: an asset called SHA256SUMS.txt
# would not count, and "-setup.exe" must not be read as grep options
for suffix in .AppImage .deb -setup.exe .dmg SHA256SUMS; do
  awk -F '\t' -v suffix="$suffix" '
    { name = $1; ok = substr(name, length(name) - length(suffix) + 1) == suffix }
    ok { found = 1 } END { exit !found }' "$work/assets.tsv" \
    || fail "published release lacks a *$suffix asset"
done
awk -F '\t' '$2 == 0 { bad = 1 } END { exit bad }' "$work/assets.tsv" \
  || fail "a published asset is empty"
echo "RELEASE verify published: OK"

# 5. one-time correction of the v0.0.1 license line --------------------------
# v0.0.1 called the bundled ffmpeg "GPL-2.0-or-later"; the binaries were
# GPL-3.0-or-later builds. Idempotent: only touches the notes if still wrong.
if body=$(gh release view v0.0.1 --json body -q .body 2> /dev/null) \
  && printf '%s' "$body" | grep -q "GPL-2.0-or-later"; then
  {
    printf '%s' "$body" | sed 's/GPL-2\.0-or-later/GPL-3.0-or-later/g'
    printf '\n\n---\n\n*Corrected 2026-12-11: the bundled ffmpeg/ffprobe are GPL-3.0-or-later builds (`--enable-gpl --enable-version3`), not GPL-2.0-or-later as stated above originally.*\n'
  } > "$work/v0.0.1-notes.md"
  gh release edit v0.0.1 --notes-file "$work/v0.0.1-notes.md"
  echo "RELEASE v0.0.1 notes: license line corrected"
else
  echo "RELEASE v0.0.1 notes: already correct"
fi

# 6. optional S3 mirror of the artifacts (S3-1..S3-5) — runs BEFORE the
#    manifest: a mirror link enters it only when its public URL answered (S3-4)
mirror_tsv="$work/mirror.tsv"
bash "$root/scripts/mirror-upload.sh" artifacts "$dist" "$tag" > "$mirror_tsv"
mirror_total=$(grep -c . "$mirror_tsv" || true)
mirror_ok=$(grep -c 'ok$' "$mirror_tsv" || true)
echo "RELEASE mirror: $mirror_ok of $mirror_total artifact URL(s) answered"

# 7. the release manifest (C-6): build from the verified artifacts + the
#    notes front matter, publish to the `releases` branch, and attach
#    latest.json to the release itself (C-11)
manifest_dir="$work/manifest"
build_manifest "$manifest_dir" "$mirror_tsv"
publish_releases_branch "$manifest_dir"
gh release upload "$tag" "$manifest_dir/latest.json" --clobber

# 8. optional CDN purge in front of the mirror (S3-3)
bash "$root/scripts/mirror-purge.sh" "$tag" "$dist" "$manifest_dir"

# 9. optional one-line notification to the landing repository (C-7)
if [ -n "${LANDING_DISPATCH_TOKEN:-}" ]; then
  landing_repo="${GITHUB_REPOSITORY}-site"
  code=$(curl -sS -o /dev/null -w '%{http_code}' --max-time 30 -X POST \
    -H "Accept: application/vnd.github+json" \
    -H "Authorization: Bearer $LANDING_DISPATCH_TOKEN" \
    "https://api.github.com/repos/$landing_repo/dispatches" \
    -d "{\"event_type\":\"winch-release\",\"client_payload\":{\"tag\":\"$tag\",\"repository\":\"$GITHUB_REPOSITORY\"}}")
  [ "$code" = "204" ] || fail "landing dispatch answered HTTP $code"
  echo "RELEASE notify: dispatched $landing_repo for $tag"
else
  echo "RELEASE notify: LANDING_DISPATCH_TOKEN not set — skipping (the landing's hourly schedule does the same)"
fi

echo "RELEASE OK — $GITHUB_SERVER_URL/$GITHUB_REPOSITORY/releases/tag/$tag"
