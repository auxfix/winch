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

# brand values come from the single source of truth (node is preinstalled on
# all three runner images); nothing in here hard-codes the app name
brand_field() {
  node -p "require(process.argv[1])[process.argv[2]]" "$root/brand/brand.json" "$1"
}
product=$(brand_field productName)
slug=$(brand_field slug)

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
    # mounted app resolves it: an engine directory under usr/lib — the
    # bundler's exact layout is discovered here, not guessed
    rm -rf "$target/smoke"
    mkdir -p "$target/smoke"
    (cd "$target/smoke" && "$appimage" --appimage-extract > extract.log 2>&1) \
      || fail "AppImage --appimage-extract failed: $(tail -n 5 "$target/smoke/extract.log")"
    notes+=("AppImage → squashfs-root")
    engine_dir=$(find "$target/smoke/squashfs-root/usr/lib" -type d -name engine -print -quit)
    [ -n "$engine_dir" ] || fail "no engine directory under usr/lib in the extracted AppImage"
    run_engine "$engine_dir"
    check_ffmpeg_license "$engine_dir"
    notes+=("AppImage engine → ${engine_dir#"$target/smoke/squashfs-root/"}")
    # install the deb and run the engine from the installed location; the
    # package name and its files are read from the package itself
    sudo apt-get install -y "$deb" > "$target/smoke/apt.log" 2>&1 \
      || fail "deb install failed: $(tail -n 5 "$target/smoke/apt.log")"
    pkg=$(dpkg-deb -f "$deb" Package)
    deb_bin=$(dpkg -L "$pkg" | grep '^/usr/bin/' | head -n 1 || true)
    [ -n "$deb_bin" ] || fail "the $pkg package ships no /usr/bin binary"
    [ -x "$deb_bin" ] || fail "$deb_bin not installed (or not executable)"
    notes+=("deb → $deb_bin")
    deb_engine=$(dpkg -L "$pkg" | grep '/engine/' | head -n 1 || true)
    [ -n "$deb_engine" ] || fail "the $pkg package ships no engine directory"
    run_engine "$(dirname "$deb_engine")"
    check_ffmpeg_license "$(dirname "$deb_engine")"
    ;;
  windows)
    target_os=windows
    exe=$(ls "$target"/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe) || fail "no NSIS installer"
    check "$exe"
    # /S = silent, per-user install (no elevation), like an unattended user
    powershell -NoProfile -Command \
      "\$p = Start-Process -FilePath '$(cygpath -w "$exe")' -ArgumentList '/S' -PassThru -Wait; exit \$p.ExitCode" \
      || fail "silent install failed"
    # per-user NSIS install: %LOCALAPPDATA%\<productName>\<slug>.exe
    installed="$LOCALAPPDATA/$product"
    [ -f "$installed/$slug.exe" ] || fail "$installed/$slug.exe missing after install"
    notes+=("installed → ${installed//\\//}/$slug.exe")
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
    # a fixed mount point: the DMG name is not known here and a parsed
    # `hdiutil attach` listing is easy to misread
    mountpoint="$target/smoke/mnt"
    mkdir -p "$mountpoint"
    hdiutil attach -nobrowse -readonly -mountpoint "$mountpoint" "$dmg" \
      > "$target/smoke-hdiutil.log" 2>&1 \
      || fail "could not mount the DMG: $(tail -n 5 "$target/smoke-hdiutil.log")"
    app="$mountpoint/$product.app"
    [ -d "$app" ] || fail "$product.app is not on the DMG"
    main="$app/Contents/MacOS/$slug"
    engine="$app/Contents/Resources/engine"
    binaries=("$main" "$engine/yt-dlp" "$engine/ffmpeg" "$engine/ffprobe" "$engine/deno")
    # everything the app launches must carry both slices...
    for bin in "${binaries[@]}"; do
      archs=$(lipo -info "$bin" 2>&1) || fail "lipo failed on $bin"
      case "$archs" in
        *x86_64*arm64*|*arm64*x86_64*) ;;
        *) fail "$(basename "$bin") is not universal: $archs" ;;
      esac
    done
    notes+=("app + 4 engine binaries: universal (x86_64 + arm64)")
    # ...and none may need a newer macOS than the bundle declares. vtool
    # prints one block per load command and slice. The deployment target is
    # `minos` in LC_BUILD_VERSION and `version` in the older
    # LC_VERSION_MIN_MACOSX (the x86_64 slice of yt-dlp still uses it) — the
    # `version` inside a build-version block is the linker's own version
    # (LD 1267.x), which the first macOS run read as "needs macOS 1267.0".
    floor=$(/usr/libexec/PlistBuddy -c 'Print :LSMinimumSystemVersion' "$app/Contents/Info.plist") \
      || fail "LSMinimumSystemVersion missing from Info.plist"
    for bin in "${binaries[@]}"; do
      build=$(vtool -show-build "$bin") || fail "vtool failed on $bin"
      needs=$(printf '%s\n' "$build" | awk '
        /^ *cmd LC_BUILD_VERSION$/      { want = "minos"; next }
        /^ *cmd LC_VERSION_MIN_MACOSX$/ { want = "version"; next }
        /^ *cmd /                       { want = ""; next }
        want != "" && $1 == want        { print $2; want = "" }' \
        | sort -t . -k1,1n -k2,2n -k3,3n | tail -n 1)
      [ -n "$needs" ] || fail "no deployment target reported for $(basename "$bin")"
      newest=$(printf '%s\n%s\n' "$needs" "$floor" | sort -t . -k1,1n -k2,2n -k3,3n | tail -n 1)
      [ "$newest" = "$floor" ] || fail "$(basename "$bin") needs macOS $needs, above the declared minimum $floor"
      notes+=("$(basename "$bin"): macOS $needs+")
    done
    notes+=("declared minimum: macOS $floor")
    signed=$(codesign --verify --deep --strict "$app" 2>&1) \
      || fail "codesign --verify --deep --strict rejected the app bundle: $(printf '%s' "$signed" | tail -n 4)"
    notes+=("codesign --verify --deep --strict: passed")
    run_engine "$engine"
    check_ffmpeg_license "$engine"
    hdiutil detach "$mountpoint" -quiet
    ;;
  *)
    fail "unknown os: $os"
    ;;
esac

echo "SMOKE $os: OK — ${notes[*]}"
