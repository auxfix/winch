# 13 — The queue UI (PR 8, `feat/queue-ui`, UI half)

| | |
| --- | --- |
| Assignment | §6.5 Q-14 + Q-10/Q-11 UI side + Q-5…Q-8, §6.14 U-6/U-9, §6.4 N-6/N-7 (prompt wording), §6.8 E-1, §6.11 L-1…L-3, §6.10 S-5, §12, §13.1 |
| Branch | `feat/queue-ui`, stacked on the Rust half (`dc8b0c8`), this is the second commit |
| Result | `src/components/queue/{types,useQueue,JobRow,QueueList}.tsx|.ts` new; `src/components/{ConfirmDialog,Tooltip}.tsx` new; `DownloadTab` rewritten queue-first; `App.tsx` gained quit dialog + tab shortcuts; the legacy single-download path deleted end to end (Rust: `start_download`, `StartOutcome`, the `running` guard, the event mirror → keyed `JobLog`); vitest 70 → **88**, cargo 245 → **243** |
| Gates | vitest, `npm run build`, cargo test, clippy `-D warnings`, `check-brand.sh` green locally (one `health::tests::real_ytdlp_override_passes_verification` flake under load, green on the re-run); the CI run is linked in the pull request |

## Request

Build the UI half of the queue PR: the queue list under the download area
(Q-14's rows: thumbnail placeholder + hook, title, platform badge, phase,
progress, speed/ETA, actions), batch headers (Q-2), the row prompts and
error rows (N-6/N-7/E-1 prose from the strings module, the retry countdown,
the cancel confirmation vs the immediate waiting-cancel), the restart
banner (Q-11) and the quit dialog (Q-10), the U-6 keyboard map — and switch
the primary button to "Add to queue" while removing the legacy
single-download path end to end, rewriting its tests against the queue.
Make the two flaky theme assertions in `tests/app.test.tsx` deterministic.
Screenshots in both themes (U-9); docs per rule 14.

## What was built

- **`useQueue.ts`** — the one queue subscription: `get_queue` at mount,
  then the job-keyed events (`queueJob`/`queueRemoved`/`queueRecovered`,
  plus `quitRequested` handled in `App`). Progress bursts coalesce per row
  (100 ms trailing window, leading edge immediate — the existing
  coalescing carried over); state changes bypass the throttle so a
  pause/failure never waits. Every mutating command answers with a fresh
  `QueueSnapshot` that is applied as a MERGE (by job id), so a slow
  `get_queue` can never wipe a row an event just added. `add(url, mode)`
  maps audio → `{ preset: "audio-mp3" }`, video → `{}` (the backend's
  `derive_mode` keeps the remembered video preset — the legacy
  `{url, mode}` semantics).
- **`JobRow.tsx`** — memoized row keyed by job id (Q-13: one snapshot
  re-renders one row). Thumbnail placeholder with a `renderThumbnail`
  prop (the hook the preview PR fills); title (the URL until metadata
  resolves); platform badge; phase chip (F-9 phases keep their labels);
  progress bar indeterminate when `pct` is unknown (Q-5 — and a paused
  row claims no percentage); bytes done/of total, speed, ETA; hold prose
  ("waiting for another YouTube download" — the platform name comes from
  the job); the Q-8 countdown "Retrying in 12 s (2 of 3)" from
  `retryInSecs`/`retryAttempt`/`retryTotal`; the N-7 prompt "Needs about
  2.1 GB, 1.4 GB free" with Continue anyway (`resume_job(id, force)`) and
  Cancel; the E-1 failure row (the classifier's sentence, at most ONE
  primary action, raw engine output collapsed under Technical details,
  the E-3 stale-engine offer, the A-4 guidance hint for `auth_required`);
  completed rows keep an Open button (`open_file`; `"noHandler"` says so
  and the job menu offers Show in folder — L-1) and dismiss; failed rows
  offer Retry and the menu's "Restart from scratch" (`restart_job`), plus
  Show in folder / Copy file path (`show_in_folder`/`copy_file_path`).
  Pause/resume ("Resume" wording)/cancel are icon buttons with accessible
  labels and tooltips; Space on a focused row pauses or resumes; cancel
  asks "Cancel this download?" (ConfirmDialog) only on an ACTIVE job — a
  waiting one is immediate (Q-6).
