# 16 — The history store: capacity, cached thumbnails, safe deletion (PR 9, Rust half, `feat/history`)

| | |
| --- | --- |
| Assignment | §6.9 H-1…H-3, H-6…H-10, H-12 (the Rust parts; the UI half — H-4, H-5, H-7 actions, H-11 pagination — appends here when it lands), §6.11 L-1…L-5 exist already, §12, §13.1 |
| Branch | `feat/history`, created from `feat/download-ui` @ `7b40756`, one commit (this half) |
| Result | `src-tauri/src/history.rs` rewritten (entry model, 1,000-entry cap with eviction, thumbnail cache, records-only remove/clear, batched file check, `TrashBridge` + typed deletion errors); `src-tauri/src/thumbnail.rs` gained `fetch_bytes` (`fetch` is a thin data:-URL wrapper over it — same https + allowlist + size-cap checks); `src-tauri/src/queue/{mod,tests}.rs` carry channel/duration/thumbnail from the metadata pass to the entry; `src-tauri/src/lib.rs` wires the cache dir, spawns the fire-and-forget cache and registers four new async commands; `Cargo.toml` adds `trash = "5"` |
| Gates | cargo 243 → **253**, clippy `-D warnings` green, frontend untouched (vitest 123, `npm run build`, `check-brand.sh` re-run at the end). CI evidence: not pushed at the time of writing — the UI half lands on this same branch and its run is the evidence for both halves |

## Request

The Rust half of PR 9 of the v0.1.0 assignment: turn the 0.0.x-era history
JSON (200 entries, url/title/mode/ok/ts) into the §6.9 store — the full H-2
entry model, the H-3 capacity with eviction, the locally cached thumbnail
(H-2 "so the tab works offline"), the H-6 batched file check, the H-7/H-9
records-only removal rules, the H-8 trash/permanent deletion with its typed
errors, while H-1 stays true (only completed/failed jobs write) and H-10
holds (0.0.x entries load with derived defaults, platform inferred from the
link). No UI — that is the next step on this branch.

## What was built (this half)

- **Entry model (H-2, H-10).** `HistoryEntry` gained: `id`, `platform`
  ("youtube" | "instagram" | "vk" | "rutube" | "other"), `channel`,
  `durationSecs`, `thumbnailUrl`, `thumbPath`, `quality`
  ("1080p"…/"best"), `container` (the real file extension),
  `fileSize`, `status` ("completed" | "failed"), `startedAtMs`,
  `finishedAtMs` — beside the existing url/title/mode/ok/ts/error/
  preset/selector/batch fields. The file stays ONE JSON array;
  everything is `#[serde(default)]`, so a 0.0.x-shaped entry loads with
  defaults and `load()` derives the rest: a stable `legacy-<index>` id
  (so commands can address old entries), the platform via the pure
  `infer_platform` (the existing offline classifier in `platform.rs`;
  unclassifiable links → "other"), the status from `ok`, both times from
  the legacy `ts`. Nothing is rewritten on load.
- **Queue wiring (H-1, H-2).** `queue::Meta` and `Job` carry `channel`,
  `duration_secs` and `thumbnail`/`thumbnail_url` from the metadata pass
  (`#[serde(default)]` on the Job fields keeps older `queue.json` files
  loadable); `history_entry_for` fills the new fields — start time is the
  job's creation ms, finish time is the write moment, quality recomputed
  from the options (0 = best), size from the engine's reported total.
  H-1 was already structural (only `finalize_completion` and
  `finalize_failure` call `write_history`); `cancelled_jobs_never_write_
  history` existed, `paused_jobs_never_write_history` was added.
