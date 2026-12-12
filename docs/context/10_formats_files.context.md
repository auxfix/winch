# 10 — PR 5 (core half): metadata command, six output presets, safe file names, folder and space checks

| | |
| --- | --- |
| Iteration | 10 — pull request 5 of the v0.1.0 assignment ([`ASSIGNMENT-v0.1.0.md`](../../ASSIGNMENT-v0.1.0.md), §9 row 5), **Rust/core half** (items 1–4); the UI half (picker, phase display, CSP, screenshots) completes this file on the same branch |
| Branch | `feat/formats`, stacked on `feat/auth-network` (`9d9b0ca`) |
| Rules | M-2 (metadata-only preview), F-1…F-9 (output formats), N-1…N-7 (file names, folders, space), §6.1 P-7 (per-platform impersonate), §6.5 Q-5 (resume — respected: the output template and partial-file discovery do not block it) |
| Files | `src-tauri/src/{presets,filenames,metadata}.rs` (new), `src-tauri/src/{lib,downloader,history,auth}.rs`, `src-tauri/Cargo.toml` (+ lockfile), `CONTEXT.md`, `AGENTS.md`, `THIRD-PARTY-LICENSES.md` |

## The request

"PR 5 — feat/formats", core half: the metadata command (M-2) with a 25 s
cancellable timeout, the platform's cookies/proxy applied and pure JSON
parsing; the six output presets as data with a pure preset+options →
yt-dlp argv function implementing F-1…F-6, the F-3 MKV rescue, F-7/F-8
recordings and the F-9 phase classifier; the filename template engine,
triple-OS sanitizer, platform subfolders, collision-free targets, partial
siblings, folder probe and space math (N-1…N-7); the download start
rewired through all of it while keeping today's single-download
behaviour, events, throttles, history write and kill-on-exit intact. One
commit on `feat/formats`; no push, no `gh` writes — a second agent builds
the UI half after this.

## What was built

- **`src-tauri/src/metadata.rs` (new, M-2).** `metadata_args` builds the
  metadata-only argv (`--dump-single-json --flat-playlist
  --playlist-items 1-100 --no-warnings --skip-download` + cookies/proxy/
  impersonate). `run` spawns the engine, collects stdout/stderr on
  threads, polls `try_wait` against a 25 s deadline and a per-request
  cancel flag (`cancel(request_id)` registry; `cancel_metadata` command),
  kills on timeout/cancel. `parse_metadata` turns the JSON into
  `MetadataInfo` (platform, title, channel, durationSecs, thumbnail,
  kind video|audio|playlist|live, isLive, heights desc/deduped,
  playlist {total, entries ≤ 100}, estimatedBytes, uploadDate, videoId);
  `classify_failure` routes engine failures through `errors::classify`.
  The `fetch_metadata`/`cancel_metadata` commands live in `lib.rs`.
- **`src-tauri/src/presets.rs` (new, F-1…F-9, P-7).** `Preset` (six ids),
  `AudioBitrate` (auto/128/192/320), `CustomFormat` (container, codec
  preferences, fps cap, SDR-only), `FormatOptions` +
  `build_format_args`: resolution as `-S res:N` + `[height<=N]` filters
  with an uncapped last-resort branch (F-1, never an upscale), audio
  extraction only where the preset says so (F-2), `/b` single-file
  branches everywhere (F-4), `--audio-quality` only on converting audio
  presets (F-5), embed flags only for supported toggles (F-6;
  `unsupported_toggles` + the `toggle_support` command carry toggle +
  one-line reason), `selector_string` for F-8, `preset_converts` for
  N-7's 1.5×/1.1×, `classify_phase` for F-9 (Merger → merge, Extract/
  Convert/Embed/Fixup/… → convert, else download), `should_retry_mkv` +
  `swap_merge_to_mkv` + `MKV_NOTE` for F-3. `EngineConfig` gained
  `impersonate` (P-7, from the profile row), `format_args` and
  `output_template`; `build_args` emits them and keeps today's exact
  argv when they are empty.