- **`QueueList.tsx`** — the Q-11 banner "N downloads were paused — Resume
  all" → `resume_all` (from `recoveredPaused` / the `queueRecovered`
  event); the N-6 queue-wide folder-hold banner with the choose-folder
  action (the hold lifts itself); consecutive batch jobs render under a
  collapsible header "Playlist: {title} (finished of total)" (Q-2).
- **`ConfirmDialog.tsx`** — plain translucent backdrop, `alertdialog`,
  no blur, no animation. **`Tooltip.tsx`** — CSS-only bubble on hover and
  focus (U-6, no animation loops).
- **`DownloadTab.tsx`** — link field (classify badge/hint kept), mp3/video
  pills, the primary "Add to queue" button (Q-1), the queue list below.
  Enter in the field adds immediately; Ctrl/Cmd+V anywhere in the tab
  outside a text field pastes into the field and calls `onLinkPasted`;
  Esc in the field calls `onCancelPreview` — both are no-op hooks until
  the preview PR fills them.
- **`App.tsx`** — enables the quit guard once at startup
  (`set_quit_guard(true)`), answers `quitRequested` with "Quit? N
  downloads will be paused and can be resumed next time." (Quit →
  `confirm_quit`, Stay), and Ctrl/Cmd+1/2/3 switch tabs.
