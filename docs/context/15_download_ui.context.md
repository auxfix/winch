# 15 — The Download tab: preview, playlist checklist, layout, strings lint (PR 6, `feat/download-ui`)

| | |
| --- | --- |
| Assignment | §6.2 M-1, M-3…M-9, §6.14 U-2/U-6/U-9, §6.10 S-5, §6.6 A-11, §6.8 E-1, §6.1 P-1, §12, §13.1 |
| Branch | `feat/download-ui`, created from `main` @ `9dc323c`, one commit |
| Result | `src/components/preview/{usePreview.ts,PreviewCard.tsx}` new; `DownloadTab` rewritten to the U-2 layout; `useQueue` gained `add(url, mode, extra?)` and `addPlaylist`; the S-5 strings lint (`tests/strings-lint.test.tsx`) is a gate; 16 pieces of existing prose moved into `src/strings.ts`; preview/layout CSS appended to `App.css`; no Rust change |
| Gates | vitest 88 → **107**, `npm run build`, `check-brand.sh` green locally; no `cargo` gates (no Rust touched); screenshots in `docs/context/shots/` |

## Request

PR 6 of the v0.1.0 assignment: the link preview and its card (M-1, M-3…M-9),
the Download tab layout (U-2), the strings module lint as a CI-grade vitest
gate (S-5), plus the A-11 proactive login warning — built *after* the queue
PRs by decision, so the tab's primary action was already "Add to queue" and
the queue-UI PR had left three hooks (`renderThumbnail` in JobRow,
`onLinkPasted` / `onCancelPreview` in DownloadTab) for exactly this
iteration.

## What was built

- **Layout (U-2), top to bottom:** link field + Paste + Fetch in one row
  (`.link-row`); the preview row — card on the left, format controls
  (audio/video pills, resolution picker) in their own card on the right;
  the primary "Add to queue" button; the queue list (the live engine log
  stays the collapsible `row-log` details inside the active job row,
  PR 8's piece); an empty state with the three steps (paste a link,
  choose a format, add it to the queue).
- **Preview (M-1, M-7):** `usePreview` debounces typed links by exactly
  500 ms; paste (button or Ctrl/Cmd+V anywhere in the tab) and the Fetch
  button fetch immediately; one request in flight — a newer link calls
  `cancel_metadata` on the older requestId and the late result of the old
  request is dropped by comparing the requestId, so a stale card can never
  win; Enter in the field adds immediately without waiting for the
  preview; Esc cancels the timer and the in-flight request and drops back
  to idle. The dev/no-backend double resolves commands to `undefined` —
  every handler guards on a falsy payload.
- **Card (M-3, M-8):** thumbnail through `fetch_thumbnail` only (rule 17;
  the data: URLs are cached per session next to the preview), title,
  channel, duration, platform badge, kind chip (video / audio only /
  playlist / live) and the heights the video actually offers. The picker
  (video mode, when heights exist) starts from the remembered cap
  (`settings.resolution`, fetched once on mount); when the cap asks for
  more than the video has, the picker selects the real maximum labelled
  `720p — best available` (M-8). The chosen height rides to
  `add_to_queue` as `options.resolution`; without a preview the behaviour
  is unchanged (`{}` options keeps the backend's remembered preset — the
  old tests still pass byte-for-byte).
- **States (M-4/E-1):** idle (nothing rendered), loading (static skeleton
  blocks — no animation, per rule 5), ready (the card), error (the
  classifier's `sentence`, exactly one primary action "Try again", the
  raw engine line collapsed under Technical details).
- **Playlists (M-5/M-6):** the checklist shows the first 100 loaded
  entries with per-entry durations, Select all / Select none, and
  "N of M selected" (M = the playlist's `total`, loaded entries start
  selected); more than 200 entries show a warning next to the buttons;
  the primary button becomes "Add N to queue" and goes through
  `add_playlist` with exactly the selected entry ids (empty selection
  disables it). Live streams (`isLive` or `kind === "live"`) show
  "Live streams aren't supported yet" and the add button is disabled;
  a finished recording (`isLive: false`) adds normally.
- **A-11:** when the preview's platform has `loginExpected` and
  `auth_status` answers the `login_expected` chip, the card warns above
  the checklist before the user adds.
- **M-9 cache:** a module-level `Map<string, PreviewInfo>`, insertion-
  ordered, refreshed on hit, capped at 50 by evicting the oldest key —
  memory for the session only, never disk. `clearPreviewCache()` exists
  for tests.
- **S-5 lint (a gate):** `tests/strings-lint.test.tsx` parses
  `src/App.tsx` + every `src/components/**.tsx` with the TypeScript
  compiler API and fails when a JSX text node or a visible string
  attribute (`aria-label`, `title`, `placeholder`, `alt`) contains a word
  (`[A-Za-z]{2,}`). The explicit allowlist holds the non-prose: the file
  name `scripts/fetch-engine.sh` and the technical token `ETA` (dynamic
  values from `src/strings.ts` are expressions, so they never trip it).

