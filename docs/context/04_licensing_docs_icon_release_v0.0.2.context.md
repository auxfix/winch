# 04 — Licensing correction, documentation, icon, release job, version 0.0.2

| | |
| --- | --- |
| Iteration | 04 |
| Branch | `pr/4-licensing-docs-release` |
| Pull request | [#7](https://github.com/auxfix/yt-dlp-ui/pull/7) — opened by hand by the repository owner; title and description written by the agent |
| Commit | `b8aa5f8` — `feat(release): v0.0.2 — GPL-3.0 licensing correction, docs, icon, release job` |
| Merged | fast-forward to `main`, 18:22:37 UTC (GitHub shows #3, #4 and #7 as merged) |
| CI | green on the head: [run 48842775341](https://github.com/auxfix/yt-dlp-ui/actions/runs/48842775341) (push) and [run 48842786536](https://github.com/auxfix/yt-dlp-ui/actions/runs/48842786536) (pull request); `main`: [run 48846587387](https://github.com/auxfix/yt-dlp-ui/actions/runs/48846587387) |
| Gates | cargo 77/77 · clippy `--all-targets -D warnings` clean · vitest 34/34 · `npm run build` ok |
| Requirements | US-6.1 (licensing), US-5.4 (release), US-7 (docs) |

## Goal

Close out the cycle: put the licensing right, document the three platforms,
give the app an identity (icon, installer pages, screenshots) and make the
release a single `git push` of a tag — then ship **v0.0.2**.

## 1. Licensing correction

### What was wrong

Every document — `THIRD-PARTY-LICENSES.md`, `README.md`, `PLAN.md`,
`CONTEXT.md`, the published v0.0.1 release notes — called the bundled
ffmpeg/ffprobe "GPL-2.0-or-later", and `licenses/gpl-2.0.txt` was shipped.

The binaries are configured `--enable-gpl --enable-version3`. FFmpeg is
LGPL-2.1-or-later by default, GPL-2.0-or-later with `--enable-gpl`, and
**GPL-3.0-or-later** once `--enable-version3` is added. The binary says so:

```
$ ffmpeg -L
ffmpeg is free software; you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation; either version 3 of the License, or
(at your option) any later version.
```

Configuration of the Linux/Windows build (yt-dlp/FFmpeg-Builds, `N-129784`):
`--enable-gpl --enable-version3 … --disable-libfdk-aac …` and no
`--enable-nonfree`. The macOS build: `--enable-gpl --enable-version3`, no
nonfree, no `libfdk-aac` (read from the embedded configuration string).

### What changed

| File | Change |
| --- | --- |
| `licenses/gpl-2.0.txt` | deleted |
| `licenses/gpl-3.0.txt` | added (35 149 bytes, from gnu.org) |
| `THIRD-PARTY-LICENSES.md` | rewritten: table of bundled binaries per OS and source, "Why GPL version 3" with the `ffmpeg -L` quote, a correction callout, the full component inventory, "Verifiable binaries", FFmpeg source availability + written offer, installer scaffolding, the WebView2 bootstrapper, Rust dependency summary, MIT notice |
| `README.md`, `PLAN.md`, `CONTEXT.md` | corrected to GPL-3.0-or-later |
| v0.0.1 release notes on GitHub | corrected once by the release job (step 5 of `scripts/ci-release.sh`): `GPL-2.0-or-later` → `GPL-3.0-or-later` plus a dated correction note; idempotent |
| `scripts/ci-smoke.sh` | `check_ffmpeg_license` — the **pipelines enforce it**: GPLv2 text, nonfree parts or a missing `--enable-gpl`/`--enable-version3` fail the build |

Also added to the inventory: the **Microsoft Edge WebView2 bootstrapper**,
which Tauri's NSIS bundler embeds in the Windows installer
(`webviewInstallMode: downloadBootstrapper`, the default). It is Microsoft
proprietary, redistributable software; it downloads the runtime at install
time, so yt-ui ships the bootstrapper, not the runtime.

Licensing position that did not change: yt-ui's own code is MIT; ffmpeg,
ffprobe, yt-dlp and deno run as separate processes; ffplay is never bundled.

## 2. Release pipeline

`.github/workflows/release.yml` was deleted. `ci.yml` now has:

- `on.push.tags: ["v*"]`;
- a `Release` job: `if: startsWith(github.ref, 'refs/tags/v')`,
  `needs: [frontend, rust, linux, windows, macos]`, `permissions: contents:
  write, actions: read`, `GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}`,
  `actions/checkout` with `fetch-depth: 0` (tags and history for the notes),
  `actions/download-artifact` with `pattern: dist-*`, `merge-multiple: true`
  into `dist/`, then `bash scripts/ci-step.sh release bash scripts/ci-release.sh`.

`scripts/ci-release.sh` (needs `GH_TOKEN`, `GITHUB_REF_NAME`, `GITHUB_SHA`,
`GITHUB_REPOSITORY`, `GITHUB_RUN_ID`, `GITHUB_SERVER_URL`):

1. **Verify the artifacts**: exactly one `*.AppImage`, one `*.deb`, one
   `*-setup.exe`, one `*.dmg` in `dist/`, each ≥ 50 000 000 bytes.
2. **`SHA256SUMS`** for the four artifacts.
3. **Notes**: `.github/release-notes/<tag>.md` is required and must contain
   the line `<!-- pipelines -->`. The script inserts at that line a block
   "Pipelines" listing every successful run of the tagged commit
   (`gh run list --commit <sha>`) plus the release run; then appends
   "📜 What's changed" from `gh api …/releases/generate-notes`.
4. **Publish** idempotently: `gh release create` with the four artifacts,
   `SHA256SUMS` and every `*.png` from `.github/release-notes/<tag>/`;
   if the release exists: `gh release edit --notes-file` and
   `gh release upload --clobber`. Re-pushing a tag is safe.
5. **Verify what is published**: the asset list must contain all five names
   and no empty asset; names are matched as suffixes with `awk` because
   `grep -q "-setup.exe"` parses the pattern as options.
6. **Correct v0.0.1** once (see licensing).

It never publishes an unverified bundle: steps 1–3 fail before `gh release`.

### Dry run (local, before the tag)

`scripts/ci-release.sh` was run against a scratch clone with four dummy
51 MB artifacts and a stub `gh` that records every call and answers
`generate-notes`, `run list`, `release view`, `create`, `edit`, `upload`:

| Scenario | Result |
| --- | --- |
| first publish | create with 9 assets (4 artifacts + `SHA256SUMS` + 4 PNGs), "verify published: OK", v0.0.1 notes corrected |
| second publish of the same tag | `release edit` + `upload --clobber`, "v0.0.1 notes: already correct" |
| DMG missing | `RELEASE FAIL — expected exactly one *.dmg in dist/`, nothing published |
| `.deb` of 1 200 bytes | `RELEASE FAIL — … is only 1200 bytes`, nothing published |
| notes template missing | `RELEASE FAIL — missing hand-written release notes`, nothing published |

The dry run found one real bug: the published-asset check used
`grep -q "$suffix"`; for `-setup.exe` grep read the pattern as options
(`-s -e tup.exe`) and passed by accident. Replaced by an exact suffix match.

## 3. Release notes and screenshots

`.github/release-notes/v0.0.2.md`: header with the icon, one-paragraph pitch,
download table per OS, three screenshots with captions, Fixed / New /
Licensing correction / First launch (SmartScreen, Gatekeeper, `xattr -cr`) /
Known limitations / the `<!-- pipelines -->` marker / What's inside.

`.github/release-notes/v0.0.2/`: `download.png` (181 677 bytes),
`history.png` (225 267), `settings.png` (188 065) — 1600 × 1200 captures of
the **real app**, not mock-ups — and `icon.png` (256 × 256). They are uploaded
as release assets and referenced by their public download URLs.

How the screenshots were made (no manual clicking, no mock data in the repo):

1. `Xvfb :99` with `GDK_SCALE=2`; isolated `XDG_CONFIG_HOME` /
   `XDG_DATA_HOME` so the real settings and history are never touched.
2. A settings file and a history file with sample entries (dates in 2026-12).
3. The real application binary was started on `:99`; a small Python XTEST
   script (`ctypes`, `libXtst`) typed the URL, clicked the pills and
   switched tabs.
4. `DISPLAY=:99 magick import -window root out.png`.

## 4. Branding

- `src-tauri/app-icon.svg` is the single source: a rounded tile in the brand
  gradient (`#ff3d6e → #ff7a45 → #a855f7`) with the **play triangle** — the
  same mark the app's top bar uses (`.brand-mark` in `src/App.css`).
  Regenerate every platform icon with
  `npx tauri icon src-tauri/app-icon.svg` and delete the generated
  `icons/android/`, `icons/ios/`, `icons/64x64.png`.
- `public/favicon.svg` is the same tile without the desktop icon-grid inset.
- `src-tauri/installer/header.svg` (150 × 57) and `sidebar.svg` (164 × 314)
  are the NSIS page images; render with
  `rsvg-convert -o x.png x.svg && magick x.png -type TrueColor BMP3:x.bmp`.
- The Vite/Tauri placeholders (`public/vite.svg`, `public/tauri.svg`,
  `src/assets/react.svg`) are gone; `index.html` points at `/favicon.svg`.
- The first draft of the icon carried a download-arrow glyph; it was replaced
  by the play triangle so that window icon, favicon, installer and top bar
  show one mark.

## 5. Documentation

| Document | Content after this iteration |
| --- | --- |
| `README.md` | install table for three OSes, unsigned warnings, setup and engine fetch per OS, build commands per OS, Wayland note, architecture diagram, engine resolution rule, bundle layout table, testing, how releases work, signing secrets, licensing, contributing rules, how to file an issue, project layout |
| `AGENTS.md` | commands (gates, fetch per OS, CI helpers, `unset ARGV0`), 13 hard rules, commit style, architecture map, bundle layout table, CI/observability/release, gotchas that already bit the repo |
| `PLAN.md` | status, three platforms, licensing row, bundling sources + checksums, pipeline verification checklist, definition of done, accepted trade-offs, decision log (2026-12-11 entries) |
| `CONTEXT.md` | snapshot, repo map, commands, locked decisions, chronicle §7.8, quirks §11.9–16, known issues, backlog, license facts, pre-flight log, work log per PR, deviations |
| `docs/context/` | one long-form file per iteration (added in iteration 05) |

## 6. Version 0.0.2

`npm version 0.0.2 --no-git-tag-version` (package.json + package-lock.json),
`version` in `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`,
`cargo update -p yt-ui --offline` for `src-tauri/Cargo.lock`. All four must
stay equal (`AGENTS.md`, "Releases").

## Why it is built this way

The bundled engine is what makes a fresh install work without setup, so the
licence of every bundled binary is stated plainly and enforced by the smoke
checks rather than trusted. The release job is a script that verifies real
artifacts and notes so a tag cannot publish an incomplete or mislabelled
release. The brand lives in one JSON file so the name, identifier, icon and
release title cannot drift between manifests.

## Evidence

The header table carries the CI evidence for this iteration: cargo 77/77,
clippy clean, vitest 34/34, `npm run build` green, `check-brand.sh` green,
runs 48842775341, 48842786536 and 48846587387. The license facts were read
from the binaries and upstream licence texts, not assumed.

## What went wrong

| Where | Symptom | Cause | Fix |
| --- | --- | --- | --- |
| release dry run | — | `grep -q "-setup.exe"` read the pattern as options | exact suffix match with `awk` |
| `ci-release.sh` | `bash -n` error | a missing closing quote in the `assets=(…)` line | fixed before the first push |
| first notes draft | stray bullets, wrong macOS floor, "static builds" | written before the macOS facts were in | rewritten: macOS 12, "linked against system libraries only", no leftovers |
| `PLAN.md` | the three pipeline boxes were ticked before any run was green | written ahead of the evidence | left ticked only after runs 48831612000 (Linux, Windows) and 48838490791 (macOS) |
| `THIRD-PARTY-LICENSES.md` | "Static builds" for macOS | assumption | the binaries link `libbz2`, `libc++`, `libiconv`, `libobjc`, `libSystem`; wording changed |

## How to work with it — cutting the next release

1. Land the work as branches that are green on their own heads; fast-forward
   `main`.
2. Bump the four version places; write `.github/release-notes/vX.Y.Z.md`
   (with `<!-- pipelines -->`) and put screenshots into
   `.github/release-notes/vX.Y.Z/`.
3. Wait for `main` to be green (all three bundle pipelines).
4. `git tag -a vX.Y.Z -m "…" && git push origin vX.Y.Z`.
5. Watch the tag run; the `Release` job publishes. Verify with the public API
   (assets, sizes, `SHA256SUMS`).
6. Write the iteration's context file (see iteration 05).

## Left open

- Signing and notarization (hooks only).
- The release job itself ran for the first time for `v0.0.2` — see 05.

Next: [05 — Release v0.0.2 and handoff](05_release_v0.0.2_and_handoff.context.md).
