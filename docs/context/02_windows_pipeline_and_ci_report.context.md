# 02 — Windows pipeline, real smoke checks and a CI report that can be read

| | |
| --- | --- |
| Iteration | 02 |
| Branch | `pr/2-windows-pipeline` |
| Pull request | [#4](https://github.com/auxfix/yt-dlp-ui/pull/4) — opened by hand by the repository owner on 2026-12-11 17:44 UTC; title and description written by the agent once `gh` existed |
| Commits | `2a6cf37` (the pipeline) → `f575ee4` → `323a976` → `97cc38f` → `0577858` → `a9c183e` (fixes, see "What went wrong") |
| Merged | fast-forward: `0577858` was `main` from 17:20 UTC; the whole branch landed with `b8aa5f8` at 18:22:37 UTC (GitHub shows #4 as merged) |
| CI | green on the heads `97cc38f` ([run 48830990885](https://github.com/auxfix/yt-dlp-ui/actions/runs/48830990885)), `0577858` ([run 48831612000](https://github.com/auxfix/yt-dlp-ui/actions/runs/48831612000)), `a9c183e` ([run 48838306008](https://github.com/auxfix/yt-dlp-ui/actions/runs/48838306008)); `main` at `0577858` ([run 48835127308](https://github.com/auxfix/yt-dlp-ui/actions/runs/48835127308)) |
| Requirements | US-5.3 (pipelines), US-6.2 (verifiable binaries) |

## Goal

Ship a Windows installer that a user downloads, double-clicks and runs —
engine included — and have CI *prove* that it installs and that the packaged
engine works, on every push.

## What was built

### The Windows job (`.github/workflows/ci.yml` → `windows`)

`runs-on: windows-latest` (Windows Server 2025 image, **Visual Studio 18 /
MSVC 14.5x**). Steps, in order:

1. `actions/checkout@v4`, `actions/setup-node@v4` (Node 22, npm cache),
   `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`.
2. `bash scripts/ci-step.sh npm-ci npm ci`
3. `bash scripts/ci-step.sh vitest npx vitest run`
4. `bash scripts/ci-step.sh cargo-test cargo test --manifest-path src-tauri/Cargo.toml`
5. `bash scripts/ci-step.sh fetch-engine bash scripts/fetch-engine.sh windows`
6. *Import code-signing certificate* (pwsh) — returns early unless
   `WINDOWS_CERTIFICATE` is set; otherwise decodes the base64 PFX, imports it
   into `Cert:\CurrentUser\My` and exports `TAURI_WINDOWS_THUMBPRINT`.
7. *Build NSIS installer*:
   `npm run tauri build -- --target x86_64-pc-windows-msvc --bundles nsis`,
   plus `--config {"bundle":{"windows":{"certificateThumbprint":…,
   "digestAlgorithm":"sha256","timestampUrl":"http://timestamp.digicert.com"}}}`
   when a certificate was imported.
8. `bash scripts/ci-step.sh smoke bash scripts/ci-smoke.sh windows`
9. `actions/upload-artifact@v4` → artifact **`dist-windows`**
   (`src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe`,
   14 days retention).
10. `./.github/actions/ci-report` with `if: always()`.

Every `run:` step that is not pwsh uses `shell: bash` — on Windows that is
Git-Bash, which has **no `unzip`** but does have `curl`, `sha256sum`, `cygpath`
and PowerShell.

`src-tauri/tauri.windows.conf.json` (added in iteration 04, same job) sets
`bundle.windows.nsis.installMode: "currentUser"` and the installer artwork.

### What the Windows smoke check proves (`scripts/ci-smoke.sh windows`)

| Check | How |
| --- | --- |
| the installer exists and is not a stub | `*-setup.exe` ≥ 50 000 000 bytes |
| it installs unattended, like a user would | `powershell -NoProfile -Command "Start-Process -FilePath '<exe>' -ArgumentList '/S' -PassThru -Wait; exit $p.ExitCode"` (NSIS silent mode) |
| it landed where the app expects | `$LOCALAPPDATA\yt-ui\yt-ui.exe` exists (per-user install; the Tauri NSIS template does `StrCpy $INSTDIR "$LOCALAPPDATA\${PRODUCTNAME}"`) |
| the packaged engine runs | `<install>\engine\yt-dlp.exe`, `ffmpeg.exe`, `ffprobe.exe`, `deno.exe` each print a version |
| the bundled FFmpeg is the license we promise | `ffmpeg -L` must say "either version 3 of the License" and the printed configuration must contain `--enable-gpl` and `--enable-version3`, and must not mention nonfree |

First green output (run 48831612000):

```
SMOKE windows: OK — yt-ui_0.0.1_x64-setup.exe (156 MB) installed → C:/Users/runneradmin/AppData/Local/yt-ui
yt-dlp: 2026.12.10.232943 ffmpeg: ffmpeg version N-129784-gdbae3e20a8-20261210 …
ffprobe: ffprobe version N-129784-gdbae3e20a8-20261210 … deno: deno 2.9.9 (stable, release, x86_64-pc-windows-msvc)
ffmpeg license: GPL-3.0-or-later (--enable-gpl --enable-version3, no nonfree)
```

With the version bump: `yt-ui_0.0.2_x64-setup.exe (156 MB)` (run 48842775341).

### The Linux smoke check (same script, `linux`)

The Linux job existed before; it only checked that files existed. Now:

1. `*.AppImage` and `*.deb` ≥ 50 MB.
2. `<AppImage> --appimage-extract` (no FUSE needed) into `target/smoke/squashfs-root`.
3. Run the four engine binaries from
   `squashfs-root/usr/lib/yt-ui/engine` — the path the mounted AppImage
   resolves at runtime.
4. `sudo apt-get install -y <deb>`; `/usr/bin/yt-ui` must exist.
5. Run the engine again from the installed location `/usr/lib/yt-ui/engine`.
6. The ffmpeg license check.

```
SMOKE linux: OK — yt-ui_0.0.2_amd64.AppImage (294 MB) yt-ui_0.0.2_amd64.deb (235 MB) AppImage → squashfs-root
yt-dlp: 2026.12.10.232943 … ffmpeg license: GPL-3.0-or-later (…) deb → /usr/bin/yt-ui yt-dlp: …
```

### `scripts/ci-step.sh` — one wrapper around every CI step

```bash
bash scripts/ci-step.sh <name> <command> [args…]
```

- Runs the command with `2>&1 | tee "$CI_REPORT_DIR/<name>.log"` and returns
  the command's own exit code (`PIPESTATUS[0]`).
- Appends one line to `$GITHUB_STEP_SUMMARY`: `- ✅ <name> — ok (12s)` or
  `- ❌ <name> — FAILED (exit 3, 12s)` followed by the last 40 log lines.
- On failure writes `$CI_REPORT_DIR/<name>.fail`: the last
  `CI_STEP_TAIL` (default 200) log lines in a code block. That file is what
  the report job shows first.
- The report directory: `CI_REPORT_DIR`, else `$RUNNER_TEMP/ci-report`, else
  `/tmp/ci-report`; backslashes in `RUNNER_TEMP` (`D:\a\_temp`) are turned
  into forward slashes because bash misreads them.

### `.github/actions/ci-report` — the job's last step

Composite action, inputs `name` and `status`, always `if: always()`:

1. Computes the same directory, writes `<dir>/.status` (the job status), adds
   `CI_REPORT_DIR` to `$GITHUB_ENV` and a line to the step summary.
2. `actions/upload-artifact@v4` → artifact `ci-report-<name>` with
   `include-hidden-files: true` (without it the `.status` dotfile is dropped
   and every job shows as "unknown") and `if-no-files-found: ignore`.

### The `CI report` job (`report`)

`needs` every other job, `if: always()`, `permissions: contents: write`:

1. `actions/checkout@v4`, `actions/download-artifact@v4` with
   `pattern: ci-report-*` into `ci-report/` (one sub-directory per artifact).
2. Writes `ci-report/index.md`: run link, commit, ref, event, time and a table
   `job | result | report`, with a link to `ci-report-<job>/index.md`.
3. Writes each `ci-report-<job>/index.md`: status, list of step logs with
   sizes, then every `.fail` file in full.
4. Publishes to the **`ci-report` branch** with a throwaway index, so the
   working tree is never touched:

   ```
   ci-report/index.md                    ← newest run
   ci-report/ci-report-<job>/…           ← its step logs
   ci-report/history/<run-id>/…          ← the previous 30 runs
   ```

   Read it with
   `git fetch origin ci-report && git show FETCH_HEAD:ci-report/index.md`.
   Root = newest run keeps that command stable; `history/` exists because two
   runs in flight overwrote each other (see below). A re-run of the same run
   id replaces its own entry; the 31st oldest is pruned.

Why a branch: step summaries are private without a token
(`output.summary: null`), and logs need repo admin. A git branch is readable
by anyone and by the dev machine over the existing SSH remote.

### `scripts/fetch-engine.sh` — one fetcher for every OS

`bash scripts/fetch-engine.sh [linux|windows|macos]` (default: this OS) fills
`src-tauri/engine/` with exactly the four files the app bundles — `yt-dlp`,
`ffmpeg`, `ffprobe`, `deno` (`.exe` on Windows) — and nothing else.

| Component | Linux | Windows | macOS |
| --- | --- | --- | --- |
| yt-dlp nightly | `yt-dlp_linux` → `yt-dlp` | `yt-dlp.exe` | `yt-dlp_macos` → `yt-dlp` (already universal) |
| checksum | `SHA2-256SUMS` | same | same |
| ffmpeg + ffprobe | `yt-dlp/FFmpeg-Builds` `ffmpeg-master-latest-linux64-gpl.tar.xz` | `…-win64-gpl.zip` | [ffmpeg.martin-riedl.de](https://ffmpeg.martin-riedl.de) release zips (see iteration 03) |
| checksum | `checksums.sha256` | same | `<final-url>.sha256` per zip |
| deno | `deno-x86_64-unknown-linux-gnu.zip` | `deno-x86_64-pc-windows-msvc.zip` | `deno-aarch64-apple-darwin.zip` + `deno-x86_64-apple-darwin.zip`, joined with `lipo` |
| checksum | `<asset>.sha256sum` | same | same |

Rules built into the script:

- **No binary without a checksum.** `verify <file> <sums> <asset>` looks the
  digest up by asset name; a file that carries a single digest and no name is
  accepted only if it really holds just one digest. A mismatch is a hard
  failure. There is deliberately no "first line of the file" fallback.
- `fetch()` uses `curl -fsSL --retry 5 --retry-delay 2 --retry-all-errors -o`:
  upstreams answer 404/429/5xx for a few seconds while a release is published
  or when they rate-limit.
- Extraction: `unzip`, else 7-Zip (given a Windows path via `cygpath -m`,
  because Git-Bash has no `unzip`), else Windows' own `tar.exe`.
- Archives are unpacked in a `mktemp -d` work directory, never in
  `src-tauri/engine/`.
- `rm -f "$dest/ffplay" "$dest/ffplay.exe"` at the end: ffplay is deliberately
  not bundled (licensing) and an older fetch left a 170 MB copy behind.
- bash 3.2 compatible (macOS `/bin/bash`): no associative arrays, no
  `mapfile`, no `${x,,}`; shebang `#!/usr/bin/env bash` and CI calls `bash …`
  explicitly because Ubuntu's `/bin/sh` is dash.

### Rust changes

- `downloader::runner_tests` is `#[cfg(all(test, unix))]`: its fixtures are
  POSIX shell scripts; without the gate `cargo test` did not build on Windows.
- `env_default_if_absent` (WebKitGTK Wayland workaround) is
  `#[cfg_attr(not(target_os = "linux"), allow(dead_code))]`.
- `engine::layout_tests` fixtures use `health::binary_name` (`.exe` on
  Windows) — see "What went wrong".
- `.gitattributes`: `* text=auto eol=lf` plus binary markers for
  png/ico/icns/jpg/bmp, so a Windows checkout cannot break the shell scripts.

## Why it is built this way

- **Smoke the package, not the build tree.** The question that matters is
  "does the thing a user downloads contain a working engine in the place the
  app looks for it". Running the engine from the extracted AppImage, the
  installed `.deb` and the silently installed Windows layout answers it; a
  green `cargo test` does not.
- **One wrapper, one report branch.** Every alternative needed a token:
  job summaries are invisible, logs need admin, annotations carry one line
  at most. `ci-step.sh` + `ci-report` costs one composite action and one job
  and gives full logs to anyone with `git`.
- **Checks that only a runner can disprove were still written defensively**:
  every claim in the smoke script that could be checked on Linux was
  (the helper functions were exercised against the local engine set with fake
  GPLv2 / nonfree / crashing binaries).

## What went wrong — every failed run, in order

| # | Where | Symptom | Cause | Fix |
| --- | --- | --- | --- | --- |
| 1 | `2a6cf37` → run 48813964945 (and PR 3's first push, run 48815117141) | the run was named `.github/workflows/ci.yml`, failed instantly, had no jobs and no report | `env: CI_REPORT_DIR: ${{ runner.temp }}/ci-report` at workflow level — that level only knows `github`/`secrets`/`inputs`/`vars` | the directory is derived from `$RUNNER_TEMP` inside `ci-step.sh` and the action (`f575ee4`) |
| 2 | `f427831` → run 48825886770 | run parsed ("CI") but **every** job failed within a minute: `Unrecognized named-value: 'job'` | the action's input `description` was `The job's final status (\`${{ job.status }}\`)` — descriptions are evaluated too, with `github`/`inputs`/`vars` only, and an unknown context invalidates the whole manifest | plain-text description (`f575ee4`) |
| 3 | local test of the smoke helpers | `ffmpeg failed: Unrecognized option '-version'` | ffmpeg and ffprobe take `-version`; yt-dlp and deno take `--version` | per-binary flag (`f575ee4`) |
| 4 | same | would have died of SIGPIPE | `--version \| head -1` under `pipefail`: the tools write their banner line by line | `capture()` takes the whole output (CR stripped) and the first line is cut afterwards (`f575ee4`) |
| 5 | `f575ee4` → run 48828115289 | Linux green, Windows "Process completed with exit code 101" | two causes at once: layout-test fixtures named `ffmpeg` where Windows needs `ffmpeg.exe`; and cmake-rs 0.1.54 panics inside aws-lc-sys's build script: *"Visual studio version detected but this crate doesn't know how to generate cmake files for it"* (the runner's Visual Studio 18) | `323a976` (fixtures) and `97cc38f` (`cargo update -p cmake` → 0.1.58) |
| 6 | `323a976` → run 48829568863 | still exit 101 on Windows | the cmake crate (the only cause left) | `97cc38f` → first fully green run |
| 7 | every report | per-job heading said "unknown" | `actions/upload-artifact` skips dotfiles by default, so `.status` never reached the report job | `include-hidden-files: true` (`a9c183e`) |
| 8 | 17:57 UTC | the macOS failure report of run 48828122517 was overwritten 24 s after it was published by the next run's report and lost | the branch held a single report | `history/<run-id>/` keeps the last 30 (`0577858`) |
| 9 | Windows smoke note | `installed → C:\Users\runneradmin\AppData\Local/yt-ui` | `LOCALAPPDATA` uses backslashes, the script appends `/yt-ui` | normalised in the note (`a9c183e`) |

Two of these could not have been found anywhere but on a runner (1, 2, 5);
two were found by running the helpers locally (3, 4). The annotation text for
5 was only "exit code 101" — the real cause was in the report's
`cargo-test.log`, which is why the report exists.

## Evidence

| Commit | Run | Result |
| --- | --- | --- |
| `2a6cf37` | 48813964945 | invalid workflow (no jobs) |
| `f427831` | 48825886770 | all jobs fail loading the action |
| `5adb0f0` / `f575ee4` | 48828115289 | Linux ✅, Windows ❌ (exit 101) |
| `323a976` | 48829568863 | Windows ❌ (exit 101) |
| `97cc38f` | 48830990885 | ✅ all |
| `0577858` | 48831612000 | ✅ all |
| `a9c183e` | 48838306008 (push), 48839675929 (pull request) | ✅ all |
| `main` @ `0577858` | 48835127308 | ✅ all |

Local evidence: `fetch-engine.sh linux` run three times (normal, with `unzip`
hidden to exercise the 7-Zip branch, and as a copy under a fake root);
`verify()` exercised with eight checksum-file shapes (named entry, `*` prefix,
uppercase hex, digest-only, digest-only with CRLF, asset missing among 400
entries, two digests without the name, wrong digest, no digest at all);
smoke helpers exercised against the real engine and four fake ffmpeg builds
(GPLv2 text, nonfree, missing `--enable-version3`, crashing) — all rejected
with the intended message.

## How to work with it

- Read a run: `gh run view <id> --log-failed`, or
  `gh run view <id> --json jobs --jq '.jobs[] | "\(.conclusion) \(.name)"'`.
  Without `gh`: the annotations endpoint and the `ci-report` branch
  (`CONTEXT.md` §11.6).
- A run named after the workflow **file path** never parsed — see row 1/2.
- Add a pipeline job by copying an existing bundle job; always end with the
  `ci-report` action, add the job to the `report` job's `needs` and `RESULTS`.
- Change a smoke check → run its helpers locally first (the engine set in
  `src-tauri/engine/` is enough), because one iteration costs 10–30 minutes.
- `cargo test` on Windows is part of this job: fixtures must not need a POSIX
  shell and must name binaries through `health::binary_name`.
- `ubuntu-22.04` is pinned on purpose for the Linux jobs (oldest supported
  image → widest glibc reach). Do not "upgrade" it casually.

## Left open

- The graphical app is not launched on Windows by CI; only the packaged
  engine is exercised. → hand test (`CONTEXT.md` §13.1).
- The installer is unsigned → SmartScreen warning; hook is wired.
- `actions/checkout@v4`, `setup-node@v4`, `upload-artifact@v4`,
  `download-artifact@v4` warn about Node 20 (forced onto Node 24 for now).

Next: [03 — macOS universal DMG pipeline](03_macos_universal_dmg_pipeline.context.md).
