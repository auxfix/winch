# 19 — The README, rewritten for humans

| | |
| --- | --- |
| Iteration | 19 |
| Branch | `docs/readable-readme` (this file's PR on `auxfix/winch`) |
| Request | the owner, 2026-12-12: "let's make the description a little less technical and a bit more presentable with eye candies and more or less plain English description" |
| Requirements | none in `ASSIGNMENT-v0.1.0.md` (post-release polish); rule 14; B-14 via `check-brand.sh` |

## Why it is built this way

The README is the first thing a visitor reads, so the plain-language front
page and the eye candy sit first and the engineering detail moves into
folded `<details>` sections instead of being deleted. Every claim kept had
already been verified elsewhere; no new fact was invented for presentation.
The brand heading stays byte-for-byte intact because `check-brand.sh` gates
it.

## What was wrong with the old README


It had grown by accretion and read like release engineering notes: the v0.0.x
"Personal-use MVP" positioning was still in the opening line, the test counts
said 87/36 (they are 270/154), the dependency tree said 480 crates (it is
563), and the Contributing section claimed "no playlists/quality pickers in
v1" — while playlists shipped in v0.1.0 and sit on the front page of the app.
The PR 12 refresh (readme-d2.py) updated features, screenshots and the
platform table but missed exactly these four stale spots.

## What changed

- **A proper front page**: line 1 stays `# Winch` (the brand gate checks the
  first heading byte-for-byte), then a centered block — the logo, the tagline
  ("Pull videos in. Keep them."), four badges (release, CI, licence,
  platforms), the three screenshots, and three links (download, site,
  issues).
- **Plain-English features**: every bullet now leads with an emoji and reads
  as a sentence ("Look before you leap", "A queue that remembers") instead of
  a spec line; the facts are unchanged.
- **The technical half is folded, not deleted**: getting set up, engine
  fetch, building, architecture, the gates, releases/manifest/mirror and
  code signing moved into `<details>` sections under "For developers" —
  same content, out of a first-time reader's way.
- **The four stale facts fixed** (counts, crates, positioning, the wrong
  "deferred" claim), and the Licensing bullet now matches
  `THIRD-PARTY-LICENSES.md`'s PR 12 correction (`r-efi`'s LGPL option is one
  of three; the MIT option applies).

## Evidence and method

- Only facts that were already verified elsewhere were kept; nothing new is
  claimed. The screenshots are the ones taken live for the release
  (`docs/context/17_live_run_fixes.context.md`).
- `bash scripts/check-brand.sh` — OK (heading intact, no old-brand strings).
- The page was proofread against the tagged README section by section; the
  install table, platform table, signing warnings, mirror steps and secret
  tables are unchanged in substance.

## What went wrong

The earlier PR 12 README refresh had missed four stale facts: 87/36 test
counts, 480 crates, the "Personal-use MVP" positioning, and the claim that
playlists/quality pickers were not in v1 (they shipped in v0.1.0). This
iteration found and corrected all four; the stale screenshots were replaced
later in iteration 22.

## How to work with it

Edit the prose in `README.md`, keep the first heading `# Winch`, and run
`bash scripts/check-brand.sh` and `node scripts/check-context.mjs` before
claiming the docs are done. Screenshots live in `.github/release-notes/` and
the landing-page variants in the separate `winch-site` repository.

## Left open

No content item from this iteration remained open; the screenshots were
refreshed in iteration 22 and then retaken at the compact window size in the
follow-up for issue #58.

## Second pass (the owner's feedback)

"Needs a bit of emoji and over eye candies — too boring for such a fun tool."
The hero gained a three-step line and sparkles, a "Zero setup" call-out and a
fun-stats strip (424 tests, 4 platforms + friends, 3 installers, 6 presets,
563 licence-checked crates), a "No spying" bullet (V-1: no telemetry —
already implemented and tested), and OS/emoji accents in Install. No factual
claim changed; the numbers were already verified in this cycle.

