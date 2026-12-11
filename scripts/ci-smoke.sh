#!/usr/bin/env bash
# Smoke-check the bundles a pipeline just produced: every expected artifact
# exists, is non-empty and has the right extension — then prove the bundled
# engine really runs from inside the packaged layout (the same place the app
# looks for it at runtime).
#
# Usage: ci-smoke.sh <linux|windows|macos>
set -euo pipefail

os="${1:?usage: ci-smoke.sh <linux|windows|macos>}"
root="$(cd "$(dirname "$0")/.." && pwd)"
target="$root/src-tauri/target"
# an installer with the full engine set inside is far larger than this
min_bytes=50000000
notes=()

fail() {
  echo "SMOKE $os: FAIL — $*"
  exit 1
}

check() {
  local file="$1" size
  [ -f "$file" ] || fail "missing $file"
  size=$(wc -c < "$file" | tr -d ' ')
  [ "$size" -ge "$min_bytes" ] || fail "$(basename "$file") is only $size bytes"
  notes+=("$(basename "$file") ($((size / 1000000)) MB)")
}

# capture a command's whole output: `cmd | head -1` kills ffmpeg/ffprobe with
# SIGPIPE under pipefail (they write their banner line by line)
capture() {
  local out
  out=$("$@" 2>&1) || { printf '%s\n' "$out"; return 1; }
  printf '%s' "${out//$'\r'/}" # native Windows programs end lines with CRLF
}

# run every engine binary from <dir> and keep its version line. yt-dlp and deno
# take GNU-style `--version`; ffmpeg and ffprobe only accept `-version`
run_engine() {
  local dir="$1" name flag exe out
  for name in yt-dlp ffmpeg ffprobe deno; do
    exe="$dir/$name"
    [ "$target_os" = "windows" ] && exe="$dir/$name.exe"
    case "$name" in ffmpeg|ffprobe) flag=-version ;; *) flag=--version ;; esac
    out=$(capture "$exe" "$flag") || fail "$exe failed: $(printf '%s' "$out" | tail -n 3)"
    [ -n "$out" ] || fail "$exe printed no version"
    notes+=("$name: ${out%%$'\n'*}")
  done
}

# the bundled FFmpeg must be the GPL-3.0-or-later build THIRD-PARTY-LICENSES.md
# promises (--enable-gpl --enable-version3) and never a --enable-nonfree one.
# `ffmpeg -L` prints the license text and, above it, the build configuration.
check_ffmpeg_license() {
  local exe="$1/ffmpeg" text flag
  [ "$target_os" = "windows" ] && exe="$1/ffmpeg.exe"
  text=$(capture "$exe" -L) || fail "ffmpeg -L failed: $(printf '%s' "$text" | tail -n 3)"
  if printf '%s' "$text" | grep -qi nonfree; then
    fail "the bundled ffmpeg contains nonfree parts"
  fi
  printf '%s' "$text" | grep -q "either version 3 of the License" \
    || fail "the bundled ffmpeg is not a GPL-3.0-or-later build (ffmpeg -L does not say 'version 3')"
  for flag in --enable-gpl --enable-version3; do
    printf '%s' "$text" | grep -qE -- "(^|[[:space:]])$flag([[:space:]]|$)" \
      || fail "the bundled ffmpeg was not configured with $flag"
  done
  notes+=("ffmpeg license: GPL-3.0-or-later (--enable-gpl --enable-version3, no nonfree)")
}

case "$os" in
  linux)
    target_os=linux
    appimage=$(ls "$target"/release/bundle/appimage/*.AppImage) || fail "no AppImage"
    deb=$(ls "$target"/release/bundle/deb/*.deb) || fail "no deb"
    check "$appimage"
    check "$deb"
    # unpack the AppImage (no FUSE needed) and run the engine where the
    # mounted app resolves it: <APPDIR>/usr/lib/yt-ui
    rm -rf "$target/smoke"
    mkdir -p "$target/smoke"
    (cd "$target/smoke" && "$appimage" --appimage-extract > extract.log 2>&1) \
      || fail "AppImage --appimage-extract failed: $(tail -n 5 "$target/smoke/extract.log")"
    notes+=("AppImage → squashfs-root")
    run_engine "$target/smoke/squashfs-root/usr/lib/yt-ui/engine"
    check_ffmpeg_license "$target/smoke/squashfs-root/usr/lib/yt-ui/engine"
    # install the deb and run the engine from the installed location
    sudo apt-get install -y "$deb" > "$target/smoke/apt.log" 2>&1 \
      || fail "deb install failed: $(tail -n 5 "$target/smoke/apt.log")"
    [ -x /usr/bin/yt-ui ] || fail "/usr/bin/yt-ui not installed"
    notes+=("deb → /usr/bin/yt-ui")
    run_engine "/usr/lib/yt-ui/engine"
    ;;
  windows)
    target_os=windows
    exe=$(ls "$target"/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe) || fail "no NSIS installer"
    check "$exe"
    # /S = silent, per-user install (no elevation), like an unattended user
    powershell -NoProfile -Command \
      "\$p = Start-Process -FilePath '$(cygpath -w "$exe")' -ArgumentList '/S' -PassThru -Wait; exit \$p.ExitCode" \
      || fail "silent install failed"
    installed="$LOCALAPPDATA/yt-ui"
    [ -f "$installed/yt-ui.exe" ] || fail "$installed/yt-ui.exe missing after install"
    notes+=("installed → ${installed//\\//}")
    run_engine "$installed/engine"
    check_ffmpeg_license "$installed/engine"
    ;;
  macos)
    target_os=macos
    dmg=$(ls "$target"/universal-apple-darwin/release/bundle/dmg/*.dmg) || fail "no DMG"
    check "$dmg"
    hdiutil verify "$dmg" > "$target/smoke-hdiutil.log" 2>&1 \
      || fail "hdiutil verify failed: $(tail -n 5 "$target/smoke-hdiutil.log")"
    notes+=("hdiutil verify: passed")
    rm -rf "$target/smoke"
    mkdir -p "$target/smoke"
    mountpoint=$(hdiutil attach -nobrowse -readonly -mountrandom "$target/smoke" "$dmg" \
      | awk -F'\t' '/\/Volumes\// {print $NF}' | tail -1)
    [ -n "$mountpoint" ] || fail "could not mount the DMG"
    app="$mountpoint/yt-ui.app"
    main="$app/Contents/MacOS/yt-ui"
    archs=$(lipo -info "$main" 2>&1) || fail "lipo failed on the app binary"
    case "$archs" in
      *x86_64*arm64*|*arm64*x86_64*) notes+=("app binary: $archs") ;;
      *) fail "app binary is not universal: $archs" ;;
    esac
    codesign --verify --deep --strict "$app" \
      || fail "codesign --verify --deep --strict rejected the app bundle"
    notes+=("codesign --verify --deep --strict: passed")
    run_engine "$app/Contents/Resources/engine"
    hdiutil detach "$mountpoint" -quiet
    ;;
  *)
    fail "unknown os: $os"
    ;;
esac

echo "SMOKE $os: OK — ${notes[*]}"
