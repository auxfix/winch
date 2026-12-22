# Context — one file per work iteration

Every finished task leaves one file here: `NN_name_of_feature.context.md`,
numbered in the order the work happened. Together with
[`AGENTS.md`](../../AGENTS.md) (operating rules) and
[`CONTEXT.md`](../../CONTEXT.md) (project handoff) this folder is the project's
memory: it is written so that a person or an agent with no memory of the
session can pick the work up without re-deriving it.

## Index

| # | File | What it covers |
| --- | --- | --- |
| 00 | [v0.0.1 baseline](00_v0.0.1_baseline.context.md) | what existed before the v0.0.2 cycle: the Linux-only release, the stack, the locked decisions, the five debts the cycle paid |
| 01 | [“Update engine” keeps the bundled tools](01_update_engine_keeps_bundled_tools.context.md) | a real bug fixed first, RED→GREEN: after an engine update the app looked for ffmpeg/ffprobe/deno next to the new yt-dlp (`engine::sibling_dir`) |
| 02 | [Windows pipeline and a readable CI report](02_windows_pipeline_and_ci_report.context.md) | the NSIS pipeline, smoke checks that run the packaged engine, checksum-verified fetch for all three OSes, the `ci-report` branch — and eight failed runs in order |
| 03 | [macOS universal DMG pipeline](03_macos_universal_dmg_pipeline.context.md) | the ffmpeg source for macOS and why, the universal build, the smoke check, signing hooks, why macOS 12 — and every failed attempt |
| 04 | [Licensing correction, docs, icon, release job, v0.0.2](04_licensing_docs_icon_release_v0.0.2.context.md) | GPL-2 → GPL-3 correction enforced by the pipelines, the `Release` job and its dry run, screenshots, branding, the three merged PRs |
| 05 | [The v0.0.2 tag, the failed Release job, handoff to v0.1.0](05_release_v0.0.2_and_handoff.context.md) | the tag and its run, why `Release` failed (the Linux artifact is nested), why 0.0.2 stays unreleased, the token episode, how the pull requests really came about, this context folder |
| 06 | [CI hygiene](06_ci_hygiene.context.md) | one run per push (no `pull_request` trigger), a concurrency group per ref, the automatic macOS re-queue and its nine stub scenarios, the v0.1.0 pre-flight |
| 07 | [Brand — Winch](07_brand.context.md) | the name and its evidence, `brand/brand.json` + `brand/logo.svg` + palette, the `check-brand.sh` gate and its allowlist, the 0.0.x data migration with ten temp-dir tests, PLAN v2 — and the four bundler-path assumptions only a real runner can confirm |
| 08 | [Platforms and settings schema v2](08_platforms_settings.context.md) | the platform profile table and the pure link classifier (P-1…P-7), settings schema v2 with the one migration function and the S-3 defaults table (S-1…S-5), the theme move into settings — and the two classifier bugs the tests caught |
| 09 | [Per-platform auth, proxy, error classifier](09_auth_network_errors.context.md) | cookie source per platform with the pure A-2 chain, migration and validation (A-1…A-11), proxy validation/masking/test-connection (X-1…X-6), the one error classifier with real-captured phrases and the E-1…E-5 UI/history wiring — plus what the `--simulate` probes could and could not verify (`docs/platforms.md`) |
| 10 | [Formats, files, metadata](10_formats_files.context.md) | the metadata-only preview command (M-2, 25 s + cancel), six output presets as a pure argv function (F-1…F-9 incl. the MKV rescue and the phase classifier), the template engine and triple-OS sanitizer (N-1…N-7), the `start_download` rewiring with typed folder/space outcomes, and the UI half: Downloads/Output settings sections, the outcome prompts, the async-command gate (U-7) and the real CSP with the thumbnail allowlist (V-2) |
| 11 | [The missing iteration number (10 → 12)](11_missing_iteration_11.context.md) | a recorded placeholder for the number skipped between the formats/metadata iteration (10) and the queue engine (12), added so the index is contiguous and the context gate can enforce numbering |
| 12 | [The queue engine](12_queue_engine.context.md) | the persistent job queue (Q-1…Q-13): job model with the tested transition table, FIFO scheduler with concurrency and per-platform caps, pause/resume/cancel/retry, automatic retries (15 s/60 s) for the transient classes, the stall watchdog, `queue.json` recovery (running → paused, waiting → held), the per-job folder/space/cookie/live checks, job-keyed events with the legacy mirror for the transition — and the host/clock/runner seams that make every rule a state-machine test |
| 13 | [The queue UI](13_queue_ui.context.md) | the Download tab goes queue-first (PR 8's UI half): memoized job rows with the thumbnail hook, hold prose, retry countdown, N-7 prompt, E-1 error rows and the job menu, "Add to queue" (Q-1), collapsible batch headers (Q-2), the recovery banner (Q-11), the quit dialog (Q-10), the U-6 keyboard map — and the end-to-end removal of the legacy single-download path, the mirror replaced by the job-keyed log event |
| 14 | [The release job: manifest, mirror, notification](14_release_job.context.md) | the schema-1 manifest (R-5/R-6) built from verified artifacts + notes front matter and published to the `releases` branch, the previous-release trap (`gh release list`, not tags), the rehearsal that exercises the manifest on every push, the stub-verified S3 mirror + CDN purge and the optional landing dispatch (C-5…C-7, S3-1…S3-6) |
| 15 | [The Download tab preview](15_download_ui.context.md) | the link preview and its card (PR 6, built after the queue PRs by decision): 500 ms debounce with exactly one `fetch_metadata` in flight (newer link cancels + stale result dropped by requestId), the four states, thumbnail only through `fetch_thumbnail`, the real-maximum resolution picker (M-8), the playlist checklist with the >200 warning through `add_playlist` (M-5), the live refusal (M-6), the A-11 login warning, the 50-link in-memory cache (M-9), the U-2 layout with the three-step empty state — and the S-5 strings lint as a vitest gate, with the 16 pieces of prose it flushed out of the components |
| 16 | [The history store: capacity, cached thumbnails, safe deletion](16_history.context.md) | the PR 9 Rust half: the full H-2 entry model over ONE JSON array (0.0.x entries load with a `legacy-<index>` id, the platform inferred by the offline classifier, status/times derived), the 1,000-entry cap whose eviction deletes the app-data `thumbnails/<id>` cache files it was written to keep, `fetch_bytes` behind the allowlisted thumbnail door plus the fire-and-forget cache on job completion, the four async commands (batched `check_history_files`, records-only remove/clear, `delete_history_file` with the `TrashBridge` trait, the `trash` crate, permanent-only-with-`confirmed` and the typed `DeleteFileError`s) — and the honest gaps: platform-trash behaviour verified through the fake, not on real Windows/macOS desktops |
| 17 | [The live run before the tag and its five fixes](17_live_run_fixes.context.md) | the built AppImage driven on Xvfb against rutube.ru and youtube.com before the tag: a missing browser cookie store, a stale command snapshot, a finished row labelled Downloading, a recovered row without Resume, the wrong file size and proxy-less thumbnails — all fixed in PR #37 and re-run live; the record of what was and was not verified is `docs/verification.md` |
| 18 | [The v0.1.0 release: tag, publish, verification, handoff](18_release_v0.1.0.context.md) | the release prep (PR #39: version, notes with manifest front matter, three live screenshots, `docs/verification.md`, the 563-crate licence re-read), the two defects found on the way (a real playlist-selection ordering bug behind a Windows-only test failure; the front-matter parser crashing on a highlight with a colon), the local dry-run proof of the release path, the green tag run that published, and the C-12/C-13/C-14 verification with every result |
| 19 | [The README, rewritten for humans](19_readable_readme.context.md) | the owner's post-release request: plainer English, eye candy, the four stale facts the PR 12 refresh missed (87/36 test counts, 480 crates, "Personal-use MVP", the wrong "no playlists in v1" claim) fixed, the technical half folded into `<details>` sections |
| 20 | [`main` is protected: the owner merges](20_branch_protection.context.md) | the owner's request to protect the default branch in both repos and to make his click the final word: the settings, why `enforce_admins` is off (GitHub forbids self-approval), how the retired fast-forward merge is replaced by branch → PR → green → hand over the link |
| 21 | [The P1 fix batch (#43–#52) and v0.1.1](21_p1_fixes_v0.1.1.context.md) | the ten manual-test P1 issues: best video+audio selector (#43), `CREATE_NO_WINDOW` on every spawn (#44), newest queue item on top (#45), queue-row and preview thumbnails (#46), controlled technical-details toggle for WebView2 (#47), hover without movement (#48), larger responsive layout (#49), centred theme icon (#50), Windows Videos known folder default (#51), cookie-free schema v3 defaults with explicit-only cookie flags (#52) — plus the 0.1.1 version bump and notes |
| 22 | [New-UI screenshots for the README and landing page](22_ui_screenshots_v0.1.1.context.md) | the owner's request after the v0.1.1 merge: dark/light 1600×1200 screenshots of the new UI captured from the built AppImage with a real profile, README links switched to `.github/release-notes/v0.1.1/`, and the 12 site webp variants regenerated |
| 23 | [The v0.1.1 release: tag, publish, verification, handoff](23_v0.1.1_release.context.md) | tag run 49821140623, the Release job and published v0.1.1, C-12/C-13/C-14 verification (4/4 checksums, byte-identical `latest.json`, superseded v0.1.0 note, live site v0.1.1 + new screenshots), PR #54/site PR #8 merge, issue cleanup, and the new tracking issues #55/#56 (both added to the project board once the `project` scope was granted) |
| 24 | [Context and docs freshness audit + gate](24_docs_freshness_gate.context.md) | issue #56: audit of CONTEXT/AGENTS/PLAN/README/context docs, stale facts fixed, missing template sections patched, gap-note 11, `scripts/check-context.mjs` + self-test wired into frontend CI, mechanical vs human audit boundary |
| 25 | [YouTube metadata oEmbed fallback for titles and thumbnails](25_youtube_metadata_oembed.context.md) | issues #59/#60: cookie-free metadata bot-check root cause; oEmbed fallback in `Host::probe_metadata`; queue filename/thumbnail and History/JobThumb failure regression tests |
| 26 | [Instagram Reels paste hang hardening](26_preview_hang_hardening.context.md) | issue #61: bounded metadata pipe collection after child exit, timeout/grandchild tests, 30 s preview watchdog with cancel and timeout sentence; live non-reproduction recorded |
| 27 | [Compact 960×700 screenshots for README and landing](27_compact_screenshots.context.md) | issue #58: compact dark/light Download/History/Settings captures, README PNG replacement, 12 site webp variants and aspect-ratio update, site PR #9 with RU v0.1.2 changelog |
| 28 | [Stability test coverage audit and additions](28_stability_test_coverage.context.md) | issue #55: module/test coverage map, cross-product preset invariant, migration idempotence, MIME sniffing, non-UTF8 stream and health spawn-retry fixes, P1 #43–#52 regression map, manual-only checks |
| 29 | [v0.1.2 release preparation and handoff](29_v0.1.2_release_prep.context.md) | version 0.1.2 across five manifests, `.github/release-notes/v0.1.2.md`, docs refresh, site PR #9, gates green; shipped in iteration 30 |
| 30 | [The v0.1.2 release: tag, publish, verification, handoff](30_v0.1.2_release.context.md) | tag `v0.1.2` on `1bcc441`, tag run 49908693384 success, C-12 assets/manifest verified, C-13 v0.1.1 superseded, C-14 landing rebuilt with latest v0.1.2, six issues closed and Done |
| 31 | [Instagram duplicate filenames get Chrome-style numbers](31_instagram_duplicate_filenames.context.md) | issue #64: `free_target` now yields `name (1)`, `name (2)` and the queue probes the real destination folder (platform subfolder) before choosing the target; regression test in the queue suite, cargo 287 |
| 32 | [Neutral legal information for the app repository and landing site](32_legal_information.context.md) | issue #65: `LEGAL.md` with all nine deliverables, `LEGAL_CHANGELOG.md`, README legal section, EN/RU `/legal/` pages linked from the footer, neutralised platform/DRM copy, site 42 tests |
| 33 | [v0.1.3 release preparation and handoff](33_v0.1.3_release_prep.context.md) | version 0.1.3 across five manifests, `.github/release-notes/v0.1.3.md`, site `RELEASES_RU['v0.1.3']`, gates green, PRs handed to the owner; shipped in iteration 34 |
| 34 | [The v0.1.3 release: tag, publish, verification, handoff](34_v0.1.3_release.context.md) | tag `v0.1.3` on `0ddc04c`, tag run 50075857554 attempt 2 success (macOS runner requeue), C-12 4/4 checksums + byte-identical `latest.json`, C-13 v0.1.2 superseded, C-14 landing deployed latest v0.1.3 with RU title, #64/#65 closed and Done |
| 35 | [Russian interface: English/Russian strings, language setting and instant switching](35_translated_interface.context.md) | #22: `src/i18n.tsx` EN/RU bundles, `useStrings` context across all components, `language` setting in Rust/frontend, parity and switch tests |
| 36 | [“Check for updates” button: explicit manifest read, never automatic](36_check_for_updates.context.md) | #24: async `check_for_update` reading the schema-1 manifest via the proxy, version comparison, `open_link` allowlist, manual-only Updates row, tests |
| 37 | [UI polish: design tokens, contrast and motion gates, About box](37_ui_polish_design_system.context.md) | #38: spacing/radius/elevation/motion tokens, contrast fixes and gate, motion gate, About dialog (U-8), tests |
| 38 | [Optional clipboard watcher: copy a link, get a Preview prompt](38_clipboard_watcher.context.md) | #10: off-by-default `clipboard_watcher` setting, async clipboard read, pure link detection, focused-only polling, Preview/Dismiss banner, tests |
| 39 | [v0.1.4 release preparation: manifests, notes, docs, screenshots and site](39_v0.1.4_release_prep.context.md) | version 0.1.4 across five manifests, `.github/release-notes/v0.1.4.md`, site RU changelog, README/screenshots refresh, contexts 35–39; shipped in iteration 40 |

## How to add an iteration

1. Finish the task (gates green, CI read, merged or shipped — whatever "done"
   means for it).
2. Copy the structure of an existing file (02 is the fullest example) into
   `docs/context/NN_name_of_feature.context.md`, where `NN` is the next free
   two-digit number and the name is in `snake_case`.
3. Add the row to the index above.
4. Update `CONTEXT.md` (snapshot, work log, quirks, known issues) and
   `AGENTS.md` when a rule, a command or a gotcha changed.

## What a file contains

- a header table: iteration, branch, pull request, commit, merged, CI evidence,
  test counts;
- **the request** — what was asked, in the requester's words where it matters;
- **what was built** — files, commands, behaviour, with the exact names;
- **why it is built that way** — the alternatives and the reason they lost;
- **what went wrong** — every failed attempt, in order, with symptom, cause and
  fix; the failures are the expensive part of the knowledge;
- **evidence** — commit, pull-request and run links, test counts, log lines;
- **how to work with it** — the commands and the traps;
- **left open** — what was not done or not verified, stated as such.

Only verified statements belong here. Where something could not be verified,
the file says so instead of guessing.



## The mechanical gate and the human audit

`node scripts/check-context.mjs` (and `scripts/test-check-context.mjs`, its
self-test) runs in the `frontend` CI job. It is pure, offline and fast, and
fails with a one-line `check-context: FAIL — <file>: <reason>` for:

- an iteration file not listed in the index, an index row pointing at a
  missing file, a file listed twice, or a number that disagrees with its
  filename;
- a gap in the numbering (`00`, `01`, … must be contiguous);
- an iteration file missing its `# NN` title, header table, or one of the
  seven template sections above;
- a broken relative markdown link or image in `CONTEXT.md`, `AGENTS.md`,
  `PLAN.md`, `README.md`, `docs/context/README.md`, `docs/verification.md`,
  `docs/brand.md`, `docs/platforms.md`, `THIRD-PARTY-LICENSES.md` or any
  iteration file;
- a `scripts/*.sh|mjs|js` reference or inline path in `AGENTS.md` that does
  not exist;
- disagreement among the five versions (`package.json`, `package-lock.json`,
  `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`),
  or a missing `.github/release-notes/v<version>.md` / missing
  `<!-- pipelines -->` marker.

It **cannot** judge truth. Prose facts — test counts, the current release,
architecture descriptions, whether a "left open" item really is open, and
whether a link target is the *right* document — remain a human/agent audit
responsibility (rule 14 in `AGENTS.md`). The self-test proves the eight
mechanical failure classes are caught; a green gate is necessary, not
sufficient.
| 40 | [v0.1.4 release](40_v0.1.4_release.context.md) | Release of v0.1.4 — tag, publish, C-12/C-13/C-14, issue closure |
| 41 | [Annual programme planning](41_annual_programme_planning.context.md) | GitHub backlog, fields, milestones, views and planning docs for the 2027 programme |
| 42 | [macOS engine dependency facts](42_macos_dependency_facts.context.md) | The Intel FFmpeg deadline verified and every macOS binary's source, version and checksum recorded (#78) |
| 43 | [Release cadence](43_release_cadence.context.md) | Decision D-14: a patch release per app unit, a minor per queue, automatic tags, a versions archive and downgrade safety |
| 44 | [Release cadence roll-out](44_release_cadence_rollout.context.md) | Milestone re-map, REL-015/REL-020 re-scoped as queue-exit trackers, `Auto tag` job and `scripts/auto-tag.sh` (#138) |
| 45 | [Engine updater integrity and timeouts](45_engine_updater_integrity_timeouts.context.md) | Engine updates verified against SHA2-256SUMS, bounded requests with timeouts and byte caps, typed EN/RU errors, v0.1.5 (#80, #81) |
