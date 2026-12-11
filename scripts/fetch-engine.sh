#!/usr/bin/env bash
# Fetch the engine set (yt-dlp + ffmpeg/ffprobe + deno) for the CURRENT build
# target into src-tauri/engine/. Only the current target's binaries are kept,
# so the resource bundle stays small. Run it once per build OS:
#
#   bash scripts/fetch-engine.sh linux
#   bash scripts/fetch-engine.sh windows     (Git-Bash on Windows)
#
# Every download is verified against the SHA-256 its upstream publishes next
# to it, and a stale ffplay left by an older fetch is deleted: it is
# deliberately not bundled (see THIRD-PARTY-LICENSES.md).
#
# NOTE: bash is required (the `pipefail` below is a bashism — Ubuntu's /bin/sh
# is dash, which rejects it with exit code 2). The script stays compatible
# with bash 3.2 (macOS /bin/bash): no associative arrays, no mapfile, no ${x,,}.
#
# Usage: scripts/fetch-engine.sh [linux|windows]
set -euo pipefail

target="${1:-$(uname -s | tr '[:upper:]' '[:lower:]')}"
case "$target" in
  linux|*mingw*|*msys*|"windows") ;;
  *) echo "unsupported target: $target" >&2; exit 1 ;;
esac
case "$target" in
  *mingw*|*msys*) target="windows" ;;
  darwin*) echo "no macOS target yet" >&2; exit 1 ;;
esac

root="$(cd "$(dirname "$0")/.." && pwd)"
dest="$root/src-tauri/engine"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$dest"

echo "Fetching engine set for: $target"

# -f: a moved or missing asset must fail instead of saving an HTML error page.
# --retry-all-errors: upstreams answer 404/429/5xx for a few seconds while a
# release is being published or when they rate-limit; that must not fail a build.
fetch() { curl -fsSL --retry 5 --retry-delay 2 --retry-all-errors -o "$2" "$1"; }

