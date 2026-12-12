# 10 — PR 5 (core half): metadata command, six output presets, safe file names, folder and space checks

| | |
| --- | --- |
| Iteration | 10 — pull request 5 of the v0.1.0 assignment ([`ASSIGNMENT-v0.1.0.md`](../../ASSIGNMENT-v0.1.0.md), §9 row 5), delivered in two commits on one branch: the **Rust/core half** (`da52d66`) and the **UI half** (format controls, outcome prompts, the U-7 gate, the V-2 CSP, screenshots) |
| Branch | `feat/formats`, stacked on `feat/auth-network` (`9d9b0ca`) |
| Rules | M-2 (metadata-only preview), M-6 (live refusal), F-1…F-9 (output formats), N-1…N-7 (file names, folders, space), §6.1 P-7 (per-platform impersonate), §6.10 S-2/S-3/S-5, §6.13 V-2, §6.14 U-7/U-9, §8.2 C-4 |
| Files | `src-tauri/src/{presets,filenames,metadata,thumbnail,async_gate}.rs` (new where marked), `src-tauri/src/{lib,downloader,settings,history,auth}.rs`, `src/components/{SettingsTab,DownloadTab}.tsx`, `src/strings.ts`, `src/App.css`, `tests/*`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` (+ lockfile), `CONTEXT.md`, `AGENTS.md`, `THIRD-PARTY-LICENSES.md`, `docs/context/shots/` |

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

## What was built — the UI half (second commit)

- **Settings → Downloads (S-2/S-3, N-1/N-2).** The download folder row,
  the filename template field with the three one-click choices
  (`{title}` default, `{title} [{quality}]`, `{channel} - {title}`) and
  a live example rendered in TS token-for-token like
  `filenames::render` (`renderTemplateExample` in `src/strings.ts`,
  with sample values); unknown tokens show the refusal with the valid
  list inline (N-1) and hide the example. "Sort into platform
  subfolders" (default on, N-2). Every change persists immediately
  (S-2, unchanged `apply` path).
- **Settings → Output (F-1…F-6).** The six presets (labels mirror
  `Preset::label`, F-8), the resolution list 360p…4320p + "Best
  available"; selecting a preset applies its default resolution
  (Universal MP4 → 1080p, Best quality → 2160p, F-1). The
  audio-quality selector (Auto/128/192/320) renders only for
  `audio-mp3`/`audio-m4a` — the presets that actually convert and take
  `--audio-quality` (F-5; `preset_converts` also counts VideoMp4, but
  its bitrate flag never applies). The three post-processing toggles
  ask `toggle_support` on load and on preset/resolution changes and
  render disabled with the backend's one-line reason (F-6). The
  Custom controls (container mp4/webm/mkv, video codec best/h264/vp9/
  av1, audio codec best/aac/mp3/opus, fps cap none/24/30/60, SDR
  only) edit the remembered values `start_download` falls back to.
  "Reset to defaults" per section covers every new key (S-2).
- **Settings schema.** Six serde-defaulted keys joined schema v2 —
  `audio_bitrate` ("auto"), `custom_container` ("mkv"),
  `custom_video_codec`/`custom_audio_codec` ("" = best),
  `custom_fps_cap` (0 = none), `custom_sdr_only` (true). Old files
  load unchanged (`#[serde(default)]`), no migration needed; unknown
  values degrade safely in the argv builder.
- **Download tab (N-6/N-7/F-9/F-3/M-6).** The start call shape is
  unchanged (`{url, mode}`) — the backend resolves the remembered
  output options, so the download uses the settings' preset,
  resolution, toggles, template and subfolders. The typed outcomes
  render: `folderNotWritable` → message + one action "Choose a
  download folder" (a folder picker that saves and retries the job);
  `needSpace` → the backend's "Needs about 2.1 GB, 1.4 GB free" with
  Continue anyway (re-invokes with `force: true`) and Cancel (E-1: one
  primary action per message). `phase` on progress/log lines drives a
  chip — "Merging"/"Converting" — so conversion is progress, never a
  stall (F-9). `Finished.note` shows once on the done card (F-3), and
  the live refusal surfaces the backend sentence "Live streams aren't
  supported yet" with no action (M-6).
- **F-3 consistency (small core change on the UI commit).** "Video ·
  Best quality" used to force `--merge-output-format mkv`. Per F-3 the
  video presets' *default merge target is MP4*: `merge_format` and
  `nominal_ext` now say `mp4` (the latter so the N-4 collision probe
  checks the container the preset actually aims at), and the
  already-implemented one-time MKV rescue (`should_retry_mkv` +
  `swap_merge_to_mkv` in `downloader`/`lib.rs`) saves the download
  when the streams do not fit. Reason recorded here because the change
  spans both halves: Best quality "never re-encodes" (F-2) is about
  codecs, not the container — an MP4 stream-copy merge either works or
  is rescued, and the default container of the app should not be MKV.
