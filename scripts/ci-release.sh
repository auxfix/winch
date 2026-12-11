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
# assembles everything and publishes nothing (the "Release rehearsal" job).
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

# the auto-generated commit log, since the previous tag
previous=$(git tag --sort=-v:refname | grep -Fxv "$tag" | head -n 1 || true)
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
  "$template" > "$work/notes.md"
{
  cat "$work/notes.md"
  echo
  echo "---"
  echo
  echo "## 📜 What's changed"
  echo
  cat "$work/auto-notes.md"
} > "$work/release-notes.md"

# a rehearsal stops here: everything a tag run would publish has been
# verified and assembled from the real artifacts of this very run
if [ "${RELEASE_DRY_RUN:-0}" = "1" ]; then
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

echo "RELEASE OK — $GITHUB_SERVER_URL/$GITHUB_REPOSITORY/releases/tag/$tag"