- **Capacity + thumbnail cache (H-3, H-2).** `HISTORY_MAX` 200 → 1000;
  append splits off everything past 1,000 (oldest first — entries are
  newest-first) and deletes each evicted entry's `thumbnails/<id>` file.
  A completed job's thumbnail is cached by `write_history` in lib.rs:
  fire-and-forget `tauri::async_runtime::spawn` → `history::cache_
  thumbnail` → `thumbnail::fetch_bytes` (THE allowlisted door) → atomic
  `.part` → rename under app-data `thumbnails/`. A failure of any of
  that is ignored and can never fail the job. `load()` fills `thumbPath`
  when the cache file exists (one `read_dir`), which is how the tab stays
  functional offline without the store rewriting history.json. Ids are
  sanitized before they become paths (`thumb_path` refuses "", ".", "..",
  `/`, `\`, NUL).
- **Commands (H-6…H-9), all `#[tauri::command(async)]`:**
  `check_history_files(ids)` → `[{ id, exists }]` in input order
  (H-6); `remove_history_entries(ids)` → removed count — records only,
  files and cached thumbnails untouched (H-7/H-9); `clear_history()` →
  removed count — records only (H-9); `delete_history_file(id, mode,
  confirmed)` (H-8): `mode: "trash"` moves the file to the system trash,
  `mode: "permanent"` is refused with `confirmationRequired` unless
  `confirmed: true`, and only after the file is gone is the entry
  removed. Typed errors (`DeleteFileError`, serde `tag = "error"`):
  `entryNotFound`, `noFile`, `fileMissing`, `noTrash`,
  `confirmationRequired`, `deleteFailed` — each carries the `path`/name
  for the confirmation dialog. The system calls sit behind the
  `TrashBridge` trait; production `RealTrash` is the `trash` crate
  (Windows Recycle Bin, macOS Trash, freedesktop trash — so `has_trash`
  is true on every first-class platform), tests drive a `FakeTrash`
  including the no-trash platform that answers `noTrash`.
- **Licensing:** `trash` v5, MIT OR Apache-2.0, recorded in
  `THIRD-PARTY-LICENSES.md` (rule 6).

## What went wrong / how it was found

- The first compile had three failures: `response.bytes()` yields
  `Bytes`, not `Vec<u8>` (needed `.to_vec()`); `history_entry_for`
  borrowed `file_path` after moving it into the struct literal
  (compute `container` first); and the rewritten history.rs kept the
  fully-qualified `serde::Serialize` derives while also importing the
  names (unused import).
- Two of my own new tests were wrong, not the code: `put_file(.., "..")`
  cannot create a file named `..` (it resolves to the parent directory —
  IsADirectory), and the "entry without a file" case reused the helper
  that sets a default `file_path`, so it hit `fileMissing` instead of
  `noFile`.
- Clippy `-D warnings` rejected five collapsible `if`s; let-chains
  (`&& let Some(x) = …`) are used instead — fine on edition 2024.
- The old `fetch` returned the response's real `content_type` in the
  data: URL; the first refactor stubbed it to `image/*` — caught before
  compiling and fixed by returning `(content_type, bytes)` from
  `fetch_bytes` so the webview keeps getting `image/jpeg` etc.

## Evidence

- `cargo test`: 243 (base `7b40756`, measured via `git stash`) → **253**
  passed, 0 failed; the 10 new: legacy defaults + inference (YouTube, VK,
  non-link), eviction at 1,000 (oldest gone, its thumb gone, survivor's
  stays), batched existence (present/missing/no-path/unknown id),
  removal keeps files (+ unknown id no-op), clear keeps files, thumbPath
  fill + hostile ids, trash behind the fake, permanent with
  confirmation, permanent refused without it, no-trash typed error,
  deletion negative matrix, plus the queue's paused-writes-nothing test
  and the kept PR-3 store tests.
- `cargo clippy --all-targets -- -D warnings`: green.
- PR 6's CI bullet (run for its head `7b40756`):
  [run 48968388517](https://github.com/auxfix/winch/actions/runs/48968388517).
- Not verified here (honest gaps): the real trash move on Windows/macOS
  (the crate's own test suite covers the platforms; this repo's CI
  bundles don't run desktop-trash tests), and the offline rendering of
  `thumbPath` in the webview — that needs the asset protocol decision of
  the UI half.

## How to work with this

- The UI consumes `get_history` entries (camelCase; `platform`, `status`,
  `thumbPath`, `fileSize`, `container`, `quality`, `startedAtMs`,
  `finishedAtMs` now always filled after load) and the four commands
  above; `check_history_files` should be re-issued on tab activation and
  after any file action (H-6).
- A new history behaviour gets a table-driven test in
  `src/history.rs` next to the others — temp dirs only, never the real
  app-data; a new engine outcome still belongs to `queue/tests.rs`.
- Eviction and the cache assume `HistoryStore::with_thumbs_dir` is wired
  in lib.rs setup; a store without it simply never deletes or reports
  thumbnails.
