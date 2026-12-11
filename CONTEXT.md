# yt-ui — Project Context & Handoff

> **Purpose of this file:** everything another AI assistant (or human) needs to
> continue work on this project without re-deriving it. Written 2026-12-09,
> immediately after the first successful release (v0.0.1).
> For agent operating rules see [`AGENTS.md`](AGENTS.md); for locked product
> decisions see [`PLAN.md`](PLAN.md); for setup see [`README.md`](README.md).

---

## 1. Snapshot (current state)

| Item | Value |
| --- | --- |
| Version | **0.0.1** (in `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, lockfiles — keep all equal) |
| Git HEAD | `c9d3028` on `main`, tagged **`v0.0.1` (annotated, with description)** |
| Remote | `git@github.com:auxfix/yt-dlp-ui.git` (**SSH**, switched from HTTPS so pushes are non-interactive) |
| Release | **PUBLISHED**: https://github.com/auxfix/yt-dlp-ui/releases/tag/v0.0.1 — `yt-ui_0.0.1_amd64.AppImage` (281 MB) + `yt-ui_0.0.1_amd64.deb` (224 MB), notes from `.github/release-notes/v0.0.1.md` |
| CI | green (CI #4, Release #4 both success) |
| Tests | cargo **71/71**, vitest **34/34**, `cargo clippy --all-targets` clean, `tsc` clean |
| OS targets | Linux first-class (released); Windows code-safe but **release pipeline deferred** |

---

## 2. What this project is

**yt-ui** is a small desktop GUI wrapping [yt-dlp](https://github.com/yt-dlp/yt-dlp)
for downloading YouTube videos and mp3s. Personal-use MVP that became a public
repo: paste a URL → pick mp3/video → live progress → file lands in the save
folder. The installer is **plug-and-play**: the whole engine set (yt-dlp
nightly, ffmpeg, ffprobe, deno) is bundled inside; nothing else to install.

Core UX flows:
- **Download tab**: URL input, mp3/video pills, live % / speed / ETA, live
  engine log (warnings/retries stream in real time), cookie-fallback banner.
- **History tab**: passive list of past downloads (✅/✖, mode icon, time).
- **Settings tab**: save path, cookie source (Chrome | None | cookies.txt
  file), engine override + version + "Update engine" (nightly → app-data).
- **Preflight**: on launch a health check verifies engine/ffmpeg/ffprobe/deno
  (including a `--version` identity probe — a file that exists but isn't
  yt-dlp is rejected); missing components block Download with fix hints.

---

## 3. Tech stack

- **Tauri v2** (Rust backend, system webview: WebKitGTK on Linux / WebView2 on Windows)
- **React 19 + TypeScript + Vite 8** (frontend; no router, no state lib — plain hooks)
- **vitest + Testing Library** (frontend tests, jsdom)
- **cargo test** (Rust unit tests live beside the code in `src-tauri/src/*.rs`)
- **reqwest 0.13 (blocking + default-tls/rustls)** for the engine updater
- Rust **edition 2024**; local toolchain rustc 1.93.1 (CI uses `stable`)
- Node 22

---

## 4. Repo map

```
src/                        React frontend
  App.tsx                   shell: topbar (brand + theme toggle), segmented tabs,
                            panels (ALL tabs stay mounted — in-flight state survives
                            switching), preflight banner, footer
  main.tsx                  imports App.css (was a real bug once: stylesheet unwired)
  App.css                   the whole design system (dark-first + [data-theme=light])
  components/
    DownloadTab.tsx         URL/mode/download UI, progress (throttled), engine log,
                            error + cookie-banner flows
    HistoryTab.tsx          history list; refetches on `active` prop flip
    SettingsTab.tsx         settings draft, cookie source, engine override/update
tests/                      vitest suites (app shell, download tab, history, cookie flow)
src-tauri/
  src/lib.rs                commands, DownloadEvent enum, engine resolution,
                            AppState, run() + kill-child-on-exit
  src/downloader.rs         build_args, progress/error/final-file parsers,
                            run_engine / run_engine_tracked (subprocess runner)
  src/engine.rs             resolution chain: user (app-data) > bundled > PATH
  src/health.rs             preflight: existence + exec-bit + --version identity probe
  src/history.rs            JSON history store (atomic writes, 200-entry cap)
  src/settings.rs           JSON settings store (atomic writes)
  src/updater.rs            nightly yt-dlp fetch: .part + verify + atomic rename
  engine/                   FETCHED binaries — gitignored except README.txt
                            (README.txt keeps the `engine/*` resource glob alive;
                            see §11 quirk #4). Contains dead-weight ffplay — delete.
  tauri.conf.json           window, resources: ["engine/*"], csp: null
  capabilities/default.json core:default + dialog:default (opener removed)
scripts/fetch-engine.sh     engine fetcher (BASH — see quirk #2)
.github/workflows/ci.yml    push/PR gates: vitest+build, cargo test+clippy -D warnings
.github/workflows/release.yml  tag-driven (v*): gates → fetch → build appimage+deb →
                            notes (template + auto) → idempotent release create/edit
.github/release-notes/      per-tag hand-crafted release notes (v0.0.1.md exists)
licenses/                   gpl-2.0.txt, deno-MIT.txt
LICENSE                     MIT (yt-ui's own code)
THIRD-PARTY-LICENSES.md     full attribution + GPL source-availability offer
PLAN.md                     locked product decisions (v1 scope)
CONTEXT.md                  ← this file
```

---

## 5. Commands

```bash
# frontend
npm install
npm run dev                  # vite only (browser; Tauri APIs absent — guard mentally)
npm run build                # tsc + vite build (the typecheck gate)
npx vitest run               # frontend tests (34)
npx tsc --noEmit             # types only

# backend (from src-tauri/)
cargo test                   # 71 tests
cargo clippy --all-targets   # must stay warning-free (CI uses -D warnings)

# app
bash scripts/fetch-engine.sh linux     # engine binaries (one per build OS)
npm run tauri dev             # dev app (engine = bare yt-dlp on PATH)
npm run tauri build           # local bundles (AppImage + deb with --bundles)

# release (see README "Releases" for the full flow)
# 1. bump version in package.json, src-tauri/tauri.conf.json, src-tauri/Cargo.toml
# 2. npm install (sync package-lock), cargo check in src-tauri (sync Cargo.lock)
# 3. optional: .github/release-notes/vX.Y.Z.md for a hand-crafted description
# 4. commit → git tag -a vX.Y.Z -m "..." → git push && git push -f origin vX.Y.Z
#    (annotated tag; force only when re-pointing an existing tag)
```

---

## 6. Locked decisions (do not re-litigate silently)

From `PLAN.md` + this project's history:

1. **Tauri v2**, React+Vite+TS frontend.
2. **Engine delivery = bundled** in the installer; "Update engine" downloads
   the newest **nightly** into app-data, which **overrides** the bundled copy.
   Bundled = baseline, app-data = fresher override.
3. **Cookies optional**: Chrome store by default → on cookie-shaped failure,
   retry **exactly once** without cookies → then surface the failure with the
   cookies.txt picker banner. Settings expose chrome | none | file.
4. **One download at a time**; Download disabled while running. **No cancel in
   v1** (stuck download = quit app; exit now kills the child — see §7 P1-4).
5. Video capped ≤1080p (`-S res:1080`); mp3 = yt-dlp default preset;
   `--impersonate chrome`; filename template `{title}`.
6. **Linux first for releases; Windows code-safe but pipeline deferred.**
7. **Licensing**: app code MIT; bundled ffmpeg/ffprobe are **GPL-2.0-or-later**
   (`-gpl` builds) run as **separate processes**; ffplay **excluded from
   bundles on purpose**; deno MIT; yt-dlp Unlicense. See
   `THIRD-PARTY-LICENSES.md` — don't change bundling without re-reading it.
8. **No `cargo fmt` gate** — the codebase is intentionally not rustfmt-formatted.
9. UI conventions: **all tabs stay mounted** (hidden via `hidden` attr) so
   in-flight download state survives tab switches; Settings/History **refetch
   on activation** (`active` prop).

---

## 7. Session chronicle — what was built and why

Read newest-first; each entry: what happened → why → what it taught us.

### 7.1 Release v0.0.1 (the finale)
Release #4 **success** after three instructive failures (§11 has the details):
missing `nasm` on runners → empty `engine/*` glob broke the build script →
dash rejecting `pipefail`. Published with fancy template notes + auto commit
log. Tag is annotated with a release description.

### 7.2 Licensing & compliance (research-verified, not from memory)
- **yt-dlp**: The Unlicense (public domain) — fetched from the repo LICENSE.
- **FFmpeg**: LGPL-2.1+ by default, **but `--enable-gpl` builds are
  GPL-2.0-or-later for all of FFmpeg** (ffmpeg.org/legal.html). The fetch
  script uses `-gpl` assets → GPL governs. Compliance done via
  `licenses/gpl-2.0.txt` + source-availability/written-offer section in
  `THIRD-PARTY-LICENSES.md` + the separate-processes argument.
- **deno**: MIT, © 2018-2026 the Deno authors (`licenses/deno-MIT.txt`).
- **Rust tree**: 480 crates verified via `cargo metadata` — **zero copyleft**
  (all MIT/Apache/Unicode-3.0/Zlib/ISC/BSD/MPL-2.0/CDLA).
- **ffplay**: same GPL terms; excluded from bundles (fetch script previously
  swept it in on Windows via a `ff*` glob — fixed to explicit ffmpeg+ffprobe).
- App's own license: **MIT** (chosen as the sensible default; user-flagged).

### 7.3 CI/CD pipelines
- `ci.yml`: frontend job (vitest, tsc+build) + rust job (apt deps incl.
  **nasm**, cargo test, clippy `-D warnings`), rust-cache.
- `release.yml`: tag `v*` → gates → `bash scripts/fetch-engine.sh linux` →
  `tauri build --bundles appimage,deb` → notes (template `.github/release-notes/$TAG.md`
  if present + GitHub generate-notes API appended) → **idempotent** release
  create/edit (`gh release view` → edit+upload `--clobber`, else create).

### 7.4 Full audit (P0–P3) and fixes — commit `5f1dbf1`
- **P0 TLS**: reqwest had `default-features = false` with NO TLS backend —
  every https call in `update_engine` was dead at runtime. Fixed with
  `default-tls` (0.13's name; `rustls-tls` was the 0.12 name).
- **P0 engine_version**: was a **sync** command (Tauri v2 runs sync commands
  on the **main thread**) spawning the engine unbounded → Settings open could
  freeze the whole UI forever on a bad binary. Now `#[command(async)]` +
  `health::probe_engine_version` (5 s timeout, kills hang).
- **P0 update_engine**: wrote non-atomically to the *preferred* engine path —
  a partial download would poison every later download. Now: `.part` file →
  probe + `looks_like_ytdlp` verify → atomic rename; `.part` removed on
  failure. Frontend: busy state, errors surfaced.
- **P1 orphans**: child process now registered in `AppState.child` and killed
  on `RunEvent::Exit`; ETXTBSY spawn retry bounded to 2 s.
- **P1 stores**: settings/history JSON written via temp+rename (readers can
  never see a half-written file — this was a real history-loss window);
  `Result` errors instead of swallowed I/O; poison-proof `lock()` helper.
- **P1 HistoryTab**: one-shot mount fetch → refetch on `active` (downloads
  finished this session now appear).
- **P2 IPC flood**: Progress events throttled in Rust (≥100 ms or ≥1 % delta);
  frontend also coalesces (leading edge instant, trailing ≤10/s).
- **P2 WebKit**: `WEBKIT_DISABLE_DMABUF_RENDERER=1` now applied **only on
  Wayland** (`WAYLAND_DISPLAY` set) — it cost rendering performance on X11.
- **P2**: health probe timeout 3 s→8 s; `parse_final_file` requires path shape;
  save/cookie errors surfaced in UI.
- **P3**: `tauri-plugin-opener` removed everywhere (unused).

### 7.5 UI performance overhaul (the "super laggy" fix)
The pretty CSS was the lag: two ~60vw `body::before/after` blobs with
`filter: blur(90px)` animated forever + `backdrop-filter: blur(14px)` on every
card re-blurring against the moving blobs = WebKitGTK CPU burn. Replaced with
static layered radial gradients; removed infinite sheen/box-shadow animations
(hover-only one-shots remain); masked gradient-border ring → inset highlight.
Frontend: progress state coalesced via refs; `Intl.DateTimeFormat` hoisted.
**Lesson: on Tauri/WebKitGTK, never animate `filter: blur()` layers or stack
`backdrop-filter` over animated backgrounds.**

### 7.6 The 636 MB push incident
Engine binaries (deno/ffmpeg/ffplay/ffprobe/yt-dlp) got committed; GitHub
rejected the push (100 MB/file limit). Fix: `.gitignore` + `git rm -r --cached`
+ `git filter-branch --index-filter` over `origin/main..HEAD` only (remote
never had the data; plain push worked afterwards). **`refs/original/` still
exists locally holding the old blobs (.git ≈ 354 MB)** — cleanup command in
§12. The fetch script + `engine/README.txt` keep this from recurring.

### 7.7 UI redesign (pre-audit)
Dark-first design system with light-theme toggle (persisted in localStorage,
pre-paint script in `index.html` prevents flash), app-shell layout (topbar +
segmented tabs + footer), gradient accents, glass surfaces (later de-glassed
for performance — §7.5).

---

## 8. Conventions

- **Commits**: one-line summary, blank line, bullet body; conventional-ish
  prefixes in use: `fix(...)`, `perf(...)`, `ci(...)`, `feat(...)`, `chore(...)`,
  `docs`. Reference test counts in the body when they changed.
- **Tests RED→GREEN by habit**; every fix/feature carries its tests.
- **Gates must stay green**: cargo test, vitest, `clippy --all-targets`
  (warning-free), `tsc`. CI enforces test+clippy+build.
- **Cross-platform honesty**: engine/path/arg changes must be Windows-safe
  (`cfg!(windows)` gates, `PathBuf` joins). CI is Linux-only; Windows
  verification is manual.
- **Engine binaries are never committed** (build-day inputs, gitignored).
- **Don't regenerate/commit engine assets**; commit script changes only.
- Frontend style: plain hooks, no added deps without justification; keep
  tabs-mounted + active-refetch shell conventions; CSS: no animated blur /
  perpetual expensive animations (see §7.5).

---

## 9. Event & command protocol (frontend ↔ Rust)

**Commands** (`invoke`): `get_settings`, `set_settings` (→ `Result<(),String>`),
`set_cookie_file` (→ `Result`), `get_history`, `start_download(url, mode)`,
`engine_version` (async, 5 s probe), `health_check` (async), `update_engine`
(async, verified atomic download).

**Events** (`download-event`), Rust `DownloadEvent` enum, serde camelCase + tag:
- `started { url }`
- `progress { pct, speed?, eta? }` — throttled ≥100 ms / ≥1 % in Rust
- `finished { ok, message, stderrTail, cookieIssue }`
- `log { line }` — narrative engine output (frontend caps display at 60 lines)

`cookieIssue: true` + failure → cookie banner with "Pick cookies.txt" (persists
via `set_cookie_file`, dismisses banner; cancel keeps it).

---

## 10. External references

- PLAN.md — locked v1 decisions, yt-dlp flags, cookie UX chain, milestones
- README.md — setup, building, releases, licensing, contributing rules
- THIRD-PARTY-LICENSES.md — attribution, GPL source offer, crate-tree summary
- Tauri v2 docs — especially "Calling Rust from the Frontend" (sync commands
  run on the main thread; `#[tauri::command(async)]` for anything blocking)

---

## 11. Environment quirks & lessons (hard-won — read before touching CI)

1. **GitHub ubuntu-22.04 runner image has NO `nasm`** (has cmake/ninja/perl/
   gcc). `aws-lc-sys` (rustls TLS backend, pulled in by reqwest's default-tls)
   needs it on x86_64; its `prebuilt-nasm` fallback is **Windows-only**. Both
   workflows now `apt-get install nasm`.
2. **Ubuntu's `/bin/sh` is dash** — `set -euo pipefail` dies with
   "Illegal option -o pipefail" (exit 2). `scripts/fetch-engine.sh` requires
   bash: shebang is `#!/usr/bin/env bash` and CI invokes `bash ...` explicitly.
3. **tauri-build validates `bundle.resources` globs at compile time**: an
   empty/missing `engine/` dir fails the build script of ANY cargo command
   (`cargo test` included) with "glob pattern engine/* path not found".
   Fix: tracked `src-tauri/engine/README.txt` + `.gitignore` pattern
   `src-tauri/engine/*` + `!src-tauri/engine/README.txt` (git can't re-include
   files inside a fully-ignored directory).
4. **Tauri v2 threading**: sync `#[tauri::command]` runs on the **main thread**;
   `#[tauri::command(async)]` on a sync fn runs it on a separate task. Never
   spawn processes or do I/O that can block in a sync command.
5. **reqwest 0.13 feature names**: TLS = `default-tls` or `rustls` (the 0.12
   `rustls-tls` name is gone). `default-features = false` + no TLS feature =
   every https request fails at runtime, silently at compile time.
6. **GitHub Actions API from CLI**: run/job/step **status** and **annotations**
   are public; **logs require repo admin** (403 otherwise). Debug workflow
   failures via step status + annotations, or ask the user to paste logs.
7. **This machine**: no `gh` CLI; git remote is SSH (key authorized for
   `auxfix`); pushes are non-interactive. Docker exists but the socket is
   permission-denied for this user.
8. **WebKitGTK perf**: see §7.5 — static backgrounds, no animated blur,
   no `backdrop-filter` over animated content.

---

## 12. Known issues & cleanup candidates

| Item | Detail | Action |
| --- | --- | --- |
| `refs/original/` + 354 MB .git | pre-rewrite backup ref from the filter-branch incident still holds the 636 MB binary blobs | After confirming history is fine: `git update-ref -d refs/original/refs/heads/main && git reflog expire --expire=now --all && git gc --prune=now` |
| `src-tauri/engine/ffplay` | 170 MB dead weight locally (never fetched by the script anymore; unused by the app; would be bundled by a LOCAL `tauri build` only) | `rm src-tauri/engine/ffplay` |
| `vite.config.ts` TS diagnostic | `watch` not in `UserConfigExport` (vitest v5 typing) — pre-existing, build passes anyway | fix typing if desired (e.g. `defineConfig` from `vitest/config`) |
| `act(...)` warnings in app.test.tsx | HistoryTab async fetch resolves outside act — pre-existing, cosmetic | wrap or ignore |
| `csp: null` | no Content-Security-Policy (Tauri warns) | deliberate for now; revisit before any remote content |
| No binary checksums | fetch-engine.sh + updater can't pin hashes against moving `latest` URLs | acceptable; upstream would need to publish checksums |
| `update_engine` concurrency | frontend disables the button, but no backend guard against two concurrent invokes | low risk; could add an `AtomicBool` like `running` |
| Windows release | deferred | stub comment at the bottom of `release.yml` |

---

## 13. Backlog / next steps (suggested order)

1. **Smoke-test the released artifacts** on a real Linux desktop: run the
   AppImage, install the .deb, do one real download (mp3 + video), try the
   cookie-failure banner, "Update engine", preflight with engine removed.
2. **Windows pipeline** when wanted (follow the stub in `release.yml`;
   `--bundles nsis`; engine fetch via Git-Bash).
3. **v0.0.2 candidates** (all deferred by PLAN, not forgotten): cancel button
   (child handle already tracked — kill is half the work), quality/bitrate
   picker, playlists/queue.
4. Housekeeping from §12 (refs/original cleanup, ffplay removal, vite.config
   typing).
5. Release notes template for v0.0.2: copy `.github/release-notes/v0.0.1.md`
   and edit — the pipeline appends the auto commit log automatically.

---

## 14. License facts (verified 2026-12-09, re-verify if bundling changes)

- yt-dlp → **Unlicense** (public domain). Nightly assets from
  `yt-dlp/yt-dlp-nightly-builds` (repo has no license file; assets are yt-dlp).
- ffmpeg/ffprobe → **GPL-2.0-or-later** (`-gpl` builds from
  `yt-dlp/FFmpeg-Builds`; FFmpeg is LGPL-2.1+ by default, GPL when `--enable-gpl`).
- ffplay → same GPL terms, **not bundled**.
- deno → **MIT** (© 2018-2026 the Deno authors).
- Tauri → MIT OR Apache-2.0. React → MIT. Rust tree → all permissive, no copyleft.
- yt-ui itself → **MIT**.

---

## Pre-flight

Pre-flight for the **v0.0.2 assignment** (Windows + macOS pipelines, Update-engine
fix, GPL-3.0 correction, release). Run **2026-12-11 15:14:34 UTC** (18:14 MSK)
on `main` @ `6845eda`, before any code was touched.

| # | Check | Result | Evidence |
| --- | --- | --- | --- |
| 1 | SSH greeting, no prompt | PASS | `Hi auxfix! You've successfully authenticated` (BatchMode) |
| 2 | ssh-agent key loaded | PASS | 3 identities, incl. `SHA256:ffp5LkKK… auxfix@auxfix` (ED25519) |
| 3 | Repo at starting state | PASS | HEAD `6845eda` on `main`, 0 dirty files, tag `v0.0.1` → `c9d3028` |
| 4 | Origin is SSH | PASS | `git@github.com:auxfix/yt-dlp-ui.git` |
| 5 | Baseline gates green | PASS | `npm ci` ok · vitest 34/34 · `npm run build` ok · cargo 71/71 · clippy `--all-targets -- -D warnings`, 0 warnings |
| 6 | Bundled engine present | PASS | yt-dlp `2026.10.10.233141` · ffmpeg/ffprobe `N-127654-g7045cc9b80-20261018` · deno `2.9.7` |
| 7 | Giveaway window active | PASS, by the clock | 18:14 MSK Fri 2026-12-11 is inside the stated usage window (18:00 MSK Dec 11 → 04:00 MSK Dec 14); account is `zai-start-plan` (Start Plan) |
| 8 | Screenshot tooling | PASS | `spectacle`, `convert`, `rsvg-convert` on PATH |
| 9 | ARGV0 shim | PASS | `unset ARGV0; node --version` → v22.21.1, `cargo --version` → 1.93.1 |
| 10 | CONTEXT.md / AGENTS.md | PASS | both exist and are writable |

How the checks were run:

- **Check 5 — the literal command does not fit this repo.** The repo is
  npm-based (`package-lock.json`, no `test` script): there is no
  `pnpm-lock.yaml`, and `pnpm` is only an uninstalled Volta shim. The four
  gates were run with the commands from `AGENTS.md` (`npm ci` is the
  frozen-lockfile install, `npx vitest run` the test command), which is what
  the pass condition ("matches the baseline") refers to.
- **Check 7 — the Settings card itself could not be viewed.** The agent has
  no way to see the ZCode UI; the result rests on the stated usage window and
  the account label. Watch-out: the session's model label flipped from
  `GLM-5.4` to `GLM-5.3-Flash` at the moment the assignment was pasted
  (18:04 MSK) — if the pack is GLM-5.4-only, tokens after that point may not
  draw from it.
- **No pull-request objects are possible.** There is no `gh`/token on this
  machine and the Actions token is not allowed to open PRs either (probe on
  2026-12-11: zero PRs exist). Per the assignment, each PR is a branch that
  is CI-verified green on its head and then fast-forward merged over SSH;
  the PR description lives in the commit message and in the work log below.
- **Step summaries are not readable without a token.** The public check-runs
  API returns `output.summary: null` for Actions jobs and the job page says
  "Sign in to view logs"; only conclusions and annotations are public. The
  pipelines therefore also publish a report to the `ci-report` branch (see
  work log).
- **Stray state from before the assignment:** branch `wip/pipelines-probe`
  (`aa70d00`) was pushed at 17:06 MSK, about an hour before the assignment
  arrived. It holds a temporary probe workflow (triggers only on `wip/**`,
  never merges); it is deleted once its findings are recorded.
- The `ARGV0` shim is only needed in the ZCode shell on this machine; GitHub
  runners do not export it, so the workflows do not unset it.

---

## Work log — v0.0.2

Progress of the 2026-12-11/12 assignment. One entry per PR; the entry is
written when the PR is prepared and completed with its CI link after the
run on the PR head has finished.

### PR 1 — an updated or overridden yt-dlp keeps using the bundled tools

- **Branch:** `pr/1-update-engine-siblings` · **Fixes:** US-1.4 (an
  "Update engine" must not break downloads).
- **Bug:** `resolved_engine` treated the engine's parent directory as the
  home of ffmpeg/ffprobe/deno for every origin. "Update engine" writes only
  `yt-dlp` into app-data, so the next health check looked for the tools
  there: a false "Missing components" block on every launch after an update,
  and downloads started with `--ffmpeg-location <app-data>` and no deno on
  PATH (yt-dlp reports `exe versions: none` / `JS runtimes: none`).
- **Fix:** `engine::sibling_dir` resolves the tools' directory separately
  (`src-tauri/src/engine.rs`): a real bundle always wins; the engine's own
  directory is used only when it carries the tools itself (dev checkout,
  self-contained override); a broken bundle is still named, so the health
  check points at the missing file. The PATH fallback (dev without
  resources) is unchanged.
- **RED → GREEN:** `cargo test layout_tests` against the old behaviour failed
  3 of 6 — `updated_engine_keeps_the_bundled_siblings`,
  `lone_override_falls_back_to_the_bundle`,
  `broken_bundle_is_named_as_the_missing_location` — each with
  `left: Some(<engine dir>) right: Some(<bundle>)`; after the fix 6 of 6.
- **Gates:** cargo 77/77 (71 + 6) · clippy clean · vitest 34/34 · build ok.
- **Also:** `ci.yml` runs on every branch now, so each PR head gets a run
  before its fast-forward merge.