- **`src-tauri/src/filenames.rs` (new, N-1…N-7).** `validate_template`/
  `render` for the eight tokens (unknown token → error listing them),
  `sanitize` (forbidden + control chars → `_`, reserved device names
  suffixed case-insensitively even with an extension, no trailing
  dot/space, stem capped at 200 chars on a boundary, emoji kept,
  "download" fallback), `subfolder` (display names, `Other`),
  `free_target` (`name (2)`, `name (3)`… — never overwrite, never
  skip), `partial_siblings` (`.part`, `.part-FragNNN`, `.ytdl`,
  `.temp`; `#[allow(dead_code)]` until Q-6's cleanup in PR 7),
  `ensure_folder_writable` (exists + probe file create/delete),
  `space_requirement` (1.5×/1.1×, `div_ceil`), `free_bytes`
  (`statvfs`/`GetDiskFreeSpaceExW`), `format_space` ("Needs about
  2.1 GB, 1.4 GB free").
- **`lib.rs` wiring.** `start_download(url, mode, options?, force?)`
  → typed `StartOutcome` (`started` / `folderNotWritable{reason}` /
  `needSpace{requiredBytes, freeBytes, message}`): running guard →
  preset resolution (explicit option > remembered setting, pulled into
  the legacy mode's family so `{url, mode}` reproduces today's argv) →
  folder probe (N-6) → `Started` event → metadata pass (failure = log
  line + fallbacks, M-7) → live refusal (M-6) → space check unless
  `force` (N-7, failing check ignored) → template validation → render →
  sanitize → `free_target` → `-P <folder> -o [Platform/]<base>.%(ext)s`
  (N-2, F-7) → engine thread (same throttle, events, cookie-retry,
  history write, kill-on-exit) with the F-3 MKV retry once and F-9
  phase on every Progress/Log event. `Finished` gained `note`
  (additive). History entries gained `preset` + `selector` (F-8,
  serde-default so old entries load).
- **Cargo.** `libc` (unix) and `windows-sys` (`Win32_Storage`, windows)
  are direct deps now — both were already in the tree via Tauri, both
  MIT OR Apache-2.0; THIRD-PARTY-LICENSES.md updated in the same change.

## Why it is built this way

- **The resolution cap is filter + sort, not filter alone:** a source
  that only offers above-cap streams must still download something (an
  uncapped last-resort branch), while `-S res:N` keeps in-cap ordering
  preferring the cap. Strictly failing when nothing ≤ cap exists would
  violate "a download never fails just because…" more than returning a
  bigger file than asked.
- **Universal MP4 converts via the engine's merge, not a forced
  re-encode:** a pure argv builder cannot branch on the site's stream
  inventory, so the `-f` chain prefers `avc1+mp4a` natively (remux
  only), and when only incompatible streams exist the merge into MP4 is
  attempted with F-3's MKV fallback behind it — a full H.264 re-encode
  trigger is left to a later iteration informed by the metadata pass
  (named here as the known simplification).
- **The metadata pass runs in the command body (async worker), the
  engine in its own thread** — the command can return the typed
  space/folder outcomes, while the long engine run keeps the old
  dedicated-thread + kill-on-exit shape.
- **Additive-only wire changes:** `phase` on Progress/Log and `note` on
  Finished, `preset`/`selector` on history — every existing frontend
  test call (`invoke("start_download", {url, mode})`) keeps working.

## What went wrong

- The "Best available" video selector concatenated empty height filters
  into `bv*+ba/b/bv*+ba/b` — the exact-argv test caught it; the
  selector now branches on whether a cap exists at all.
- `resolution: 0` fell through `.or_else` into the remembered 1080 cap;
  an explicit 0 is "Best available" and now short-circuits to `None`.
- The first argv tests built `FormatOptions` from the defaults table
  (`embedMetadata: true`), so `--embed-metadata` appeared in every
  expected argv; the examples now set toggles explicitly and the MP4
  example asserts the metadata+chapters block.
- Two clippy `-D warnings` rounds: div_ceil, collapsible ifs, a doc-list
  indentation nit, `Toggle::as_str` dead in the lib target (fixed by
  exposing the `toggle_support` command the UI half needs anyway), and
  `&ext` (a `&&str`) at the `free_target` call.

## Evidence

- No CI run exists for this head: the assignment forbids pushes and
  `gh` writes from this iteration. Gates run locally on the commit:
  cargo test 203/203 (153 → 203: presets 12, filenames 15, metadata 13,
  start helpers 7, downloader +3, lib event/env tests unchanged),
  clippy `--all-targets -- -D warnings` clean, `npx vitest run` and
  `npm run build` green (frontend untouched this half), check-brand OK.
- Commit: `feat(formats): metadata command, six output presets, safe
  file names, folder and space checks` on `feat/formats` (this tree).
- PR 4's run: [48932729111](https://github.com/auxfix/winch/actions/runs/48932729111)
  (read-only `gh run list`), recorded in `CONTEXT.md`'s PR 4 entry.

## How to work with the result

- The UI half calls `fetch_metadata(url, requestId)` (payload above),
  `cancel_metadata(requestId)`, `toggle_support(mode, options?)`, and
  `start_download(url, mode, options?, force?)`; `options` is
  camelCase with `preset`, `resolution` (0 = best), `audioBitrate`,
  `embedMetadata/chapters/cover`, `template`, `subfolders`,
  `customContainer/customVideoCodec/customAudioCodec/customFpsCap/
  customSdrOnly`. Typed outcomes come back on the Ok side; plain
  `Err(String)` remains for invalid input/live refusal/already-running.
- `Finished` events carry `note` for the MKV rescue; Progress/Log carry
  `phase` (`download|merge|convert`) — render "Converting" from it.
- A new preset is one row in `presets.rs` (`PRESET_IDS` + `parse_preset`
  + the builders' match arms) plus argv tests — nothing else.

## Open

- Windows-side `free_bytes` compiles against `windows-sys` and can only
  be verified by the Windows pipeline on push (this iteration cannot).
- The F-6 cover/chapter capability table is container-based, not
  codec-based (an mkv-merged Best-quality file takes covers; an mp3
  cannot hold chapters).
