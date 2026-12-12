# 12 — The queue engine (PR 7, `feat/queue`)

| | |
| --- | --- |
| Assignment | §6.5 Q-1…Q-13, plus §6.4 N-4/N-5/N-6/N-7, §6.6 A-4, §6.8 (auto-retry flags), §6.2 M-6/M-7, §6.10 (queue settings rows), §6.9 H-1, §12, §13.1 |
| Branch | `feat/queue`, stacked on `feat/formats` (`d3acf5d`), one commit |
| Scope | Rust core only — the queue's UI is the next PR (the plan's PR 6, built after this one because its primary button is "Add to queue") |
| Result | `src-tauri/src/queue/{mod,runner,tests}.rs` new; `lib.rs` wires 11 queue commands, the `QueueHost` seam, the legacy event mirror and quit-time shutdown; `history.rs` gained the `batch` field; cargo 208 → **234** tests, vitest unchanged |
| Gates | `npx vitest run`, `npm run build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `check-brand.sh` — green locally; the CI run is linked in the pull request |

## Request

Build the queue engine of §6.5: a persistent job queue with a FIFO
scheduler (concurrency + per-platform caps), pause/resume/cancel/retry,
automatic retries for transient errors, the stall watchdog, quit-time
recovery via `queue.json`, per-job events on the existing
`download-event` channel — and keep every per-job check PR 5 built
(folder, space, live refusal, cookie chain, update-engine offer,
history). All of it testable without an engine or network.

## What was built

- **`queue/runner.rs` — the seams.** `Clock` (real `SystemClock` vs a
  virtual test clock whose `sleep_ms` advances time), `Runner`
  (`RealRunner` wraps `run_engine_tracked` with the bundled-tools `PATH`
  prepended; tests script a fake), and `RunControl`: the per-run stop
  channel (`REASON_PAUSE/CANCEL/QUIT/STALL`), the child slot the pause/
  cancel/quit commands kill, the stall-watchdog signals (`touch`,
  `finish`) and a `generation` number so a superseded run can never
  finalize a job a newer run owns.
- **`queue/mod.rs` — the model and the engine.**
  - `Job`: id, url, mode, options (`DownloadOptions`, now
    `pub(crate)` + `Serialize`), platform, title, batch (id/title/
    total/index), state, `held` + `hold_reason` +
    `block` (`FolderNotWritable` / `NeedsSpace`), progress fields,
    error class/sentence/tail, offer-update-engine, MKV note, file
    path, `output_base` (partial-file glob anchor), preset label +
    selector, retry bookkeeping (`retries_used`, `retry_attempt`,
    `retry_total`, `retry_in_secs`, `next_retry_at_ms`), cookie/MKV
    rescue flags, `space_bypassed`, created-at.
  - Eight states (§6.5); `legal_transition` is the tested table and
    `set_state` rejects everything else — commands on a job in the
    wrong state return `Err`, never corrupt the machine.
  - Scheduler `tick()`: FIFO over the jobs vec, `parallel_downloads`
    clamped 1–5, `parallel_per_platform` ≥ 1, retry-waiting jobs are
    dispatched when due. Per-platform holds carry
    `hold_reason = "waiting_for_platform"` (the prose
    "waiting for another {Platform} download" is composed in the UI —
    S-5 keeps user-visible text in `src/strings.ts`).
  - Pause (Q-4): active → child killed, partials kept, `paused`;
    waiting → marked `paused`. Resume (Q-5): same selector, pct/speed/
    eta reset to `None` until the engine reports again. Cancel (Q-6):
    active → killed, partials deleted unless `keep_partial`, job
    removed, NO history (H-1/E-2); waiting/paused → removed outright.
    Retry (Q-7) re-queues a failed job in place reusing partials;
    `restart_job` deletes them first (glob from `output_base`:
    `.part`, `.part-FragN`, `.ytdl`, `.temp`, intermediate `.fNNN`).
  - Automatic retries (Q-8): only `network`, `rate_limited` and the
    watchdog's `stall` class; at most `retries` (0–5, default 2);
    15 s then 60 s; the countdown ("Retrying in 12 s (2 of 3)") is
    `retry_in_secs` + `retry_attempt` + `retry_total`, refreshed per
    tick. §6.8's table says `postprocess_failed` retries "once" — this
    PR followed the PR brief instead (transient = the three classes
    only). PR 8 closed the deviation: `postprocess_failed` now gets
    exactly ONE automatic retry (`queue::auto_retry_budget`), with the
    same 15 s first delay, independent of the `retries` setting.
  - Stall (Q-9): a per-run watchdog thread checks the no-output window
    against `stall_timeout_secs` and turns it into a transient failure;
    the engine's own retries stay enabled (they are just engine argv).
  - N-6: the folder check runs per job at start; on failure the job
    gets `block = FolderNotWritable` + `hold_reason = folder_not_writable`
    and `hold_folder` stops ALL dispatches; the hold lifts by itself
    once the folder is writable again. N-7: short space →
    `block = NeedsSpace { required, free }`, held;
    `resume_job(force = true)` continues anyway. M-6: live refusal;
    A-4: the cookie chain retried once without cookies per job; E-3:
    update-engine offered on auth/unsupported/not-found failures when
    the engine build is stale. History is written only on completion or
    final failure (H-1), carrying the PR 4/5 fields and now `batch`.
  - Quit + recovery (Q-10…Q-12): `shutdown_quit` stops all children,
    saves the queue with running → paused and waiting → held; startup
    (`Queue::new` → `recover_jobs`) drops terminal jobs, maps running
    → `paused`, waiting → `queued` + `held = true` +
    `hold_reason = "recovered"`, counts the paused for the UI banner
    (`recovered_paused` in `get_queue`). Nothing starts by itself;
    `resume_all` (or a single resume, or a new add — an explicit
    action) releases. Persistence via the host's atomic
    `write_json_atomic` into app-data `queue.json`, unfinished jobs
    only.
  - Events (Q-13): `QueueEvent::Job(row snapshot)` /
    `QueueRemoved` on `download-event` (as `DownloadEvent::QueueJob`,
    `QueueRemoved`, `QueueRecovered`), the Rust throttle kept
    (≥100 ms / ≥1 %, per job because every job runs in its own worker
    thread), narrative lines as `Log`, merge/convert narratives flip
    the row to `postprocessing`.
- **`lib.rs` — the app-side seam.** `QueueHost` implements the queue's
  `Host` trait (settings via the shared store — now
  `Arc<Mutex<SettingsStore>>` so it can be built before `AppState` —
  engine resolution, the metadata probe with request-id cancel,
  folder/space probes, events, history, atomic `queue.json` I/O). Eleven
  new `#[tauri::command(async)]` commands (the async gate reads the
  registration list and stays green). The scheduler runs on a 250 ms
  timer thread plus a tick whenever a slot frees. `RunEvent::Exit` now
  calls `queue.shutdown_quit()` before the legacy child kill.
