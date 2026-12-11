#!/usr/bin/env bash
# Fetch the engine set (yt-dlp + ffmpeg/ffprobe + deno) for the CURRENT build
# target into src-tauri/engine/. Only the current target's binaries are kept,
# so the resource bundle stays small. Run it once per build OS:
#
#   bash scripts/fetch-engine.sh linux
#   bash scripts/fetch-engine.sh windows     (Git-Bash on Windows)
#   bash scripts/fetch-engine.sh macos       (universal: arm64 + x86_64)
#
# Every download is verified against the SHA-256 its upstream publishes next
# to it, and a stale ffplay left by an older fetch is deleted: it is
# deliberately not bundled (see THIRD-PARTY-LICENSES.md).
#
# NOTE: bash is required (the `pipefail` below is a bashism — Ubuntu's /bin/sh
# is dash, which rejects it with exit code 2). The script stays compatible
# with bash 3.2 (macOS /bin/bash): no associative arrays, no mapfile, no ${x,,}.
#
# Usage: scripts/fetch-engine.sh [linux|windows|macos]
set -euo pipefail

target="${1:-$(uname -s | tr '[:upper:]' '[:lower:]')}"
case "$target" in
  linux|*mingw*|*msys*|"windows"|macos|darwin) ;;
  *) echo "unsupported target: $target" >&2; exit 1 ;;
esac
case "$target" in
  *mingw*|*msys*) target="windows" ;;
  darwin) target="macos" ;;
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
# yt-dlp_macos is already a universal binary (x86_64 + arm64)
case "$target" in
  windows) ytdlp_asset="yt-dlp.exe" ;;
  macos) ytdlp_asset="yt-dlp_macos" ;;
  *) ytdlp_asset="yt-dlp_linux" ;;
esac
ytdlp_name="${ytdlp_asset%_linux}"  # yt-dlp_linux -> yt-dlp
ytdlp_name="${ytdlp_name%_macos}"   # yt-dlp_macos -> yt-dlp
echo "- yt-dlp ($ytdlp_asset, nightly)"
fetch "$YTDLP/$ytdlp_asset" "$dest/$ytdlp_name"
fetch "$YTDLP/SHA2-256SUMS" "$work/SHA2-256SUMS"
verify "$dest/$ytdlp_name" "$work/SHA2-256SUMS" "$ytdlp_asset"
if [ "$target" != "windows" ]; then chmod +x "$dest/$ytdlp_name"; fi

# ffmpeg + ffprobe (yt-dlp's own builds: configured --enable-gpl
# --enable-version3, i.e. GPL-3.0-or-later). ffplay is intentionally NOT
# bundled: it's a media player that neither yt-dlp nor this app ever invokes.
echo "- ffmpeg + ffprobe"
fetch "$FFMPEG/checksums.sha256" "$work/checksums.sha256"
if [ "$target" = "windows" ]; then
  ffmpeg_archive="ffmpeg-master-latest-win64-gpl.zip"
  fetch "$FFMPEG/$ffmpeg_archive" "$work/$ffmpeg_archive"
  verify "$work/$ffmpeg_archive" "$work/checksums.sha256" "$ffmpeg_archive"
  extract_zip "$work/$ffmpeg_archive" "$work/ffmpeg"
  mv "$work/ffmpeg/ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe" \
     "$work/ffmpeg/ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe" "$dest/"
elif [ "$target" = "linux" ]; then
  ffmpeg_archive="ffmpeg-master-latest-linux64-gpl.tar.xz"
  fetch "$FFMPEG/$ffmpeg_archive" "$work/$ffmpeg_archive"
  verify "$work/$ffmpeg_archive" "$work/checksums.sha256" "$ffmpeg_archive"
  tar xf "$work/$ffmpeg_archive" -C "$work" --wildcards --strip-components=2 \
    'ffmpeg-master-latest-linux64-gpl/bin/ffmpeg' 'ffmpeg-master-latest-linux64-gpl/bin/ffprobe'
  mv "$work/ffmpeg" "$work/ffprobe" "$dest/"
  chmod +x "$dest/ffmpeg" "$dest/ffprobe"
else
  # macOS: yt-dlp's FFmpeg-Builds publishes no macOS binaries. The release
  # channel of ffmpeg.martin-riedl.de ships builds of the current FFmpeg for
  # both architectures that depend on nothing but the macOS system libraries
  # (configured --enable-gpl --enable-version3, which the pipeline verifies
  # with `ffmpeg -L`). The checksum sits next to the final file, not next to
  # the redirect, so resolve the redirect first; lipo then joins the two
  # slices into one universal binary. The host also answers 404 for a few
  # seconds when it is queried in quick succession, hence the retries.
  riedl=https://ffmpeg.martin-riedl.de/redirect/latest/macos
  for slice in arm64 amd64; do
    for tool in ffmpeg ffprobe; do
      # a GET that does not follow the redirect, so the zip is only downloaded
      # once (by fetch). The host answers HEAD requests 404 about half the time.
      url=$(curl -fsS --retry 5 --retry-delay 2 --retry-all-errors \
        -o /dev/null -w '%{redirect_url}' "$riedl/$slice/release/$tool.zip")
      [ -n "$url" ] || { echo "no redirect target for $riedl/$slice/release/$tool.zip" >&2; exit 1; }
      fetch "$url" "$work/$tool-$slice.zip"
      fetch "$url.sha256" "$work/$tool-$slice.zip.sha256"
      verify "$work/$tool-$slice.zip" "$work/$tool-$slice.zip.sha256" "$tool.zip"
      extract_zip "$work/$tool-$slice.zip" "$work/$slice-$tool"
      sleep 1
    done
  done
  for tool in ffmpeg ffprobe; do
    lipo -create "$work/arm64-$tool/$tool" "$work/amd64-$tool/$tool" -output "$dest/$tool"
    chmod +x "$dest/$tool"
  done
fi

# deno — JS runtime required by yt-dlp-ejs for YouTube
case "$target" in
  windows) deno_assets="deno-x86_64-pc-windows-msvc.zip" ;;
  macos) deno_assets="deno-aarch64-apple-darwin.zip deno-x86_64-apple-darwin.zip" ;;
  *) deno_assets="deno-x86_64-unknown-linux-gnu.zip" ;;
esac
for deno_asset in $deno_assets; do
  echo "- deno ($deno_asset)"
  fetch "$DENO/$deno_asset" "$work/$deno_asset"
  fetch "$DENO/$deno_asset.sha256sum" "$work/$deno_asset.sha256sum"
  verify "$work/$deno_asset" "$work/$deno_asset.sha256sum" "$deno_asset"
  extract_zip "$work/$deno_asset" "$work/deno-${deno_asset%.zip}"
done
if [ "$target" = "macos" ]; then
  # deno ships no universal build: join both slices
  lipo -create "$work/deno-deno-aarch64-apple-darwin/deno" \
    "$work/deno-deno-x86_64-apple-darwin/deno" -output "$dest/deno"
else
  mv "$work/deno-${deno_assets%.zip}/deno" "$dest/deno"
fi
if [ "$target" != "windows" ]; then chmod +x "$dest/deno"; fi

# never ship a stale player from an older fetch (see THIRD-PARTY-LICENSES.md)
rm -f "$dest/ffplay" "$dest/ffplay.exe"

echo "Engine ready in $dest:"
ls -la "$dest"
