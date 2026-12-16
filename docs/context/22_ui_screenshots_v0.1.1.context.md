# 22 — new-UI screenshots for the README and landing page

| | |
| --- | --- |
| Iteration | 22 |
| Branch | `docs/ui-screenshots-v0.1.1` (branched from `main` / `dbb4a20`) |
| Pull request | [#54](https://github.com/auxfix/winch/pull/54) on `auxfix/winch`; site PR [#8](https://github.com/auxfix/winch-site/pull/8) on `auxfix/winch-site` |
| Request | the owner, 2026-12-16 (after merging PR #53): "when done pls update screnshots on landing, read.me with new UI" |
| Test counts | unchanged: vitest 157, cargo 275 (only images + docs changed) |

## Request and goal

The owner, after merging PR #53: "when done pls update screnshots on landing,
read.me with new UI". The goal was fresh dark and light screenshots of the new
responsive UI for the README and landing page, captured from the real built
app with a real profile rather than mock-ups.

## What was built


Fresh screenshots of the **v0.1.1** UI at **1600×1200**, captured from the
built Linux AppImage (`11d5de2` UI; run on Xvfb `:99` at 1600×1200, window
resized to 1600×1200). The profile was a real one: the 720p Rutube video
downloaded during the live run plus a 64 s Rutube trailer (Умка) downloaded
through the UI, so History and the queue row show real completed entries with
real thumbnails.

- **App README:** `.github/release-notes/v0.1.1/{download,history,settings}.png`
  (dark theme, 1600×1200); `README.md`'s three screenshot links point at them.
- **Landing:** `public/screenshots/{download,history,settings}-{dark,light}-{1600,800}.webp`
  regenerated from the dark and light 1600×1200 PNGs (`magick`, 800×600 at
  50 %, quality 82) — the same 12 filenames the site already references.
- What the screenshots show: the larger 17 px type, the centred responsive
  shell (max 1180 px at a 1600 px window), queue-row thumbnails (#46), the
  centred vector theme icons (#50), and the link preview with the format /
  resolution panel (#43, #49).

## Why it is built this way

The screenshots came from the built Linux AppImage on Xvfb with an isolated
profile that already held real downloads and thumbnails, so History and the
queue row show real content. The same 1600×1200 PNGs were downscaled to the
12 webp filenames the landing site already referenced, avoiding a site layout
change in the same step.

## What went wrong

No capture failed in this iteration, but the 1600×1200 widened window made the
app content sit inside large empty outer padding because the responsive shell
centres itself there. The owner reported this as issue #58; the compact
960×700 retake is a follow-up iteration.

## How it was captured


1. Xvfb `:99 -screen 0 1600x1200x24`, AppImage launched with an isolated
   `HOME`/`XDG_CONFIG_HOME`/`XDG_DATA_HOME`, `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1`.
2. Window resized to 1600×1200 through `XResizeWindow` (no WM on Xvfb).
3. Short trailer downloaded via the UI (mp3); Download tab preview loaded
   with Video selected; History/Settings tabs clicked; theme cycled to light
   and the three tabs captured again.
4. `import -window root` for PNGs; `magick` for the webp variants.

## Evidence

- Local: site `npm test` 40 passed, `npm run typecheck` 0 errors,
  `npm run format:check` clean; app vitest/build/cargo/clippy/check-brand
  re-run green on the PR.
- Site PR #8 gates run and app PR #54 CI run are linked in the PRs.

## Left open

- The screenshots were taken on Linux/Xvfb; the Windows/macOS chrome is not
  separately shown.
- Neither PR changes app code; the README/screenshots PR still goes through
  the full CI gate and the owner's merge click (main is protected).