- **Legacy removal (Rust).** `start_download` (~440 lines), `StartOutcome`
  and the `running` AtomicBool deleted; the mirror is gone: `QueueEvent`
  gained `Log { id, line, phase }` (narrative lines are job-keyed now and
  feed the active row's engine log), `DownloadEvent` lost
  `Started/Progress/Finished/Log` and gained `JobLog` + `AppLog` (the two
  store-failure diagnostics no row owns). Dead with the path:
  `file_title`, `history_entry`, `presets::PRESET_IDS` (the
  every-preset-parses test now owns its id list), lib.rs's unused
  downloader imports. `proxy::mask` stays with `#[allow(dead_code)]` and
  a comment: it is X-5's rule with its tests beside it; the UI masks in
  TS today and G-5 diagnostics will call it.
- **Tests.** `download-tab.test.tsx` rewritten against the queue (add +
  preset mapping, Enter, the paste hook, E-1 in a row, one primary
  action, retry via `retry_job`, the E-3 offer, the keyed engine log) —
  coverage moved, not deleted; `cookie-flow.test.tsx` rewritten onto the
  failed row; `queue-ui.test.tsx` new (rows per state, indeterminate, hold
  prose, countdown, N-7 with force-resume, Space, batch header count and
  collapse, cancel confirm vs immediate, recovery banner, Open/noHandler,
  menu actions, dismiss, removal, folder hold, coalescing burst,
  labels/tooltips, `get_queue` seed); `app.test.tsx` gained the quit
  dialog and Ctrl+1/2/3, and the two theme assertions sit inside
  `waitFor` now (kept verbatim — they flaked once on a slow macOS runner
  because the effect applies the theme one tick after the label rendered).

## Why it is built this way

- **Full-row snapshots + memoized rows** is the Q-13 contract the queue PR
  chose; the UI only has to stay honest: keyed list, stable handlers,
  `memo`. The 100 ms coalescing lives in the hook (not the row) so rows
  stay pure and the burst logic is testable without the backend.
- **Snapshot-merge on apply** — the test suite exposed that a `get_queue`
  resolving AFTER a `queueJob` event wiped the row; in production the same
  race exists between mount and the first snapshot. Merging by id makes
  events authoritative for jobs they introduced.
- **The menu is a real button + conditional div**, not `<details>`: RTL
  (and some assistive tech) sees a `summary` as role `summary`, not
  `button`, so the aria-label was unreachable as a button.

## What went wrong (and how it was found)

1. **Five two-argument `emit` call sites survived the signature change**
   (the `cancel_job` path, two 8-space-indented `emit_job` calls the
   12-space replace-all missed, and `DownloadEvent::Log` used by the
   history/queue store-failure diagnostics in lib.rs). cargo check listed
   them one by one; the diagnostics became `AppLog`.
2. **Clippy `-D warnings` flagged four helpers only `start_download` ever
   used** (`file_title`, `history_entry`, `PRESET_IDS`, and — via its
   test — `proxy::mask`). The first three are deleted; `mask` is kept
   with `#[allow(dead_code)]` + a comment (X-5's rule, tested; the UI
   masks in TS; G-5 will call it).
3. **The `get_queue`/event race** (above) failed three tests and produced
   the merge.
4. **Bytes expectations**: `formatBytes` is base-1024 — 45,000,000 bytes
   is "42.9 MB", the first test asserted 45.0.
5. **The old app.test tests reached into the removed card** ("preflight
   blocks Download" queried a button named /download/ — the button is
   "Add to queue" now; the settings-refetch test clicked the old cookie
   banner) — both rewritten against the queue/row surfaces.
6. **The queue screenshot's first run typed into nothing**: the click at
   physical y=340 landed above the link field (the field starts around
   y≈370 at GDK_SCALE=2). Retried at y=410; the rows render.
7. **`real_ytdlp_override_passes_verification` failed once under load**
   (clippy compiling in parallel) — the known flake; green on the re-run.

## Evidence

- vitest: 70 → **88** (6 files, all green); `npm run build` green.
- cargo: 245 → **243** (the legacy-mirror test and the mask-argv test went
  with their features; everything else kept), clippy `-D warnings` clean,
  `check-brand.sh` green — re-run in the final gate batch of this
  iteration.
- Screenshots (both themes, 800×600, in this folder):
  `13-download-dark.png` / `13-download-light.png` (link field, mp3/video,
  "Add to queue"), `13-queue-dark.png` / `13-queue-light.png` — queue rows
  ARE visible: an added job's row (thumbnail placeholder, title, "Other
  site" badge, "Queued", hold prose) plus the N-6 "Choose a download
  folder" banner — the sandbox HOME has no Downloads folder, so the real
  folder-hold path shows itself. The failed-row error card is exercised by
  the tests, not in these screenshots (the engine in the sandbox refuses
  the URL but the capture caught the rows pre-failure in the visible
  crop).
- CI: linked in the pull request (no push from this iteration, per the
  ground rules).

## How to work with it

- Row states/events: everything renders from the `Job` snapshot
  (`queueJob`); removal is `queueRemoved`; recovery is `recoveredPaused`
  (snapshot) or `queueRecovered` (event). Hold reason keys map to prose in
  `src/strings.ts` (`QUEUE`), as do all row/banner/dialog strings (S-5).
- The block shape on the wire is `{ kind: "needs_space" | "folder_not_writable", ... }`
  with snake_case variant names and field names (serde renames the
  VARIANTS only — no `rename_all_fields` on the enum); the frontend type
  mirrors that.
- Tests: `npx vitest run`; the queue harness mocks `invoke`/`listen` like
  the other suites and drives the UI by emitting `download-event` payloads.

## Left open

- The link preview PR fills `renderThumbnail`, `onLinkPasted` (paste →
  preview) and `onCancelPreview` (Esc) — all three hooks exist and are
  covered by tests with no-ops.
- U-2's "live engine log for the SELECTED job" panel is the preview PR's
  layout decision; meanwhile an ACTIVE row shows its own last log lines
  under "Engine log".
- Non-YouTube playlist rows still ride the documented `#entry=` fragment
  gap from PR 7.
- The screenshots show queued/held rows and the folder-hold banner, not a
  mid-download progress bar or a failed-row error card — those are covered
  by tests; a fuller visual pass can happen at the release-screenshot run.
