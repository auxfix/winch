# 03 — macOS universal DMG pipeline

| | |
| --- | --- |
| Iteration | 03 |
| Branch | `pr/3-macos-pipeline` |
| Pull request | [#3](https://github.com/auxfix/yt-dlp-ui/pull/3) — opened by hand by the repository owner on 2026-12-11 17:44 UTC; title and description written by the agent |
| Commit | `2856a13` — `ci(macos): universal DMG pipeline (ad-hoc signed, signing hooks wired)` (one commit, amended repeatedly while the pipeline was being brought to green) |
| Merged | fast-forward, on `main` as part of `b8aa5f8`, 18:22:37 UTC |
| CI | green on the head: [run 48838490791](https://github.com/auxfix/yt-dlp-ui/actions/runs/48838490791) — all six jobs, macOS 17:38:24 → 17:54:02 UTC |
| Artifact | `yt-ui_0.0.2_universal.dmg`, 253 MB (242 MiB), Apple Silicon + Intel |
| Requirements | US-5.3, US-6.2 |

## Goal

One macOS download that works on both kinds of Mac, contains the whole engine
and is verified by CI on a real Mac on every push.

## The macOS job (`.github/workflows/ci.yml` → `macos`)

`runs-on: macos-latest` (arm64). Steps:

1. `actions/checkout@v4`, `actions/setup-node@v4`, `dtolnay/rust-toolchain@stable`
   with `targets: aarch64-apple-darwin,x86_64-apple-darwin`,
   `Swatinem/rust-cache@v2`.
2. `command -v nasm > /dev/null || brew install nasm` — aws-lc-sys (rustls TLS
   backend) needs NASM for the x86_64 slice of the universal build.
3. `npm ci`, `npx vitest run`, `cargo test --manifest-path src-tauri/Cargo.toml`
   (all through `ci-step.sh`).
4. `bash scripts/fetch-engine.sh macos`.
5. *Configure Apple signing*: exports each `APPLE_*` variable that is set to
   `$GITHUB_ENV` (the build runs in a later step, so `env:` of this step
   would not reach it).
6. `npm run tauri build -- --target universal-apple-darwin --bundles dmg`.
7. *Ad-hoc sign the DMG* when no `APPLE_SIGNING_IDENTITY` exists:
   `codesign --force --sign - <dmg>`.
8. `bash scripts/ci-smoke.sh macos`.
9. `actions/upload-artifact@v4` → **`dist-macos`**
   (`src-tauri/target/universal-apple-darwin/release/bundle/dmg/*.dmg`).
10. `ci-report`.

`src-tauri/tauri.macos.conf.json`:

```json
{ "bundle": { "macOS": { "minimumSystemVersion": "12.0", "signingIdentity": "-" } } }
```

Tauri signs the app ad-hoc (`-`) and writes `LSMinimumSystemVersion` 12.0; it
also sets `MACOSX_DEPLOYMENT_TARGET` for the Rust build, so the main binary
declares 12.0 as well.

## Where the macOS engine comes from — and why

yt-dlp's own FFmpeg-Builds publishes **no macOS binaries**, so ffmpeg and
ffprobe needed a new source. Candidates examined on 2026-12-11:

| Source | Verdict |
| --- | --- |
| `yt-dlp/FFmpeg-Builds` | no macOS assets |
| `eugeneware/ffmpeg-static` | **rejected**: its macOS builds are `--enable-nonfree` — not redistributable, and against `AGENTS.md` rule 6 |
| **[ffmpeg.martin-riedl.de](https://ffmpeg.martin-riedl.de)**, release channel | **chosen** |

What was verified about the chosen builds — from the binaries themselves, not
from the web page (downloaded to Linux and inspected with `strings`,
`llvm-objdump --macho`, `llvm-lipo`):

- Configuration (embedded): `--enable-gpl --enable-version3`, no
  `--enable-nonfree`, no `libfdk-aac` → **GPL-3.0-or-later**, same as the
  Linux/Windows builds.
- Linked libraries: `/usr/lib/libbz2.1.0.dylib`, `libc++.1.dylib`,
  `libiconv.2.dylib`, `libobjc.A.dylib`, `libSystem.B.dylib` — nothing outside
  macOS.
- `LC_BUILD_VERSION`: `minos 12.0` on **both** slices (sdk 12.3 for arm64,
  13.1 for amd64). This is why the app says macOS 12, not 11.
- `LC_CODE_SIGNATURE` present in every slice; the site states "macOS binaries
  are signed (zip and installer) and notarized (installer)".
- Version: FFmpeg **9.1** (`ffmpeg version 9.1-https://www.martin-riedl.de`).

deno: `deno-aarch64-apple-darwin.zip` + `deno-x86_64-apple-darwin.zip`, both
`minos 12.0`, both signed, joined with `lipo -create`.
yt-dlp: `yt-dlp_macos` is already universal (x86_64 slice: the older
`LC_VERSION_MIN_MACOSX` with `version 10.13`; arm64 slice: `LC_BUILD_VERSION`
with `minos 11.0`).

URLs: `https://ffmpeg.martin-riedl.de/redirect/latest/macos/<arm64|amd64>/release/<ffmpeg|ffprobe>.zip`
redirects to `/download/macos/<arch>/<build-id>_9.1/<tool>.zip`; the checksum
is **`<final-url>.sha256`** — next to the final file, *not* next to the
redirect URL (appending `.sha256` to the redirect is a 404).

> ⚠️ The site's own timeline: *"starting January 2027: no more release builds
> for macOS Intel"* (snapshot builds continue). The Intel slice will then be
> frozen until a new source exists. Tracked in `CONTEXT.md` §13.4.

## Evidence — what the macOS smoke check proves (`scripts/ci-smoke.sh macos`)

| Check | How |
| --- | --- |
| the DMG exists and is not a stub | `*.dmg` ≥ 50 000 000 bytes |
| the image is intact | `hdiutil verify` |
| it mounts | `hdiutil attach -nobrowse -readonly -mountpoint target/smoke/mnt` (a fixed mount point) |
| the app is on it | `yt-ui.app/Contents/MacOS/yt-ui` |
| everything is universal | `lipo -info` on the main binary and on yt-dlp, ffmpeg, ffprobe, deno must report `x86_64` and `arm64` |
| none needs a newer macOS than the bundle claims | `LSMinimumSystemVersion` from `Info.plist` is the floor; `vtool -show-build` per binary gives each slice's deployment target; the highest must not exceed the floor |
| the bundle's signature verifies | `codesign --verify --deep --strict yt-ui.app` |
| the engine runs from the bundle | yt-dlp/ffmpeg/ffprobe/deno executed from `Contents/Resources/engine` |
| the FFmpeg license | the same `ffmpeg -L` check as on Linux and Windows |

First green output (run 48838490791, version still 0.0.1 at that commit):

```
SMOKE macos: OK — yt-ui_0.0.1_universal.dmg (253 MB) hdiutil verify: passed
app + 4 engine binaries: universal (x86_64 + arm64)
yt-ui: macOS 12.0+  yt-dlp: macOS 11.0+  ffmpeg: macOS 12.0+  ffprobe: macOS 12.0+  deno: macOS 12.0+
declared minimum: macOS 12.0  codesign --verify --deep --strict: passed
yt-dlp: 2026.12.10.232943  ffmpeg: ffmpeg version 9.1-https://www.martin-riedl.de …
deno: deno 2.9.9 (stable, release, aarch64-apple-darwin)
ffmpeg license: GPL-3.0-or-later (--enable-gpl --enable-version3, no nonfree)
```

## Signing hooks (wired, untested — there are no certificates)

| Secret | Effect |
| --- | --- |
| `APPLE_CERTIFICATE` (base64 `.p12`), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` | Tauri imports the certificate and signs the app with that identity |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | Tauri also notarizes and staples |

Without them the app and the DMG are ad-hoc signed; Gatekeeper shows "Apple
could not verify yt-ui is free of malware" once (Privacy & Security → Open
anyway, or `xattr -cr /Applications/yt-ui.app`).

## What went wrong — every failed attempt, in order

| # | Where | Symptom | Cause | Fix |
| --- | --- | --- | --- | --- |
| 1 | `95ddd6a` → run 48815117141 | invalid workflow | iteration 02, row 1 (shared `ci.yml`) | `b120386` |
| 2 | local research | `…/redirect/latest/…/ffmpeg.zip.sha256` → 404 | the checksum sits next to the final URL | resolve the redirect first (`curl -w '%{redirect_url}'`) |
| 3 | local research, repeated probes | `HEAD` on the redirect answers 404 about half the time; a burst of requests gets 404s for a few seconds | two back-ends behind the redirect, one of which rejects HEAD; rate limiting | resolve with a **GET that does not follow** the redirect, `--retry-all-errors`, and `sleep 1` between downloads (`2856a13`) |
| 4 | `e79de7e` → macOS job of run 48828122517 | failed after 8 min 41 s, "exit code 1"; its report was overwritten and lost (iteration 02, row 8) | never proven; the same code failed later on the vtool parse | — |
| 5 | `d6d3e52` → macOS job of run 48833639644 (report kept under `ci-report/history/48833639644/`) | `SMOKE macos: FAIL — yt-ui needs macOS 1267.0, above the declared minimum 12.0` | `vtool -show-build` prints `version` in every load-command block; inside `LC_BUILD_VERSION` it is the **linker's** version (`LD 1267.x`). The awk took every `version` line | block-aware awk: `minos` in `LC_BUILD_VERSION`, `version` in `LC_VERSION_MIN_MACOSX` only (`2856a13`) |
| 6 | first design | mount point never found | parsing `hdiutil attach` output for `/Volumes/` does not work with `-mountrandom` | fixed `-mountpoint target/smoke/mnt` |
| 7 | runs 48831621276 and 48835082650 — two of the three attempts at `73a9395` | macOS job **cancelled**: "The job was not acquired by Runner of type hosted even after multiple attempts" | GitHub's arm64 runner capacity — around 17:00 UTC only one of three attempts got a runner | not a code problem; at the time retried by pushing throwaway branches at the same SHA, later with `gh run rerun <id> --failed` |

What the first real macOS run *did* prove before failing on row 5: every
checksum verifies on a Mac, the fetch produces the four universal binaries
with byte-for-byte the same sizes as the Linux dry-run (`deno` 186 793 072,
`ffmpeg` 162 203 152, `ffprobe` 161 798 832, `yt-dlp` 37 503 488 bytes),
`cargo test` passes 77/77 on macOS, and Tauri builds and ad-hoc-signs the
universal DMG (242 MiB) and skips notarization as designed.

## Why it is built this way

- **One universal DMG** instead of two downloads: users do not know which
  chip they have. `yt-dlp_macos` is already universal; ffmpeg, ffprobe and
  deno are joined with `lipo` at fetch time, so the app bundles exactly four
  engine files like everywhere else.
- **The floor follows the binaries.** Claiming macOS 11 while shipping a
  binary that declares 12.0 would be a lie in `Info.plist`; the smoke check
  now fails if any bundled binary needs more than the bundle claims, so the
  two can never drift apart silently.
- **Ad-hoc, honestly unsigned.** No certificates exist; the alternatives
  (waiting for a paid Apple Developer account, or shipping an unsigned Mach-O
  that Apple Silicon refuses to run) were worse. The hooks are in place.

## How to work with it

- Validate macOS-side logic on Linux first: `llvm-lipo` stands in for `lipo`,
  `llvm-objdump --macho --arch=all --private-headers` shows the same
  load-command blocks as `vtool`. The macOS branch of `fetch-engine.sh` runs
  unchanged on Linux from a copy with `lipo` → `llvm-lipo`.
- Do not use `HEAD` against ffmpeg.martin-riedl.de.
- When the macOS job is *cancelled* (not failed), re-run it:
  `gh run rerun <run-id> --failed`. Do not change code.
- A new macOS engine source needs: a checksum file, GPL-3.0-or-later
  (no nonfree), both architectures, and `minos` ≤ the declared floor — or
  raise `minimumSystemVersion` together with README/notes.
- Intel release builds end in January 2027 → `CONTEXT.md` §13.4.

## Left open

- The windowed app was never launched on a Mac (Apple Silicon or Intel) by a
  human; CI proves the packaged engine, not the GUI.
- Notarization is untested (no account).
- Intel ffmpeg source after January 2027.

Next: [04 — Licensing correction, docs, icon, release job, v0.0.2](04_licensing_docs_icon_release_v0.0.2.context.md).
