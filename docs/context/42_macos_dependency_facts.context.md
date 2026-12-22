# 42 — macOS engine dependency facts: the Intel FFmpeg deadline (ENG-FFM-01)

| | |
| --- | --- |
| Iteration | 42 |
| Work id | `ENG-FFM-01` · unit 1 of `docs/planning/agent-work-units.md` · bundle `bundle:macos-media-01` |
| Branch | `unit/78-macos-dependency-facts` (documentation only) |
| Pull request | [#137](https://github.com/auxfix/winch/pull/137) |
| Issue | [#78](https://github.com/auxfix/winch/issues/78), parent [#25](https://github.com/auxfix/winch/issues/25), unblocks [#79](https://github.com/auxfix/winch/issues/79) |
| Baseline | app `c07d2da` (application code unchanged from v0.1.4), site `a1dc2eb` |
| Tests | unchanged: cargo **289**, vitest **175**, site **42** — no product code or script touched |

## Request and goal

The owner started the first Q0 unit from the planning dashboard on 2026-12-22: "unit 1 (#78) lets do it." Issue #78 asks to turn "Intel release builds stop in January 2027" into a dated, sourced fact table the replacement decision can rely on, and to capture the newest known-good Intel build before it disappears. Its acceptance criteria: `docs/dependency-sources.md` exists with a provenance table for every macOS binary and a dated source link; the last verified Intel release build is captured with version and checksum; the risk to the universal DMG is described in one paragraph a maintainer can act on; no production script is changed. Choosing a replacement is the explicit non-goal (#79, decision D-01).

## What was built

`docs/dependency-sources.md`, new, the only product of this iteration:

- **The upstream notice, quoted with URL and retrieval date.** The front page of ffmpeg.martin-riedl.de says, under "Timeline for macOS (Intel) Builds": "Apple has announced the discontinuation of Intel macOS, and so will I. starting January 2026: no more regular snapshot builds for macOS Intel; starting January 2027: no more release builds for macOS Intel." The page's own listing agrees: the newest Intel snapshot is dated 01 Jan 2026, the newest Intel release 20 Nov 2026.
- **A provenance table for all seven downloads behind the four binaries in the DMG** (ffmpeg and ffprobe, arm64 and Intel; `yt-dlp_macos`; deno aarch64 and x86_64): the URL the fetch script uses, the checksum file, what the redirect resolved to on 2026-12-22, version, size, SHA-256 and licence.
- **The build identity of the FFmpeg builds**: version string, compiler, the configuration line (`--enable-gpl --enable-version3`, no `--enable-nonfree`), library versions, and what the bundled universal binary reports for `-version` and `-L` in the macOS CI job.
- **The pinned newest Intel release build**: direct file URLs, sizes and SHA-256 for `ffmpeg.zip` and `ffprobe.zip` of build 9.1, with the caveat that "last" means "newest on 2026-12-22".
- **One paragraph on what breaks**: only the universal DMG, because `scripts/fetch-engine.sh macos` needs an amd64 FFmpeg; Linux and Windows take FFmpeg from yt-dlp's FFmpeg-Builds. The two possible outcomes after January 2027 are stated, and so is that upstream promises neither.
- **A "Not verified" list and the commands to re-verify.**

Around it: this record, the index row in `docs/context/README.md`, a work-log entry in `CONTEXT.md`, and one sentence in `AGENTS.md` pointing at the new file where it used to say only "find a new source before then". On the board, #78 moved from Ready to In Progress at the start and to Review when the PR opened.

## Why it is built this way

- **A documentation file, not a script change.** The issue forbids changing production scripts and defers the replacement to #79. A decision needs the facts first; a premature pin or a new download host would be that decision made by an agent.
- **Full checksums and direct URLs in the file.** "Latest" redirects move. The one thing that must survive January 2027 is the ability to recognise and re-find build 9.1.
- **Every claim carries its source and date.** The issue's verification scenario is a documentation review where "every table row cites a URL and retrieval date".
- **"Not verified" is a section of its own.** The single most useful unknown — whether the Intel files stay downloadable after the cutoff — cannot be answered in December 2026, and the decision in #79 should know that it is unknown rather than assume either way.

## What went wrong

1. **The first local checksum comparison printed FAIL for all four zips.** The published `.sha256` file names the asset `ffmpeg.zip`; the downloaded copies had been saved as `ffmpeg-amd64.zip`, so the lookup found no expected value and compared against an empty string. The computed hashes equalled the published ones. Re-ran the comparison keyed by the published asset name — which is what `verify` in `scripts/fetch-engine.sh` does — and all four matched.
2. **The macOS binaries cannot be executed on the Linux dev machine.** `-version` and `-L` were therefore not produced locally. Version and configuration were read from upstream's `versions.txt` next to each zip and confirmed with `strings` on the binaries; the actual `-version` and `-L` lines were taken from the macOS job's smoke log in the `ci-report` branch of run 51013888899.
3. **`gh issue view` rejects `--comments` together with `--json`.** The issue's comments were read through the REST endpoint instead. It had none.
4. **A GraphQL probe used a field that does not exist** (`ProjectV2.firstView`); removed it. The Status option ids turned out to be the short ids the planning workspace already stores in `fields.json`.

## Evidence

- Upstream, retrieved 2026-12-22 (UTC): front page [ffmpeg.martin-riedl.de](https://ffmpeg.martin-riedl.de/) (notice and build listing); [Intel release history](https://ffmpeg.martin-riedl.de/info/history/macos/amd64/release) (9.1 of 2026-11-20 is the newest); `versions.txt` of builds `1795212433_9.1` (amd64) and `1795207104_9.1` (arm64).
- Checksums: all seven files were downloaded on the dev machine on 2026-12-22 and their SHA-256 computed; each equalled the value in the publisher's checksum file. Values are in `docs/dependency-sources.md`.
- Architectures: `llvm-lipo -info` on the downloaded files — `yt-dlp_macos` is `x86_64 arm64`, each FFmpeg slice and each deno zip is single-architecture.
- Versions from the bundle: macOS job of CI run [51013888899](https://github.com/auxfix/winch/actions/runs/51013888899), 2026-12-22 (`ci-report/ci-report-macos/smoke.log`): yt-dlp `2026.12.18.232715`, ffmpeg and ffprobe `9.1-https://www.martin-riedl.de`, deno `2.9.9`, "ffmpeg license: GPL-3.0-or-later (--enable-gpl --enable-version3, no nonfree)".
- Gates on this branch before the PR was opened: `node scripts/check-context.mjs`, `node scripts/test-check-context.mjs`, `bash scripts/check-brand.sh`.
- CI: the checks on pull request [#137](https://github.com/auxfix/winch/pull/137); the run link and its results are in the PR description and in the evidence comment on #78.

## How to work with it

- **For the D-01 decision (#79):** read the Summary and "What breaks" in `docs/dependency-sources.md`. The choice is between pinning build 9.1 for Intel, finding another Intel source, building from source, or shipping arm64-only — none of them is made here.
- **Before relying on any checksum in the file:** run the commands under "How to re-verify". The dated fact is the notice; the checksums are a snapshot of 2026-12-22.
- **If the Intel redirect disappears:** `bash scripts/fetch-engine.sh macos` stops with `no redirect target for …` in the macOS job. That is the signal described in the file, not a new failure to debug from scratch.
- No copy of the Intel build is stored in the repository (rule 1). If the decision is to pin 9.1, where the pinned copy lives is part of #79.

## Left open

- Owner merge click on [#137](https://github.com/auxfix/winch/pull/137); #78 closes with the merge and its evidence comment.
- Decision D-01 in #79: what replaces the Intel release channel. Dated: the cutoff is "starting January 2027" and its exact day is not stated upstream.
- Unknown until the cutoff passes: whether the amd64 release files and the `redirect/latest/macos/amd64/release/` URLs stay downloadable, and whether one more Intel release appears before then.
- Not checked: yt-dlp's and deno's plans for Intel macOS — only their current assets were verified.
- Not read: `ffprobe -L` (the smoke check reads `-L` from `ffmpeg` only).