- **The legacy mirror (transition).** The queue ALSO emits the old
  `started` / `progress` / `finished` / `log` shapes for the MOST
  RECENTLY STARTED job (`legacy_current` — set at each dispatch, so a
  finished job stops mirroring as soon as the next one starts). Today's
  Download tab and its tests keep working unchanged; the mirror
  disappears in the queue-UI PR.

## Why it is built this way

- **Three seams (host, clock, runner)** instead of one: every rule of
  §6.5 is a state-machine property, and the only way to test a 15 s / 60 s
  backoff or a 180 s stall deterministically is a virtual clock and a
  scripted engine. The fakes live in `queue/tests.rs`; production wiring
  is 40 lines in `lib.rs`.
- **The full-row snapshot event** (`QueueEvent::Job`) rather than fine
  deltas: Q-13's "only the affected row re-renders" is about the UI
  keyed by job id; one snapshot per change keeps the UI PR trivial and
  the events self-contained.
- **Generations on `RunControl`**: a pause racing a resume used to let
  the OLD run's finalize re-pause the job the NEW run had just started
  (found by the pause-all/resume-all test hanging). Only the current
  generation may finalize or release; superseded runs exit silently, and
  pause/cancel/quit signal every control the job ever had, so no orphan
  run keeps spinning.

## What went wrong (and how it was found)

1. **The watchdog joined forever.** The first watchdog only exited on a
   stop reason or a stall, so `watchdog.join()` after every engine run
   blocked until the stall timeout — every attempt "ended" as a stall.
   Fix: `RunControl::finish()` set right after the run returns, checked
   by the watchdog alongside the stop reason.
2. **A stuck test binary (0.8 % CPU).** The recovery test hung: its
   loaded fixtures all had the id `"j"`, so multiple dispatches fought
   over one controls entry and one job row. Fix: unique fixture ids —
   and the generation guard above now makes the underlying race
   harmless even if ids ever collide.