## Why it is built this way

- The preview hook owns cancellation and staleness because M-1 says "a
  newer link makes an older result irrelevant" — cancelling server-side
  (the 25 s metadata run can be heavy) *and* ignoring the late answer by
  requestId covers both halves: a cancelled run stops paying engine time,
  a race that slips past the cancel still cannot paint.
- The cache is module state, not React state: it must survive re-mounts
  of the tab (rule 3 keeps tabs mounted, but tests remount constantly)
  and it must never serialize (M-9 says "never on disk").
- The lint uses `tsc`'s parser rather than a regex over the file text so
  that strings inside expressions (`{DOWNLOAD.pasteBtn}`) pass and plain
  JSX text cannot hide; it runs as an ordinary vitest file so the
  existing frontend job gates it with no workflow change.
- Existing prose moved into `src/strings.ts` (the lint found it): the
  preflight banner ("Missing components", the hint sentence split around
  the `scripts/fetch-engine.sh` code element, "Recheck"), both "Dismiss"
  buttons, the nav aria-label "Sections", "Loading…" and "No downloads
  yet" (HistoryTab), "ETA" (JobRow), the engine row prose and three
  aria-labels in SettingsTab ("Browse save path", "Browse engine",
  "Clear engine", "Engine:", "Engine update failed:", "Save failed:"),
  and the Download tab's blocked-preflight sentence.

## What went wrong (and how it was found)

- `import.meta.dirname` is undefined under vitest's transform and
  `fileURLToPath(import.meta.url)` gets a non-`file:` URL in the jsdom
  environment — the lint now resolves `src/` from `process.cwd()`
  (vitest always runs from the repo root).
- The first playlist-count test clicked a *checked* checkbox expecting
  "1 of 4" and got "3 of 4" — clicking a checked box unchecks it; the
  test now selects none first. Found by the suite, fixed in the test,
  not the component.
- The strings lint initially listed five untracked "720p"-style labels as
  candidates; the picker builds option labels as expressions, so the real
  violations were exactly the 16 listed above and the allowlist only
  needed the file name and `ETA`.

## Evidence

- vitest 88 → **107** (19 new: debounce, immediate paste, Enter-without-
  waiting, single-flight cancel + stale drop, Esc cancel, idle/skeleton/
  ready, error card with one primary action, checklist count + select
  all/none, add_playlist with the selection, the >200 warning, live
  refusal, finished recording, real-maximum picker + manual pick, the
  50-link cache eviction, login warning present/absent, empty state;
  plus the lint suite itself).
- Strings lint RED (sentinel `src/components/LintSentinel.tsx` with a
  hard-coded sentence, since deleted):
  `src/components/LintSentinel.tsx: <aria-label> "deliberate sentinel"`,
  `src/components/LintSentinel.tsx: JSX text "This sentence is
  deliberately hard-coded prose."` — 1 failed. GREEN on the real tree
  after the 16 moves — 1 passed.
- `npm run build` (tsc + vite) green; `check-brand.sh` OK. No Rust file
  touched, so `cargo test`/`clippy` were not re-run.
- Screenshots (real AppImage on a virtual X display, downscaled to
  800×600): `docs/context/shots/15-download-dark.png`,
  `15-download-light.png`.

## How to work with it

- `npx vitest run tests/download-ui.test.tsx tests/strings-lint.test.tsx`
  for the new surface; the lint fails the whole frontend job, so any new
  visible word goes into `src/strings.ts` first.
- The preview contract lives in `src/components/preview/usePreview.ts`
  and mirrors `MetadataInfo` (camelCase) from
  `src-tauri/src/metadata.rs`; if the Rust struct grows a field, the TS
  interface is the one place to update.
- `useQueue.add(url, mode, extra?)` merges `extra` over the legacy
  `{preset: "audio-mp3"} / {}` options — the queue-UI tests that assert
  those exact objects stay untouched because the spread of no `extra` is
  a no-op.

## Left open

- A real preview screenshot (U-9): the bundled engine answers Rutube
  directly from this machine (verified: `yt-dlp --dump-single-json` on
  the full https URL returns metadata), but driving the running app
  under Xvfb proved the blocker — the XTEST keyboard driver loses the
  first keystrokes after the window gains focus, so the typed link
  reached the field corrupted ("tps://…"), the classifier still badged
  Rutube and the card showed the M-4 error state ("Something went
  wrong.", one primary action, Technical details) instead of a ready
  card. Five capture attempts failed the same way; the shot script and
  its findings live in `/tmp/ytui-scratch/shot-preview-pr6.sh` (not
  part of the repo). The preview states are covered by tests, and the
  error card was seen live — only the ready-card screenshot is missing.
- The playlist checklist renders at most the 100 entries the backend
  loads; choosing "all" beyond the first 100 entries of a >200-entry
  playlist is intentionally impossible until M-2 grows pagination.
- The `renderThumbnail` hook in JobRow is untouched — queue rows still
  show the placeholder; wiring them to real thumbnails is a follow-up.
