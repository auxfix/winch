# 38 — Optional clipboard watcher: copy a link, get a Preview prompt

| | |
| --- | --- |
| Iteration | 38 |
| Branch | `feat/v0.1.4-ui-i18n-updates` |
| Issue | [#10](https://github.com/auxfix/winch/issues/10) — out of scope: clipboard watcher (auto-popup on copy) |
| Pull request | [#69](https://github.com/auxfix/winch/pull/69) on `auxfix/winch` — merged as `ef1193e` |
| Request | the owner, 2026-12-17: implement the In Progress issues (including the fourth task, clipboard watcher) and release v0.1.4 |
| Tests | vitest **+3 clipboard watcher/link-detection cases**; cargo settings defaults |

## Request and goal

Issue #10 was deliberately not built in v0.1.0. The owner added it to the
v0.1.4 batch: an optional clipboard watcher that offers a preview when a
link is copied, without ever starting a download by itself.

## What was built

- **Settings (`src-tauri/src/settings.rs`)**: `clipboard_watcher: bool`
  (default `false`, validated in `sanitize_and_parse`, asserted in
  `s3_defaults_table`). Frontend Settings → Interface checkbox persists it
  immediately.
- **Rust command (`read_clipboard_text`, async)**: reads text through the
  clipboard-manager plugin; Rust-side plugin access needs no extra JS
  capability, and the command is only invoked by the watcher.
- **Pure link detection (`src/clipboard.ts`)**: accepts a single
  `http(s)://…` link or `www.…` (prefixes `https://`); rejects text with
  spaces or non-link content.
- **App watcher (`src/App.tsx`)**: when enabled, polls every 1200 ms only
  while the window is focused (`focus`/`blur` listeners), remembers the last
  clipboard value so one copy prompts once, and shows a localized banner
  with **Preview** and **Dismiss**. Preview switches to the Download tab and
  passes an `incomingLink` to DownloadTab, which fills the URL field and
  calls `fetchNow` (user-initiated preview). Dismiss only closes the prompt.
- **Tests (`tests/v014.test.tsx`)**: link detection cases, off-by-default
  assertion (no clipboard read), enable → banner → Preview fills URL and
  calls `fetch_metadata`, and Dismiss does not preview.

## Why it is built this way

Off by default respects privacy and avoids reading the clipboard for users
who do not want it; polling only while focused avoids background clipboard
access. A banner with explicit Preview/Dismiss means the watcher never
starts metadata fetches or downloads on its own. Reusing the existing
`incomingLink` path keeps the Download tab's preview/cancel machinery
unchanged.

## What went wrong

No product failure occurred; the component test needed the stateful
`read_clipboard_text` double to resolve synchronously after toggling the
setting, which the immediate `check()` in the effect provides.

## Evidence

- `npx vitest run` — **175 passed** including the clipboard cases.
- `cargo test` — **289 passed**; `cargo clippy --all-targets` clean.
- `npm run build` clean.

## How to work with it

The toggle lives in Settings → Interface (“Watch clipboard for links”). The
watcher reads the clipboard only through `read_clipboard_text`; keep it
user-triggered (Preview) and focused-only. `linkFromClipboard` is the pure
detection seam to extend if more link shapes are supported.

## Left open

- Live clipboard read on Linux/Windows/macOS windowed builds (WebKitGTK
  clipboard formats can be quirky; the previous live run found paste via
  X11 helper inconclusive — the component tests use a backend double).
- Only single-link clipboard text is detected; multi-line or text with
  surrounding prose is intentionally ignored.