3. **The A-4 chain hid behind the defaults.** With default settings the
   "Other sites" profile is `browser`, so YouTube resolves cookies and
   an auth-shaped failure retried WITHOUT cookies first (correct app
   behavior!). Tests that expected a single auth failure hung on an
   unscripted second attempt. Fix: the affected tests script the second
   attempt; the fake runner deliberately hangs when unscripted so such
   gaps can't pass silently.
4. **Clippy**: `match` → `matches!` in the transition table, two
   `large_enum_variant` allows with comments (a full row per event is
   the point), `too_many_arguments` on the host's metadata probe.

## Evidence

- cargo test: **234 passed** (208 before; +26 queue tests), clippy
  `-D warnings` clean, vitest unchanged, `npm run build` green,
  `check-brand.sh` green — all re-run in the final gate batch of this
  iteration.
- The 26 queue tests cover: the full legal-transition table plus
  illegal-command rejections; the whole happy path incl. the
  postprocessing hop; same-link-twice; the playlist batch; FIFO;
  concurrency cap; per-platform cap + hold reason; pause keeps partials;
  resume resets the percentage; cancel deletes partials (and the
  keep-partial setting); restart deletes partials; the transient-class
  retry table (network/rate_limited/stall retry; auth/not-found/
  postprocess-failed/unknown fail for good); the 15 s/60 s backoff and
  exhaustion; the stall; history for completed/failed and NEVER for
  cancelled; the cookie chain; the folder hold and its self-lift; the
  space wait and force-resume; persistence (unfinished only + JSON
  round trip); recovery mapping + held-until-released; quit mapping;
  the legacy mirror; pause_all/resume_all; progress bytes.
- CI: the run on this head is linked in the pull request (no `gh` write
  commands from this iteration, per the ground rules).

## How to work with it (for the queue-UI PR)

- **Commands** (all `#[tauri::command(async)]`, all returning
  `QueueSnapshot` = `{ jobs: Job[], recoveredPaused: number, hold:
  string | null }`, errors as strings):
  `add_to_queue(url, options?)`,
  `add_playlist(url, entryIds, options?)` (entry ids: full URLs pass
  through, YouTube 11-char ids become watch URLs — other platforms have
  no generic per-entry id URL, foreign ids ride as `#entry=` fragments,
  a documented gap),
  `pause_job(id)`, `resume_job(id, force?)`, `cancel_job(id)`,
  `retry_job(id)`, `restart_job(id)`, `pause_all()`, `resume_all()`,
  `dismiss_job(id)`, `get_queue()`.
- **Events** on `download-event`: `{type: "queueJob", job}` (full row),
  `{type: "queueRemoved", id}`, `{type: "queueRecovered", paused}` —
  plus the legacy mirror (below) until the UI PR lands.
- **`Job` fields** (camelCase): `id, url, mode, options, platform,
  title, batch {id, title, total, index}?, state, held, holdReason,
  block {kind: folderNotWritable|needsSpace, …}?, pct?, bytesDone?,
  bytesTotal?, speed?, eta?, phase?, errorClass?, errorSentence?,
  errorTail?, offerUpdateEngine, note?, filePath?, outputBase?,
  presetLabel?, selector?, retriesUsed, retryAttempt?, retryTotal?,
  retryInSecs?, nextRetryAtMs?, cookieRetried, mkvRetried,
  spaceBypassed, createdAtMs`.
- **States**: `queued, preparing, downloading, postprocessing, paused,
  completed, failed, cancelled`. Hold reasons: `waiting_for_platform`,
  `folder_not_writable`, `needs_space`, `recovered` (map to prose in
  `src/strings.ts`; the platform name comes from `job.platform`).
- **Banner**: `recoveredPaused > 0` → "N downloads were paused — Resume
  all" → `resume_all`. `hold === "folder_not_writable"` → the
  choose-folder banner; it clears itself when the folder is writable.

## Left open

- The legacy `start_download` command and the queue are two parallel
  entry points until the UI PR wires the tab to the queue; the
  `running` AtomicBool guard applies only to the legacy path.
- The queue-UI PR must remove the legacy event mirror
  (`legacy_current` + the `LegacyEvent` plumbing) once the tab listens
  to the job-keyed events.
- Non-YouTube playlists need per-entry URLs from the preview to queue
  properly (the fragment fallback will fail per entry); the preview's
  full URLs already pass through `add_playlist` untouched.
- `postprocess_failed` does not get its §6.8 "once" auto-retry (the PR
  brief's transient list wins); revisit if the assignment's table is
  taken literally later.
- The scheduler tick runs every 250 ms; a sub-second latency guarantee
  for retry starts was not needed by the contract and is not provided.
