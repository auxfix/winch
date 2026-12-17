# 31 — Instagram duplicate filenames get Chrome-style numbers

| | |
| --- | --- |
| Iteration | 31 |
| Branch | `fix/instagram-filenames-legal` (branched from `main` / `fdb13ba`) |
| Issue | [#64](https://github.com/auxfix/winch/issues/64) — `[P1] [all platforms] Instagram profile downloads get the same filename and overwrite each other` |
| Pull request | [#66](https://github.com/auxfix/winch/pull/66) — merged by the owner as `c53307d` (2026-12-17); main CI [50063797344](https://github.com/auxfix/winch/actions/runs/50063797344) green |
| Commit | `a6016d6` (fix), `522416d` (legal changelog links); merged in `f8f3b57` on `main` |
| CI | run [50053786828](https://github.com/auxfix/winch/actions/runs/50053786828) attempt 2 — **success** (macOS requeued after runner cancellation; includes Release rehearsal) |
| Tests | cargo **286 → 287**, vitest **160** unchanged |

## Request and goal

The owner reported that downloading several videos from one Instagram profile
gives every file the same name (for example `Video by maksimlebedevml.mp4`),
so each new download overwrites the previous one and only the last survives.
The requested workaround is the simplest browser-style numbering: if a file
with the name exists, save the next one as `name (1)`, then `name (2)`, and so
on. This iteration implements #64 together with #65 (legal information) on
one branch.

## What was built

- **`src-tauri/src/filenames.rs` — `free_target` numbering changed.** The
  first free target is now `base.ext`, then `base (1).ext`, `base (2).ext` …
  (space before the parentheses, Chrome-style). The doc comment and
  `collision_gets_the_next_free_number` test were updated to expect
  `(1)` then `(2)`.
- **`src-tauri/src/queue/mod.rs` — collision probe now runs in the real
  destination folder.** `use_subfolders` and the platform subfolder are
  resolved before calling `free_target`; the probe directory is
  `folder/<Platform>` when subfolders are on (the default) and `folder`
  otherwise. The returned stem feeds both the `-o` template and `output_base`
  / history, so the engine writes to the numbered target.
- **`src-tauri/src/queue/tests.rs` — regression test
  `duplicate_title_gets_next_chrome_number_in_subfolder`.** It precreates
  `Instagram/Video by maksimlebedevml.mp4` and
  `Instagram/Video by maksimlebedevml (1).mp4`, gives the job that metadata
  title and an Instagram URL, then asserts `output_base` is
  `…/Instagram/Video by maksimlebedevml (2)` and the original file still
  contains `first`.

## Why it is built this way

With `subfolders` defaulting to `true`, yt-dlp writes to
`folder/<Platform>/<base>.%(ext)s`, but the queue used to call
`free_target(&folder, &base, ext)` before resolving the subfolder. The probe
therefore always looked at the empty root folder, returned the unnumbered
base, and passed the same `-o` target for every same-title job. Probing the
actual destination directory is the root-cause fix; Chrome-style `(1)`
numbering with a space matches the owner's request and familiar browser
behaviour. `free_target` still never overwrites or skips a number and
`symlink_metadata` counts symlinks as occupied.

## What went wrong

1. **The first regression test passed against the old code.** Precreating a
   root-level `Video by maksimlebedevml.mp4` made the old root-only
   `free_target` start at `(2)`, which accidentally matched the expected
   numbered result. Creating the fixtures only inside `Instagram/` made the
   old code return the unnumbered base and produced the intended RED failure.
2. **`cargo test` with two filters failed** with "unexpected argument"; the
   two filters were run as separate commands.
3. **Keeping `output_base` and the `-o` format in sync** required deriving
   both from the same `target_dir`/`final_base`; the new queue test and the
   full suite cover both paths.

## Evidence

- RED before the fix: `collision_gets_the_next_free_number` expected
  `base (1).mp3` but got `base (2).mp3`; the queue test expected
  `Video by maksimlebedevml (2)` but got `Video by maksimlebedevml`.
- GREEN after the fix: both tests pass; full `cargo test` **287 passed**;
  `cargo clippy --all-targets` clean; `npx vitest run` **160 passed**;
  `npm run build` clean.
- Issue: https://github.com/auxfix/winch/issues/64
- PR: https://github.com/auxfix/winch/pull/66 (CI run 50053786828 attempt 2 success)

## How to work with it

- Run Rust gates from `src-tauri` with `unset ARGV0;` and
  `CARGO_TARGET_DIR=/home/auxfix/code/mii/cargo-target cargo test`.
- If another download path ever chooses a filename, it must probe the
  directory the engine actually writes to and derive both the output template
  and the recorded base from that result.
- Manual verification still to do: download two videos from one Instagram
  profile in a built app and confirm the second lands as
  `Video by <user> (1).mp4` inside `Instagram/` while the first is untouched.

## Left open

- Live duplicate-title run against the real engine in a built app (not done
  in this iteration; the queue test uses the scripted runner).
- With `parallel_per_platform` raised above its default `1` in a hand-edited
  settings file, two same-platform jobs prepared before either file exists
  could still pick the same target; the UI does not expose that setting.
- Windows/macOS manual testing of the fix; CI builds all three OSes but the
  local Rust run only compiles the Linux paths.
