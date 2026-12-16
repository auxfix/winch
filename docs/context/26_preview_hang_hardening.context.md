# 26 — Instagram Reels paste hang hardening (#61)

| | |
| --- | --- |
| Iteration | 26 |
| Branch | `fix/v0.1.1-followups` |
| Pull request | [#62](https://github.com/auxfix/winch/pull/62) on `auxfix/winch` — the owner merges |
| Request | issue #61: "this uri cause app hangs https://www.instagram.com/reels/DhAefkaTxkj/" |
| Tests | metadata pipe/timeout 2, preview watchdog 1 (inside cargo 286 / vitest 160) |

## Request and goal

The owner reported that pasting an Instagram Reels URI hangs the app. Issue
#61 was added to the v0.1.2 batch with a P1 bug label, platforms and preview/UI
areas; the app must never sit indefinitely on a stuck metadata probe.

## What was built

- **Backend `metadata::run` output collection:** stdout/stderr readers now
  send their buffers over channels; after the child exits, their join waits
  with one shared 1-second deadline instead of blocking forever if a
  grandchild (ffmpeg/deno) still holds the pipe open. Cancelled/timeout
  paths return immediately without joining readers.
- **Tests:** `run_does_not_hang_on_a_grandchild_holding_the_pipes` (a shell
  fixture backgrounds `sleep 2` and exits; returns in ~1 s) and
  `run_times_out_and_kills_a_hung_engine` (`sleep 5`, 150 ms timeout).
- **Frontend watchdog:** `usePreview` sets a 30 s `PREVIEW_WATCHDOG_MS`
  timer per preview request; on expiry it clears the in-flight request,
  invokes `cancel_metadata`, sets the timeout error sentence from
  `src/strings.ts` (`PREVIEW.timeout`) and ignores any late answer.
- **Test:** `tests/download-ui.test.tsx` uses fake timers and a deferred
  `fetch_metadata` to assert the error, the `cancel_metadata` call and that
  a late resolve cannot resurrect the card.

## Why it is built this way

The probe already had a 25 s timeout and per-request cancel, but a child
process that exits while a grandchild keeps stdout/stderr open could still
make the reader join block indefinitely. Bounding that join at the Rust seam
fixes the backend; the frontend watchdog is defense in depth so any future
backend stall (or a broken pipe path) becomes a visible timeout error with a
cancel rather than an endless loading state. Timers are cleared on
unmount/cancel/replacement so a stale preview never cancels a newer request.

## What went wrong

- **The reported hang did not reproduce on Linux:** local yt-dlp
  `2026.12.10.232943` and the AppImage-bundled `2026.12.14.235905` both
  extracted the reel in ~3–4 s (direct and through the local socks proxy).
  The v0.1.1 AppImage preview showed "Video by revel.production", channel,
  resolutions and thumbnail; mp3 and video downloads completed in ~6 s and
  wrote history. Paste via a custom X11 clipboard helper was inconclusive
  because WebKitGTK requested its custom pasteboard format; typing the URL
  worked. So the fix is a defensive hardening, not a confirmed reproduction.
- `run_does_not_hang_on_a_grandchild_holding_the_pipes` first took ~2 s
  because stdout and stderr each got a separate 1 s timeout; replaced with
  one shared `output_deadline` so the bound is truly ~1 s.

## Evidence

- `cargo test` 286 passed, including the two new metadata tests;
  `npx vitest run` 160 passed, including the watchdog test.
- Live attempt log: direct and proxied Instagram metadata ~3–4 s; AppImage
  v0.1.1 preview/download ~4–6 s; no hang observed on Linux/Xvfb. Issue #61
  labels/type (bug, P1, manual-test, all platforms, preview, ui) were set.
- PR/CI run link is added on the PR.

## How to work with it

The backend bound is the shared 1 s deadline in `metadata::run`; do not make
it unbounded again when changing pipe handling. If a new preview state is
added, keep the watchdog cleanup in `cancelInflight`/unmount. Add new hang
shapes as Unix fixture tests behind `#[cfg(unix)]` plus a vitest watchdog
case, never a live network test.

## Left open

The owner's exact hang could not be reproduced on Linux; if it persists on
Windows/macOS or with a particular Instagram response, capture the engine
log and whether the UI shows the 30 s timeout sentence. Windows/macOS live
verification of the branch build remains manual.