- **The async-command gate (U-7, `src-tauri/src/async_gate.rs` new).**
  A test that reads the compiled `lib.rs` source (`include_str!`), 
  extracts the identifiers inside `generate_handler!` (registration is
  the source of truth — a defined-but-unregistered command never
  runs), finds each command's `#[tauri::command]`/
  `#[tauri::command(async)]` attribute (an `async fn` counts too), and
  fails for any sync command outside `PURE_ALLOWLIST`. The allowlist
  holds exactly two provably pure commands: `migration_status` (returns
  a stored Clone) and `cancel_metadata` (sets an in-memory flag). To
  satisfy it honestly, `get_settings`, `set_settings`,
  `set_cookie_file` and `get_history` — all file I/O — became
  `#[tauri::command(async)]`. Stale allowlist entries fail too (command
  gone, or quietly made async).
- **The real CSP (V-2) + the thumbnail door.** `csp: null` replaced
  with `default-src 'self'; script-src 'self' '<sha256>'; style-src
  'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'
  ipc: http://ipc.localhost`. No remote hosts anywhere; `ipc:`/`http://
  ipc.localhost` is Tauri's own IPC (Linux/Windows); `'unsafe-inline'`
  stays in style-src for React's inline style attributes (the progress
  bar width); the single `script-src` hash covers the pre-paint theme
  script in `index.html` (computed with `openssl dgst -sha256 -binary |
  openssl base64` over the script body — change index.html and the CSP
  together). Remote thumbnails load through ONE mechanism:
  `fetch_thumbnail` (`src-tauri/src/thumbnail.rs` new) — https-only
  URL parse (no userinfo, no port tricks), host allowlist (ytimg.com,
  yt3.ggpht.com, yt3.googleusercontent.com, cdninstagram.com,
  fbcdn.net, userapi.com, rutubelist.ru), 10 s timeout, 3 MB cap,
  image/* content-type, answered as a `data:` URL the CSP's img-src
  accepts. PR 6 (preview) and PR 9 (history) must use it for every
  remote image.
- **Screenshots (U-9).** Built with `npm run tauri build --
  --bundles appimage` (CARGO_TARGET_DIR shared), drove the real
  AppImage on Xvfb via `/tmp/ytui-scratch/shot.sh`, downscaled to
  800×600 with ImageMagick and stored in-repo under
  `docs/context/shots/` — the CSP-verified proof that the page renders
  (a wrong CSP would blank these). See below.

## Screenshots

Dark and light, from the built AppImage on a virtual display (1600×1200,
downscaled to 800×600). `settings-2` is the scrolled settings page.

![Download tab, dark](shots/10-download-dark.png)
![Download tab, light](shots/10-download-light.png)
![Settings page 1 — Downloads and Output sections, dark](shots/10-settings-dark.png)
![Settings page 1 — Downloads and Output sections, light](shots/10-settings-light.png)
![Settings page 2 — remaining sections, dark](shots/10-settings-2-dark.png)
![Settings page 2 — remaining sections, light](shots/10-settings-2-light.png)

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
- UI half: the async gate's `str == &str` on the sliced `async fn`
  window (fixed with `ends_with`); the thumbnail allowlist test caught
  that `i9.ytimg.com` is NOT a subdomain of `i.ytimg.com` — the entry
  became `ytimg.com`; `swap_merge_to_mkv`'s negative test assumed Best
  quality had no mp4 pair (true before F-3) — it now uses the MP3
  argv; `nominal_ext` for Best quality silently stayed `mkv` after the
  F-3 flip and was moved to `mp4` so the N-4 collision probe checks
  the right container; in the Download tab, `onClick={start}` passed
  the click event as the `force` argument (every start was "forced") —
  caught by the exact-args tests; the two space-prompt tests first
  stubbed `mockResolvedValueOnce`, which the keystroke's
  `classify_link` call consumed — they stub by command name now.

## Evidence (both halves)

- No CI run exists for this head: the assignment forbids pushes and
  `gh` writes from this iteration. Gates run locally on the final
  commit: cargo test **208/208** (153 → 203 on the core half; +4
  thumbnail host/URL/base64 tests and +1 async-gate test on the UI
  half), clippy `--all-targets -- -D warnings` clean, vitest
  **70/70** (54 → 70: seven Downloads/Output section tests, six
  download-outcome tests), `npm run build` green, `check-brand.sh`
  OK.
- Commits on `feat/formats`: `feat(formats): metadata command, six
  output presets, safe file names, folder and space checks` (`da52d66`)
  and `feat(ui): format controls, space prompt, converting phase, real
  CSP, async-command gate` (this tree).
- PR 4's run: [48932729111](https://github.com/auxfix/winch/actions/runs/48932729111)
  (read-only `gh run list`), recorded in `CONTEXT.md`'s PR 4 entry.
- Screenshots: the six `10-*.png` files above (verified non-blank —
  this is the CSP check), plus `docs/context/shots/09-*.png` for PR 4.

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
