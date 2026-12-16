# 27 — compact 960×700 screenshots for README and landing (#58)

| | |
| --- | --- |
| Iteration | 27 |
| Branch | `fix/v0.1.1-followups` (app PNGs); `winch-site` PR #9 |
| Pull request | [#62](https://github.com/auxfix/winch/pull/62) on `auxfix/winch` — the owner merges; site PR [#9](https://github.com/auxfix/winch-site/pull/9) on `winch-site` |
| Request | issue #58: retake README and landing screenshots at the default compact 960×700 window instead of widened 1600×1200 |
| Tests | site vitest 40 passed, typecheck 0 errors, format check clean, build 6 pages; app images only |

## Request and goal

The v0.1.1 screenshots were captured at 1600×1200, where the responsive
shell centres with large empty side padding. The owner asked for authentic
dark and light Download, History and Settings screenshots at the app's
default initial window size 960×700, replacing the README PNGs and the 12
landing-page webp variants.

## What was built

- Captured all six 960×700 PNGs from the built Linux AppImage
  (`Winch_0.1.1_amd64.AppImage`) on Xvfb `:97` with no resize, using a copy
  of the real profile with the Rutube history and cached thumbnails. XTEST
  typed the Rutube trailer URL, waited for the preview, selected Video,
  clicked History and Settings, then toggled to dark and captured Settings,
  History and Download.
- Replaced `.github/release-notes/v0.1.1/download.png`, `history.png` and
  `settings.png` with the dark 960×700 captures (README links unchanged).
- Regenerated `winch-site/public/screenshots/{download,history,settings}-
  {dark,light}-{1600,800}.webp` from the compact captures: 1600×1167 and
  800×583 webp quality 82.
- Updated `winch-site/src/components/Screenshot.astro` intrinsic
  width/height to 960×700 and `src/styles/global.css` `.shot img`
  `aspect-ratio: 960 / 700` so the new ratio is not cropped.
- Site PR #9 also carries the native Russian v0.1.2 changelog entry
  (`RELEASES_RU`).

## Why it is built this way

The default compact window has no outer side padding and fills naturally;
keeping the existing webp filenames avoids touching every reference while
the explicit aspect-ratio update keeps the layout honest. Captures come
from the real AppImage with a real profile (not mock-ups), so thumbnails and
history entries are real.

## What went wrong

- The first short trial waited only 8 s for Rutube metadata and captured a
  loading state; Rutube metadata takes ~11 s, so the final script waits ~22 s
  for the preview.
- A trial job after pressing Enter still showed "Starting" after 24 s, so
  the Download screenshot shows the loaded preview card with Video and
  resolution controls; at 700 px height the Add button sits just below the
  fold for that state, which is the authentic compact layout.
- The local site branch `docs/ui-screenshots-v0.1.1` pointed at an old
  local commit; the work was moved onto a fresh
  `docs/compact-screenshots-v0.1.2` branched from `origin/main`.

## Evidence

- Image checks: README PNGs are 960×700; site 1600 variants are 1600×1167
  and 800 variants 800×583.
- Site: `npm test` 40 passed, `npm run typecheck` 0 errors,
  `npm run format:check` clean, `npm run build` built 6 pages (manifest
  latest v0.1.1 until v0.1.2 publishes).
- Site PR [#9](https://github.com/auxfix/winch-site/pull/9) opened; live
  deploy verification requires merge to `main`.

## How to work with it

Capture with Xvfb at 960×700 and never call `XResizeWindow`; launch the
AppImage with `GDK_BACKEND=x11`, `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1`
and isolated `HOME`/`XDG_CONFIG_HOME`/`XDG_DATA_HOME`. Regenerate webp with
`magick <png> -resize 1600x -quality 82` and `-resize 800x`; keep
`Screenshot.astro` dimensions and the CSS aspect ratio in sync.

## Left open

Live deploy and live screenshot hash verification are pending the owner's
merge of site PR #9 (main is protected). Screenshots were captured from the
v0.1.1 Linux AppImage, not a fresh branch build; Windows/macOS chrome is not
separately shown.
