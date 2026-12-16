# 18 — The v0.1.0 release: tag, publish, verification, handoff

| | |
| --- | --- |
| Iteration | 18 |
| Branch | `chore/release-v0.1.0` ([PR #39](https://github.com/auxfix/winch/pull/39), merged as `c6e4b82`) |
| Tag | `v0.1.0`, annotated, on `c6e4b82` — the commit whose own run [48980736935](https://github.com/auxfix/winch/actions/runs/48980736935) was green on Frontend, Rust, the three bundles and the Release rehearsal |
| Tag run | [48995772451](https://github.com/auxfix/winch/actions/runs/48995772451) — rebuilt all three bundles from the tag, then `scripts/ci-release.sh` published |
| Release | https://github.com/auxfix/winch/releases/tag/v0.1.0 |
| Requirements | C-8…C-14, D-1…D-3; §13.2's checklist; §14's report |

## What was in the release prep (PR #39)

- Version `0.1.0` in `package.json`, `src-tauri/tauri.conf.json`,
  `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `package-lock.json`.
- `.github/release-notes/v0.1.0.md`: YAML-ish front matter for the manifest
  (title, five highlights, requirements per system, three screenshots) + the
  `<!-- pipelines -->` marker + install notes per system + the unsigned
  warning + licensing + "If you installed yt-ui 0.0.1".
- Three screenshots in `.github/release-notes/v0.1.0/` taken from the built
  AppImage after a real Rutube and a real YouTube download ([17](17_live_run_fixes.context.md)).
- `docs/verification.md` — the §13.2 record that did not exist yet.
- README: v0.1.0 features, screenshots, the platform table (D-2).
- `THIRD-PARTY-LICENSES.md`: 563 crates, every declared licence re-read from
  crates.io on 2026-12-12; the "no LGPL anywhere" sentence corrected —
  `r-efi` offers `MIT OR Apache-2.0 OR LGPL-2.1-or-later`, and the MIT
  option applies (D-1).
- The brand gate's allowlist gained `.github/release-notes/v0.1.0.md` (its
  "If you installed yt-ui 0.0.1" section is required by C-9).

## What went wrong on the way to the tag (both fixed in the same PR)

1. **A Windows-only test failure was a real ordering bug.** Run
   [48979064352](https://github.com/auxfix/winch/actions/runs/48979064352)
   failed on `adds through add_playlist with exactly the selected entries`:
   the button read "Add 3 to queue" after a "Select none" click. The
   checklist's "every loaded entry selected" default was applied in an
   effect that runs *after* the list is on screen, so a click in that window
   was overwritten. The selection owner now sets the default during render
   (`50fb562`). The Linux frontend job had run this test green for a week —
   a reminder that only the full matrix is the gate.
2. **The manifest's front-matter parser crashed on the real notes.** A
   highlight that merely contains a colon ("A persistent download queue:
   pause, resume, retry") was parsed as a `- key: value` map and the parser
   threw. Found by running `release-manifest.mjs front` on the real file
   locally, before the rehearsal could fail after 25 minutes of bundles.
   Only `- word: …` starts a map now; RED → GREEN with a new test (`c6e4b82`).

The release path was then proven locally end to end: four 60 MB fixture
bundles named `Winch_0.1.0_*` through `RELEASE_DRY_RUN=1
bash scripts/ci-release.sh` with a stubbed `gh` — verify, SHA256SUMS, notes
assembly, manifest build + schema-1 validation, nothing published.

## The tag run

| Job | Result |
| --- | --- |
| Frontend | success |
| Rust | success |
| Linux bundle (AppImage + .deb) | success |
| Windows bundle (NSIS) | success |
| macOS bundle (universal DMG) | success |
| **Release** | **success — published** |
| CI report | success |

## What was verified after the publish (C-12)

- `gh release view v0.1.0`: not a draft, not a pre-release, every expected
  asset present and non-empty (AppImage, .deb, -setup.exe, universal.dmg,
  SHA256SUMS, latest.json, the three screenshot PNGs).
- The four installers were **downloaded** and `sha256sum -c SHA256SUMS`
  matched byte for byte.
- `latest.json` attached to the release and identical on the `releases`
  branch (`https://raw.githubusercontent.com/auxfix/winch/releases/latest.json`).

## Why it is built this way

The tag was pushed only once the exact commit was green, the macOS job had
completed (not merely started), and the dry-run rehearsal had passed; that
removed the need for another confirmation round on `main`. The release notes
compare against the previous published release from `gh release list`, not a
tag, so the tagged-but-unpublished v0.0.2 could not empty the generated notes.
The landing site was deployed by `workflow_dispatch` so the release could be
verified immediately instead of waiting for an hourly schedule.

## The rest of the checklist


- **C-13**: one line on the published v0.0.1 release notes: superseded by
  Winch v0.1.0.
- **C-14**: the landing switched from the GitHub API to the release
  manifest; deploy triggered by `workflow_dispatch` (the
  `repository_dispatch` token is absent — the hourly schedule would have
  done it too). Live check: the page shows v0.1.0 and every download link
  answers.
- **§13.2**: PRs 1–9, 11, 12 merged and green; PR 10 sacrificed (issue
  [#38](https://github.com/auxfix/winch/issues/38)); `docs/verification.md`
  in place; the three pipelines green and completed on the tagged commit.

## Decisions on the owner's behalf (this iteration)

- The tag was pushed the moment C-10's preconditions held (green run on the
  exact commit, macOS **completed**, rehearsal green) — no extra confirmation
  round on `main`, because the ff-merge commit *is* the tested commit.
- The landing deploy was triggered by `workflow_dispatch` instead of waiting
  for the hourly schedule, so the verification could happen immediately.
- The v0.1.0 notes compare against **v0.0.1**, not the tagged-but-unreleased
  v0.0.2 (`gh release list` picks v0.0.1; `ci-release.sh` documents why).

## How to work with it

The release path is tag-driven: bump the version in the manifests, write
`.github/release-notes/vX.Y.Z.md` with the `<!-- pipelines -->` marker, let
the pipelines and Release rehearsal go green on the branch, merge through the
owner's PR click, then push the tag and watch the tag run. Verify the published
release with the downloaded assets, `SHA256SUMS` and `latest.json`; record the
result in `docs/verification.md` and the next context file.

## Only the owner can do next


- Signing: `APPLE_CERTIFICATE` / `WINDOWS_CERTIFICATE` (+ notarization
  secrets) — without them the builds are unsigned and SmartScreen/Gatekeeper
  warn (the notes say so).
- Mirror/CDN/landing-dispatch secrets (`MIRROR_*`, `LANDING_DISPATCH_TOKEN`)
  — everything optional stayed stub-verified.
- Decide the fate of the stray `v0.0.2` tag (it stays, per the assignment).

## Left open

- Everything in the issue tracker: [#10–#26](https://github.com/auxfix/winch/issues)
  (the §11 backlog, the macOS FFmpeg Intel source deadline of January 2027)
  and [#38](https://github.com/auxfix/winch/issues/38) (the sacrificed
  ui-polish PR: design system, contrast gate, motion rules, About box).
- `docs/verification.md` §3 lists what no network here could verify:
  login-only YouTube/Instagram/VK downloads, video presets through the
  window, the windowed app on Windows/macOS, the system trash on
  Windows/macOS.
