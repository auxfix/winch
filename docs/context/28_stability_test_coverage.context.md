# 28 — stability test coverage audit and additions (issue #55)

| | |
| --- | --- |
| Iteration | 28 |
| Branch | `fix/v0.1.1-followups` |
| Pull request | [#62](https://github.com/auxfix/winch/pull/62) on `auxfix/winch` — the owner merges |
| Request | issue #55: audit Rust/TS/UI/cross-boundary test gaps, add deliberate stability tests, keep every P1 #43–#52 pinned, document manual-only checks |
| Tests | cargo 286 (was 275), vitest 160 (was 157); clippy clean |

## Request and goal

Harden Winch against regressions with a deliberate, broad stability layer
across Rust core, TypeScript/UI and cross-boundary integration, without
chasing coverage percentages or adding flaky real-time tests. Every P1 from
v0.1.1 must have a regression test, and live-only checks must be documented.

## What was built

- **Written gap analysis and coverage map (this file):** Rust modules and
  test counts at the audit: downloader 38, queue 32 (+1 new), settings 27
  (+1), metadata 19 (+5 total incl. oEmbed/pipe), history 19, errors 17,
  filenames 16, auth 15, presets 14 (+1), platform 13, health 12, migrate 10,
  engine 10, updater 9, thumbnail 7 (+1), quit_guard 5, proxy 5,
  file_actions 5, lib 8, async_gate 1. Vitest 10 files covering shell,
  download UI/preview, queue, history, settings, cookie flow, download tab,
  queue order, strings lint and release manifest.
- **New tests:**
  - `settings::tests::migration_is_idempotent_and_preserves_unknown_keys` —
    serialize → migrate twice preserves values/extra keys/schema with no
    notices;
  - `presets::tests::every_preset_option_keeps_audio_branches_free_of_height_filters`
    — cross-product of all six presets × six resolutions × four bitrates ×
    custom formats asserts no audio branch is height-filtered and best
    available has no cap (#43 invariant);
  - `thumbnail::tests::image_mime_sniffs_png_jpeg_gif_and_webp` — magic-byte
    sniffing and data URL;
  - `downloader::runner_tests::non_utf8_lines_are_skipped_without_losing_later_lines`
    — malformed UTF-8 must not silence later stdout/stderr lines;
  - `queue::tests::metadata_title_and_thumbnail_reach_the_job` (#59) and
    `metadata_title_drives_the_output_base` (#60);
  - metadata grandchild-pipe/timeout tests and the preview watchdog test
    (#61);
  - History Thumb and JobThumb failure-placeholder UI tests (#59);
  - `scripts/test-check-context.mjs` eight deliberate gate failures (#56).
- **Real fixes found by the new tests:**
  - WebP sniffing required `len() > 12` instead of `>= 12` (a minimal
    12-byte RIFF/WEBP header was misclassified);
  - `downloader` used `BufReader::lines().map_while(Result::ok)`, so the
    first non-UTF8 line ended the stream and hid every later line; both
    readers now use `read_until` + lossy decode;
  - `health::probe_engine_version` did not retry `ETXTBSY` on spawn like
    the downloader does — the root cause of the documented
    `real_ytdlp_override_passes_verification` flake; added a bounded 2 s
    retry and observed 15/15 consecutive passes plus a clean full run.
- **P1 #43–#52 regression pins (existing + new):** #43 capped selector
  invariants (`presets`), #44 console flag/test seams (`health`, `downloader`),
  #45 newest-first order (`queue-ui.test.tsx`), #46 queue/preview thumbnails
  (`queue-ui`, `download-ui`), #47 controlled details toggle (`history-tab`),
  #48 hover CSS no-move assertion (existing style test), #49 responsive
  layout tests, #50 global button padding/theme icon (existing UI test/source
  gate), #51 resolve_folder temp-dir test (`lib`/queue tests), #52 cookie
  defaults/migration/args tests (`settings`, `auth`, `downloader`).
- **Cannot be automated here (manual/optional):** real Windows/macOS GUI and
  window chrome; Windows-only `#[cfg(windows)]` paths compile only on the
  Windows CI job; `CREATE_NO_WINDOW` flag construction; real desktop trash,
  opener/clipboard handlers; live platform login walls and cookie accounts;
  updater network fetch; remote thumbnail size cap against live hosts;
  end-to-end Xvfb AppImage run (documented in `docs/verification.md` §4 as an
  optional manual harness, not a CI gate because it needs an engine and
  network).

## Why it is built this way

The audit targeted invariant and seam tests that can fail deterministically
without network or wall-clock timing: pure functions, temp-dir stores,
scripted queue clocks and deferred UI invokes. Two of the four new Rust
tests immediately exposed real bugs (WebP header and stream truncation),
which is why the property/edge cases were worth adding. The queue state
machine already had broad coverage (32 tests), so effort went to the thin
edges (MIME, UTF-8, spawn retry, cross-product presets, existing docs gate).

## What went wrong

- New tests failed first: WebP length condition and non-UTF8 stream stop
  were genuine bugs and were fixed RED→GREEN.
- The known health probe flake surfaced again during the full run (2 of 3
  runs); investigation showed `spawn()` can return `ExecutableFileBusy` for
  a freshly written script and the probe returned `None` instead of retrying
  like `run_engine`. The bounded retry fixed it and 15 consecutive runs
  passed.
- The History Thumb UI test initially reused `job-1` from the module-level
  cache and created a rejected promise eagerly; fixed with a unique id and
  lazy rejection inside the mock.

## Evidence

- `cargo test` — 286 passed; `cargo clippy --all-targets` — clean;
  `npx vitest run` — 160 passed (10 files); `npm run build` — clean.
- Health probe test 15/15 consecutive passes after the spawn-retry fix.
- `node scripts/test-check-context.mjs` — 8/8 deliberate failures caught.

## How to work with it

Add tests beside the module under test in `src-tauri/src` or `tests/` for
UI; use `std::env::temp_dir()` for absolute path fixtures and
`health::binary_name` for binary names; POSIX shell fixtures stay behind
`#[cfg(unix)]`; keep queue tests scripted (no real engine/network); use fake
timers/deferred invokes for UI timers. Count tests with
`cargo test -- --list` / `npx vitest list`; do not add a coverage gate.

## Left open

No automated Windows/macOS GUI, real desktop file-action/trash, live login
or live network end-to-end suite; those remain manual checks recorded in
`docs/verification.md`. The optional Xvfb AppImage harness is still a
documented manual script, not wired into CI.