sha256() {
  if command -v sha256sum > /dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# verify <file> <checksum file> <asset name> — checksum files list
# "<hex digest>  <asset name>"; a single-line file may carry the digest only.
# A wrong digest is a hard failure: the bundle never ships an unverified binary.
verify() {
  local file="$1" sums="$2" asset="$3" want got
  want=$(awk -v asset="$asset" '
    tolower($1) ~ /^[0-9a-f]+$/ {
      name = $2
      sub(/^\*/, "", name)
      if (name == asset) { print tolower($1); exit }
    }' "$sums")
  if [ -z "$want" ]; then
    # a file with a single digest carries no asset name to match against. Read
    # it whole (`| head -1` would be SIGPIPE under pipefail) and only accept it
    # when it really holds just that one digest — never a stray first line.
    want=$(grep -oE '[0-9a-fA-F]{64}' "$sums" | tr 'A-F' 'a-f' || true)
    [ "$(printf '%s\n' "$want" | wc -l)" -eq 1 ] || want=""
  fi
  [ -n "$want" ] || { echo "no checksum for $asset in $(basename "$sums")" >&2; exit 1; }
  got=$(sha256 "$file")
  if [ "$want" != "$got" ]; then
    echo "checksum mismatch for $asset: published $want, downloaded $got" >&2
    exit 1
  fi
  echo "  verified $asset (sha256 ${want:0:16}…)"
}

# extract_zip <zip> <directory>: unzip, else 7-Zip, else the tar.exe Windows
# ships (Git-Bash has no unzip)
extract_zip() {
  local zip="$1" dir="$2" out="$2"
  mkdir -p "$dir"
  if command -v unzip > /dev/null 2>&1; then
    (cd "$dir" && unzip -oq "$zip")
  elif command -v 7z > /dev/null 2>&1; then
    # 7z is a native Windows program there: hand it a Windows path instead of
    # relying on MSYS to translate "-o<posix path>"
    [ "$target" = "windows" ] && out=$(cygpath -m "$dir")
    7z x -y -bso0 -bsp0 "$zip" "-o$out"
  elif [ -x /c/Windows/System32/tar.exe ]; then
    (cd "$dir" && /c/Windows/System32/tar.exe -xf "$(cygpath -w "$zip")")
  else
    echo "need unzip, 7z or tar.exe to extract $zip" >&2
    exit 1
  fi
}

YTDLP=https://github.com/yt-dlp/yt-dlp-nightly-builds/releases/latest/download
FFMPEG=https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download
DENO=https://github.com/denoland/deno/releases/latest/download

# yt-dlp — nightly channel (see PLAN.md: stable is stale-by-design).
# Stored as plain `yt-dlp`/`yt-dlp.exe`: that is the name engine resolution
# and the updater both expect in app-data and in the bundled resources.
if [ "$target" = "windows" ]; then ytdlp_asset="yt-dlp.exe"; else ytdlp_asset="yt-dlp_linux"; fi
ytdlp_name="${ytdlp_asset%_linux}"  # yt-dlp_linux -> yt-dlp
echo "- yt-dlp ($ytdlp_asset, nightly)"
fetch "$YTDLP/$ytdlp_asset" "$dest/$ytdlp_name"
fetch "$YTDLP/SHA2-256SUMS" "$work/SHA2-256SUMS"
verify "$dest/$ytdlp_name" "$work/SHA2-256SUMS" "$ytdlp_asset"
if [ "$target" != "windows" ]; then chmod +x "$dest/$ytdlp_name"; fi

# ffmpeg + ffprobe (yt-dlp's own builds: configured --enable-gpl
# --enable-version3, i.e. GPL-3.0-or-later). ffplay is intentionally NOT
# bundled: it's a media player that neither yt-dlp nor yt-ui ever invokes.
echo "- ffmpeg + ffprobe"
fetch "$FFMPEG/checksums.sha256" "$work/checksums.sha256"
if [ "$target" = "windows" ]; then
  ffmpeg_archive="ffmpeg-master-latest-win64-gpl.zip"
  fetch "$FFMPEG/$ffmpeg_archive" "$work/$ffmpeg_archive"
  verify "$work/$ffmpeg_archive" "$work/checksums.sha256" "$ffmpeg_archive"
  extract_zip "$work/$ffmpeg_archive" "$work/ffmpeg"
  mv "$work/ffmpeg/ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe" \
     "$work/ffmpeg/ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe" "$dest/"
else
  ffmpeg_archive="ffmpeg-master-latest-linux64-gpl.tar.xz"
  fetch "$FFMPEG/$ffmpeg_archive" "$work/$ffmpeg_archive"
  verify "$work/$ffmpeg_archive" "$work/checksums.sha256" "$ffmpeg_archive"
  tar xf "$work/$ffmpeg_archive" -C "$work" --wildcards --strip-components=2 \
    'ffmpeg-master-latest-linux64-gpl/bin/ffmpeg' 'ffmpeg-master-latest-linux64-gpl/bin/ffprobe'
  mv "$work/ffmpeg" "$work/ffprobe" "$dest/"
  chmod +x "$dest/ffmpeg" "$dest/ffprobe"
fi

# deno — JS runtime required by yt-dlp-ejs for YouTube
if [ "$target" = "windows" ]; then deno_asset="deno-x86_64-pc-windows-msvc.zip"; else deno_asset="deno-x86_64-unknown-linux-gnu.zip"; fi
echo "- deno ($deno_asset)"
fetch "$DENO/$deno_asset" "$work/$deno_asset"
fetch "$DENO/$deno_asset.sha256sum" "$work/$deno_asset.sha256sum"
verify "$work/$deno_asset" "$work/$deno_asset.sha256sum" "$deno_asset"
extract_zip "$work/$deno_asset" "$dest"
if [ "$target" != "windows" ]; then chmod +x "$dest/deno"; fi

# never ship a stale player from an older fetch (see THIRD-PARTY-LICENSES.md)
rm -f "$dest/ffplay" "$dest/ffplay.exe"

echo "Engine ready in $dest:"
ls -la "$dest"
