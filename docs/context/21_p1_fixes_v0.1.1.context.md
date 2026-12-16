# 21 — the P1 fix batch (issues #43–#52) and v0.1.1

| | |
| --- | --- |
| Iteration | 21 |
| Branch | `fix/p1-batch` (branched from `docs/merge-rule` / `0f8d8d6`, so PR #42's context 20 is in the history) |
| Pull request | [#53](https://github.com/auxfix/winch/pull/53) — the owner merges |
| Request | the owner, 2026-12-16: "lets implement fix em and create 0.1.1 release", pasting the ten P1 manual-test issues [#43–#52](https://github.com/auxfix/winch/issues) |
| Version | `0.1.1` in `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`; notes in `.github/release-notes/v0.1.1.md` |
| Tests | vitest **157** (was 154), cargo **275** (was 270), `tsc` + vite build clean, clippy `--all-targets` clean, `check-brand.sh` OK |

## The request

Ten issues raised after the first manual-test round (all tagged P1 +
manual-test; platform in parentheses):

| # | Platform | Symptom |
| --- | --- | --- |
| 43 | all | videos download low resolution regardless of settings |
| 44 | Windows | empty console windows flash open when child processes start |
| 45 | all | a new queue item should appear at the **top** |
| 46 | all | Download-tab images always empty ("preview images"), history works |
| 47 | Windows | history "show more" details expander does nothing |
| 48 | all | elements shift/translate on hover |
| 49 | all | UI slightly larger; responsive when the window is stretched |
| 50 | all | theme-toggle icon sits in the corner |
| 51 | Windows | default download location should be the user's Videos folder |
| 52 | Windows | first download shows `Could not copy Chrome cookie database` twice + "Browser cookie store not found…" |

#52 came with an explicit two-step instruction: (1) the first download must
run without cookies at all — cookies only when a site asks for credentials,
and then tell the user what to do; (2) find and fix why the code reached
Chrome's database unprompted.

## What was built, issue by issue

### #43 — capped video selectors height-filtered the audio branch (`presets.rs`)

- `format_selector` for Video · Universal MP4 is now
  `bv*{cap}+ba/b{cap}/bv*{cap}+ba/b`; Video · Best is
  `bv*{cap}+ba/b{cap}/bv*+ba/b`. The previous selector applied the
  `[height<=cap]` filter to the audio branch (`ba[height<=cap]`), which no
  audio-only format has, so the merge branch never matched and yt-dlp fell
  back to a low-res progressive stream.
- New test `capped_selectors_never_height_filter_the_audio_branch` asserts
  every capped selector leaves the audio branch unfiltered; argv tests
  updated to the new selectors.

### #44 — every child spawn hides the console (`downloader.rs`, `health.rs`, `metadata.rs`)

- `downloader::hide_console_window(&mut Command)` sets
  `creation_flags(0x0800_0000)` (`CREATE_NO_WINDOW`) on Windows and is a
  no-op elsewhere.
- Called at all three spawn sites: `run_engine_tracked` (every queue
  download), `health::probe_engine_version` (preflight `--version`), and
  `metadata::run` (preview / queue metadata probes). A new spawn site must
  call it too (AGENTS.md architecture note).

### #45 — newest queue item on top (`QueueList.tsx`)

- `group(jobs)` now only merges **consecutive jobs of the same non-null
  batch id** (previously consecutive batch-less jobs were also merged into
  one block, so reversing blocks did nothing to them).
- The list renders `group(jobs).reverse()` — display order only. The Rust
  scheduler's FIFO order is untouched and jobs inside a playlist batch keep
  their playlist order (a batch block itself moves to the top as one unit).
- Test `#45: newly added items appear at the top — newest first` (RED on
  the old grouping: `['Older', 'Newer']`).

### #46 — queue-row thumbnails through the one allowlisted door (`JobThumb.tsx`, `JobRow.tsx`, `types.ts`, tests)

- New memoized `src/components/queue/JobThumb.tsx`: loads `job.thumbnailUrl`
  via `invoke("fetch_thumbnail", { url })`, caches the returned `data:` URL
  in a module-level `Map` for the session (`clearJobThumbCache()` exported
  for tests), renders `img.row-thumb-img` or nothing. Never a remote URL —
  CSP rule 17 stays intact.
- `JobRow` renders `<JobThumb url={job.thumbnailUrl} />` inside `.row-thumb`
  when no custom `renderThumbnail` hook is passed; `Job.thumbnailUrl` added
  to the TS mirror (Rust `Job` already serialises `thumbnail_url` and the
  queue metadata probe fills it).
- The link-preview thumbnail in `PreviewCard` already went through
  `fetch_thumbnail`; added an explicit regression test in
  `tests/download-ui.test.tsx` (asserts `fetch_thumbnail` called with the
  preview's thumbnail URL and the `data:` URL rendered), plus exported
  `clearPreviewThumbCache()` so the module cache does not leak between tests.
- Test `#46: a queue row loads its thumbnail only through fetch_thumbnail`.
- **Uncertainty stated plainly:** the issue text says "preview images always
  empty, history works". Context 17 recorded that queue rows had no
  thumbnails while the link preview worked. Both paths are now covered; if
  the owner meant a different image on the Download tab (e.g. the link
  preview failing on a real build), that specific failure was not reproduced
  locally — the preview path has a unit test and the existing CSP door.

### #47 — failed-row technical details as a controlled toggle (`HistoryRow.tsx`, `App.css`)

- Replaced the failed row's native `<details className="row-log">` /
  `<summary>` with a `useState(logOpen)` button (`data-testid="technical-details"`,
  `aria-expanded`) that conditionally renders `<pre data-testid="technical-details-output">`.
  Native `<details>`/`<summary>` toggling has known WebView2 quirks; a plain
  button works identically on all three platforms.
- `tests/history-tab.test.tsx` extended: output hidden initially, click opens
  and shows the engine output, click closes again. The existing "Show more"
  pagination test (other meaning of the issue wording) was already passing
  and still passes.

### #48 — no hover movement (`App.css`)

- Removed `transform`/`translateX`/`translateY`/`scale` from `.card:hover`,
  `.history-row:hover`, `.theme-toggle` hover/active and the global
  `button` transition/active rule; hover keeps only border/background colour
  changes.

### #49 — bigger, responsive layout (`App.css`, `tauri.conf.json`)

- `:root { font-size: 17px }` (was 16px).
- `.app-shell`: `width: 100%; max-width: 1180px; margin: 0 auto; padding:
  clamp(18px, 2.6vw, 30px) clamp(16px, 2.8vw, 34px) 14px; gap: 20px;` —
  the content column grows with a stretched window instead of staying at a
  fixed narrow width.
- `.preview-row { flex-wrap: wrap }`; `.preview-thumb` and `.sk-thumb` use
  `width: clamp(168px, 17vw, 250px); aspect-ratio: 16/9; height: auto`;
  `.format-controls` is `flex: 0 0 220px`; at `max-width: 640px` the format
  controls take a full row (`flex: 1 1 100%`).
- Default window in `tauri.conf.json`: 960×700 (was 800×600).

### #50 — centred theme icon (`App.tsx`, `App.css`)

- New `ThemeIcon({theme})` SVG component (system: half-filled circle; dark:
  sun with rays; light: crescent moon) rendered inside `.theme-toggle`
  instead of the emoji; `aria-hidden="true"` / `focusable="false"` on the
  SVG, the button keeps its `Color theme: ${theme}` label and tooltip.
- `.theme-toggle` now sets `padding: 0; display: flex; align-items:
  center; justify-content: center;` and `.theme-toggle svg { display:
  block; }` so the icon is geometrically centred, not pushed by inherited
  button padding.

### #51 — Windows default folder = Videos known folder (`lib.rs`)

- `QueueHost::download_folder` now calls
  `resolve_folder(settings.save_path.as_deref(), system_default_folder(&self.app))`.
- `system_default_folder(app)` returns `app.path().video_dir().ok()` on
  Windows (Tauri's `PathResolver::video_dir()` → `dirs` →
  `known_folder_videos`, the real per-user Videos location that follows
  folder redirection); `None` on other platforms.
- `resolve_folder`: explicit non-blank `save_path` wins → absolute system
  default → `XDG_DOWNLOAD_DIR` (if absolute) → `HOME/Downloads` →
  `USERPROFILE/Downloads` → current dir. Test
  `folders_resolve_explicit_then_system_default_then_fallback` covers
  explicit wins, blank path uses the system default, and a relative default
  is ignored.
- Windows-only code (`#[cfg(windows)]`) is **not compiled** by the Linux
  local `cargo test`; the Windows CI job compiles and tests it.

### #52 — cookie-free by default; explicit choice only (`settings.rs`, `auth.rs`, `downloader.rs`, `metadata.rs`, `SettingsTab.tsx`, `strings.ts`, tests)

**Why the bug happened.** v0.1.0's default auth table set the "other"
platform row to `{ mode: "browser", path: None }`; `build_args` and
`metadata_args` also treated an unset legacy `cookie_mode` as browser
cookies, and `uses_browser_cookies` returned true when `cookie_mode` was
`None`. So every first download passed `--cookies-from-browser chrome` and
yt-dlp tried to copy Chrome's cookie database — on Windows with Chrome
running (database locked) or absent, that emitted `Could not copy Chrome
cookie database` and then the `AuthRequired`-classified "Browser cookie
store not found…" error, twice because the queue run and its metadata probe
both made the attempt.

**Fix, backend:**

- `settings.rs`: `SCHEMA_VERSION = 3`. `CookieSource::default()` is
  `{ mode: "none", path: None }`; `AuthSettings::table()` defaults all four
  first-class platforms to `default` and `other` to none.
- `migrate(raw)`:
  - v0 / legacy (`None` or schema < 2): `legacy_to_v3` maps absent legacy
    cookie fields to none, explicit `cookie_mode: "chrome"` → browser,
    `"file"`/a `cookie_file` → file, `"none"` → none; writes schema 3.
  - v2: `migrate_v2_to_v3` rewrites the schema version and, only when the
    stored `auth` is **absent or exactly the untouched v2 default shape**
    (four first-class rows default/absent with no path, `other` browser with
    no path), sets `other` to none. If the user touched any row, the auth
    table is kept as-is. Explicit legacy `cookie_mode`/`cookie_file` in a v2
    file without `auth` is honored.
  - other/future schema versions: sanitize + defaults as before.
- `downloader.rs`: `build_args` adds `--cookies <file>` for a cookie file,
  and `--cookies-from-browser chrome` only for `cookie_mode` explicitly
  `"browser"` or `"chrome"`. Unset/`"none"` adds no cookie flag.
- `metadata.rs`: `metadata_args` and `uses_browser_cookies` follow the same
  explicit-only rule (the old `cookie_mode.is_none()` branch was removed).
- `lib.rs` / `auth.rs`: the existing `AuthRequired` sentence and
  "Add cookies.txt" action are unchanged; `defaults_resolve_to_none_everywhere`
  asserts no platform resolves a default cookie source.

**Fix, frontend:**

- `SettingsTab.tsx`: `FALLBACK.schema_version = 3`, `auth.other` defaults to
  `{mode:"none",path:null}`, `cookie_mode: "none"`; `normalize` keeps
  file/none, maps a legacy `cookie_file` to file, else none (the `"chrome"`
  comparison was removed after TS narrowed the type).
- `strings.ts`: `AUTH_LABELS.sourceBrowser` is now "Chrome cookies" (not
  "Chrome (recommended)"); the Authorization hint starts "No cookies are
  used by default. If a site asks you to sign in, choose Chrome cookies
  (close Chrome first) or a cookies.txt file; if a browser store is locked,
  downloads retry once without cookies."
- Tests updated/added: `s3_defaults_table`, `invalid_auth_values_drop_with_a_notice`,
  `cookie_mode_persists_and_absent_means_none`,
  `v2_untouched_default_auth_migrates_to_cookie_free`,
  `v2_configured_auth_is_kept_as_is`,
  `v2_file_without_auth_key_is_cookie_free`,
  `v2_file_without_auth_honors_an_explicit_legacy_source`,
  `cookie_mode_unset_adds_no_cookie_flags`, `cookies_are_never_used_by_default`,
  `metadata_args_carry_cookies_proxy_and_impersonate`,
  `defaults_resolve_to_none_everywhere`, `chips_cover_all_states`,
  `login_expected_without_source_warns`, `absent_legacy_cookie_mode_is_cookie_free`,
  plus `tests/app.test.tsx` save-path expectation `cookie_mode: "none"`.

**PLAN.md rule 8:** this changes the v0.1.0 cookie default; recorded in
PLAN.md's Decision log ("2026-12-16 — cookie-free default").

## Why it is built this way

Each P1 was fixed at its root rather than only in the screen where it was
seen: the selector bug in the preset builder, the console flash in one spawn
helper called by every process site, the queue display order while the
scheduler stays FIFO, thumbnails through the single allowlisted door, and
cookies opt-in by schema migration rather than hidden defaults. Regression
tests live at the same seam as each fix so the next release cannot silently
undo the batch.

## What went wrong while building it


1. **Three migration tests failed after the v2→v3 change**
   (`partial_v2_file_backfills_missing_fields`,
   `schema_and_theme_only_file_loads_fully_defaulted_without_notice`,
   `unknown_keys_are_preserved_across_a_roundtrip`): `migrate_v2_to_v3`
   changed the auth table but left `schemaVersion: 2` in the object, so the
   parsed `Settings` had version 2. Fixed by inserting
   `obj.insert("schemaVersion", Value::from(SCHEMA_VERSION))` first; the
   borrow checker also forced reading `obj.get("auth")` before the mutable
   arm.
2. **The #45 frontend test failed on the first run**
   (`expected ['Older', 'Newer'] to deeply equal ['Newer', 'Older']`):
   `group()` used `batch?.id ?? null` as the group key, so every
   consecutive batch-less job was merged into one block and reversing blocks
   left their order unchanged. Fixed by only merging when `key !== null &&
   (last.batch?.id ?? null) === key`.
3. **`npm run build` failed with TS2367** at `SettingsTab.tsx:197`
   (`cookie_mode === "chrome"` has no overlap with the narrowed type). The
   dead `"chrome"` branch was removed; file/none kept, else cookie_file → file,
   else none.
4. **PreviewCard's module-level `thumbCache` leaked across tests** after the
   new preview test; exported `clearPreviewThumbCache()` (and
   `clearJobThumbCache()` for `JobThumb`) and call them in the test
   `beforeEach`.
5. **The Windows CI job failed on `folders_resolve_explicit_then_system_default_then_fallback`**
   (run 49808494707): the test used `/home/me/Videos` as a stand-in absolute
   default folder, but on Windows `Path::is_absolute` is false for a
   Unix-style rooted path (no drive prefix), so `resolve_folder` correctly
   ignored it and fell through to `C:\Users\runneradmin\Downloads`. The
   fixture now uses `std::env::temp_dir().join("winch-videos-default")`,
   which is absolute on every platform. Fixed in `ea22afc`; behavior
   unchanged. Lesson for rule 12: test fixtures that need an absolute path
   must use `std::env::temp_dir()` (or a `cfg`-specific root), never a
   Unix-style literal.

## Evidence

- Local gates on the branch (before commit):
  - `npx vitest run` — **157 passed**
  - `npm run build` — clean
  - `cd src-tauri && cargo test` — **275 passed**
  - `cargo clippy --all-targets` — clean
  - `bash scripts/check-brand.sh` — OK (needs `git add` first)
- **Live run (2026-12-16, Linux AppImage of `11d5de2` on Xvfb `:98`, fresh
  isolated profile, no proxy):**
  - Engine argv on the first download had **no cookie flags** (#52) and the
    capped selector `bv*[height<=720]+ba/b[height<=720]/bv*[height<=720]+ba/b`
    (#43).
  - Rutube preview card, queue row and History row all showed thumbnails
    (#46).
  - Video · Universal MP4 at 720p produced a 335 MB file; `ffprobe`: h264
    1280×720 video + aac audio (#43 verified on a real download).
  - A second link added while the first downloaded appeared on top (#45).
  - Window resized to 1200×820: shell centred to 1180 px, preview card and
    format controls side by side (#49); theme toggle icons centred in both
    themes (#50).
  - **Found by the live run:** the window still opened at 800×600 — the
    intended `tauri.conf.json` 960×700 edit had not landed in commit
    `11d5de2`. Fixed in the follow-up commit (`960×700`).
  - Row-by-row record: `docs/verification.md` §1b.
- CI run / PR evidence: PR #53; Release rehearsal runs on the branch head;
  tag `v0.1.1` is pushed only on a green merged `main` commit.

## How to work with it

- New child-process spawns must call `downloader::hide_console_window(&mut cmd)`
  before spawning (rule: Windows no-console-window).
- Cookie flags are opt-in: `cookie_mode` is `"none"` / absent unless the
  user chooses `"browser"`; never default it to browser again. Schema v3
  migrates old untouched v2 defaults to cookie-free.
- Queue display order is `group(jobs).reverse()` in `QueueList`; the Rust
  scheduler stays FIFO. Playlist batches keep their order.
- Queue-row thumbnails and preview thumbnails both go through
  `fetch_thumbnail` (rule 17); never put a remote URL in an `<img>`.
- Windows default folder comes from `app.path().video_dir()`; explicit
  `save_path` always wins.

## Left open

- **Windows-only paths were not run on a real Windows machine here**: #44
  (`CREATE_NO_WINDOW`), #47 (WebView2 details toggle), #51 (`video_dir()`
  known folder), and the Windows compilation of `system_default_folder`.
  The Windows CI bundle pipeline builds and smoke-checks the app; a human
  click-through on Windows is still the real confirmation.
- **#46 interpretation**: queue rows now show thumbnails and the preview
  thumbnail has a regression test; whether the owner's "preview images"
  meant something else is for him to confirm on the new build.
- **Live run before the tag** was done on Linux (see Evidence); the
  Windows-only fixes remain unexercised on a real Windows desktop, and the
  new default window size (960×700) could not be observed in that run
  because the live build predated the config fix — it is a static config
  value compiled into the next CI build (`tauri info`/the bundle smoke checks
  load the same config).
- The ten issues stay open until the release is verified and the owner
  confirms; closing them is part of the release hand-off.
