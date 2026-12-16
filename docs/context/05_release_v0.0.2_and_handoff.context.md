# 05 — The v0.0.2 tag, the failed Release job, and the handoff to v0.1.0

| | |
| --- | --- |
| Iteration | 05 |
| Branch | `docs/context-folder` |
| Pull request | opened by the agent with `gh` — the first one not opened by hand (this file cannot contain its own commit hash or PR number; both are visible on the pull request) |
| Release | **none** — `v0.0.2` is tagged but was never published (the `Release` job failed; §2). Superseded by v0.1.0 ([`ASSIGNMENT-v0.1.0.md`](../../ASSIGNMENT-v0.1.0.md)) |
| Tag | `v0.0.2`, annotated, on `b8aa5f8` — see "Why the tag sits on `b8aa5f8`" |
| Requirements | US-5.4 (release), US-6.3 (install instructions); the context bake was requested by the repository owner directly |

## Outcome (read this first)

The cycle did **not** end in a published v0.0.2. `main` went green on
`b8aa5f8`, the tag was pushed, every pipeline built and smoke-checked its
artifact on the tagged commit — and the `Release` job failed on a wiring bug
that only a real tag run could show (§2). Before it was fixed, the repository
owner's `ASSIGNMENT-v0.1.0.md` (merged 19:10 UTC) made **v0.1.0 the next
release": "Replaces the prepared but never released 0.0.2". So 0.0.2 stays
tagged and unreleased, the tag is not deleted (that assignment forbids
deleting tags), and the release-job fix is carried into the v0.1.0 release
work. The second half of the goal — the context folder — is what this
iteration delivered.

## Goal

Two things finish the cycle:

1. **Ship v0.0.2**: tag the release commit once `main` is green on it, let the
   `Release` job publish, and verify what was published through the public API.
2. **Bake the context**: one explicit, self-contained file per work iteration
   under `docs/context/`, the standing rule that this happens after *every*
   task (AGENTS.md rule 14), and the index that ties the files together.

## 1. The wait for a macOS runner on `b8aa5f8`

Nothing may be tagged until all three pipelines are green on `main` at
`b8aa5f8` (the merged release commit). Its push run
[48846587387](https://github.com/auxfix/yt-dlp-ui/actions/runs/48846587387)
went green on Frontend, Rust, Linux and Windows in ~7 minutes — and the macOS
job sat in the queue:

| Time (UTC) | What happened |
| --- | --- |
| 18:22:39 | run created; macOS job queued for a `macos-latest` (arm64) runner |
| 18:37:40 | attempt cancelled: "The job was not acquired by Runner of type hosted even after multiple attempts" — no code failure |
| 18:37:42 | the `CI report` job of attempt 1 still ran (it is `if: always()`) |
| 18:38:26 | a background watcher re-ran the failed jobs inside the same run (`gh run rerun --failed`) → attempt 2 |
| 18:38:29 | attempt 2's macOS job queued again |
| 18:53:29 | attempt 2 cancelled the same way, again without ever getting a runner |
| 19:00:26 | attempt 3 (the watcher re-ran again) — a runner was acquired ("GitHub Actions 1000000479") |
| 19:16:27 | **run green**: all five jobs + `CI report` success, `Release` skipped (not a tag); the watcher reported "GREEN (re-runs used: 1)" — two capacity cancellations, no code change |

A watcher script did this unattended: watch the run with
`gh run watch --exit-status`; if the only non-green job is the macOS bundle and
its conclusion is `cancelled`, re-run the failed jobs, keep watching; any other
failure stops with the failing log. Capacity cancellations are expected — the
status page was checked during the wait: all components operational, no
incidents; it is runner scarcity, not an outage. (The repository owner saw
"runner offline" from the outside; the queue is the explanation.)

### What landed on `main` while the release was in flight

At 19:10:15 UTC — six minutes before the tag was pushed — the repository
owner merged pull request #8 (`docs/v010-assignment`): a single new file,
`ASSIGNMENT-v0.1.0.md` (1 016 lines), the brief for the next cycle
("branding, platforms, queue, separate landing…"). Docs-only, no conflict
with the context folder; the branch was rebased onto that merge commit
(`aded773`) before it was pushed. It does mean `main` is ahead of the tag by
docs-only commits — see the next paragraph for why that is fine.

## 2. Tag and release

Preconditions met → the tag was pushed from a clean checkout of `b8aa5f8`:

```bash
git tag -a v0.0.2 -m "yt-ui v0.0.2 — Linux, Windows and macOS: …" b8aa5f8
git push origin v0.0.2
```

The tag push runs the same workflow once more on the tagged commit (all five
jobs), and because the ref is `refs/tags/v0.0.2` the **Release** job runs
after them: `scripts/ci-release.sh` verifies the four artifacts (exactly one
per OS, each ≥ 50 MB), writes `SHA256SUMS`, assembles the notes from
`.github/release-notes/v0.0.2.md` (pipeline links inserted at the
`<!-- pipelines -->` marker, commit log appended), publishes idempotently, and
verifies what was published.

What the release *would have contained* (artifact sizes as measured by the
pipelines at `b8aa5f8` — built and smoke-checked on the tagged commit, never
published):

| Asset | Size | Smoke check that proved it |
| --- | --- | --- |
| `yt-ui_0.0.2_amd64.AppImage` | 294 MB | extracted; engine ran from `<APPDIR>/usr/lib/yt-ui/engine` |
| `yt-ui_0.0.2_amd64.deb` | 235 MB | installed; engine ran from `/usr/lib/yt-ui/engine` |
| `yt-ui_0.0.2_x64-setup.exe` | 156 MB | silent install `/S` → `%LOCALAPPDATA%\yt-ui`; engine ran from `<install>\engine` |
| `yt-ui_0.0.2_universal.dmg` | 253 MB | `hdiutil verify`, mounted, all binaries universal, macOS 12.0 floor consistent, `codesign --verify --deep --strict` |
| `SHA256SUMS` | — | all four artifacts, written by the release job |
| `download.png`, `history.png`, `settings.png`, `icon.png` | — | release-notes screenshots, uploaded as assets |

Every pipeline's smoke check also printed
`ffmpeg license: GPL-3.0-or-later (--enable-gpl --enable-version3, no nonfree)`.

### What went wrong — what the tag run actually did

| Tag run [48856471538](https://github.com/auxfix/yt-dlp-ui/actions/runs/48856471538) (push of `refs/tags/v0.0.2`, 19:16:46 UTC) | Result |
| --- | --- |
| Frontend, Rust | success |
| Linux bundle | success — `dist-linux` uploaded, 529 242 187 bytes |
| Windows bundle | success — `dist-windows`, 156 468 821 bytes |
| macOS bundle | success — a runner was acquired at once this time |
| **Release** | **failure** — `RELEASE FAIL — expected exactly one *.AppImage in dist/, found 0` |
| CI report | success |

**Root cause, read from the upload log rather than guessed:** the Linux job
uploads two paths (`bundle/appimage/*.AppImage` and `bundle/deb/*.deb`), so
`actions/upload-artifact` takes their least common ancestor
(`…/src-tauri/target/release/bundle`) as the artifact root — "Multiple search
paths detected … This will be the root directory of the artifact". The
artifact therefore holds `appimage/yt-ui_0.0.2_amd64.AppImage` and
`deb/yt-ui_0.0.2_amd64.deb`; `actions/download-artifact` with
`merge-multiple: true` keeps that layout; `scripts/ci-release.sh` counts
artifacts at depth 1 of `dist/` and finds none. The Windows and macOS jobs
upload a single path each and are flat — which is why the stubbed dry run
(flat dummy files in `dist/`) passed.

**Not fixed on `main` yet.** The fix belongs to the release-job rework of the
next cycle (`ASSIGNMENT-v0.1.0.md`, PR 11 / C-5): stage the Linux bundles in
one flat directory before uploading, make `ci-release.sh` nest-tolerant, and
test the script in CI against fixture artifacts — including a nested one.
Until then **every tag run fails the same way**; push no tag before that
lands (`CONTEXT.md` §12).

> Fixed one iteration later, ahead of plan — [06](06_ci_hygiene.context.md):
> flat staging upload, a nest-tolerant script, and the Release rehearsal
> job that proves the release path on every branch push.

### Why the tag sits on `b8aa5f8` (and docs commits land after it)

The assignment says "tag on the final merged commit"; the context bake is a
later request and can only be *written after* the release exists — its facts
(run ids, verification results) do not exist before the tag. So the order is:
release commit `b8aa5f8` → tag → release published and verified → the context
folder lands on `main` as a docs-only commit. Nothing about the shipped
artifacts changes with that commit: it touches `docs/context/`, `AGENTS.md`,
`CONTEXT.md` and `README.md` only. The release page states the exact commit
(`b8aa5f8`) in its pipeline links, so the shipped state is unambiguous.
The same logic covers the owner's `ASSIGNMENT-v0.1.0.md` commit (#8), which
had landed minutes earlier: re-pointing the tag onto it would have cost a
full extra pipeline cycle — with the macOS queue — for a zero-artifact-delta
docs commit.

### Evidence — verifying what was published

The verification ran against the **public** API (no repo admin needed):

- `GET /repos/auxfix/yt-dlp-ui/releases/tags/v0.0.2` — the release exists,
  is not a draft, and carries every expected asset with a non-zero size;
- each asset's `browser_download_url` is fetched (`Content-Length` > 0);
- `SHA256SUMS` is present and lists all four artifacts.

**It never ran.** No release was created — the script stops before any
`gh release` call — `gh release view v0.0.2` answers "release not found", and
v0.0.1 is still the only published release. What *was* verified is the input
side: the run's artifact list shows `dist-linux` 529 MB, `dist-windows`
156 MB and `dist-macos` 253 MB, and each pipeline's smoke check passed on the
tagged commit.

## 3. The context folder (this one)

The repository owner asked, after the release work was done: bake *all*
explicit context into `AGENTS.md`/`CONTEXT.md`, make that a standing rule
after every task, and put one file per work iteration into a folder, named
`NN_name_of_feature.context.md`.

What was created:

- `docs/context/README.md` — the index: one row per iteration, plus the
  recipe for adding the next one (structure to copy, what a file contains,
  when to write it);
- `docs/context/00_v0.0.1_baseline.context.md` — back-filled: what existed
  before this cycle, the five debts the cycle paid;
- `docs/context/01_update_engine_keeps_bundled_tools.context.md` — the
  `engine::sibling_dir` fix, RED → GREEN;
- `docs/context/02_windows_pipeline_and_ci_report.context.md` — the Windows
  pipeline, smoke checks, `ci-step`/`ci-report`, the fetcher — and all nine
  failed runs in order;
- `docs/context/03_macos_universal_dmg_pipeline.context.md` — the macOS
  source decision, the universal build, the smoke check, the seven failed
  attempts;
- `docs/context/04_licensing_docs_icon_release_v0.0.2.context.md` — the
  GPL-3.0 correction, the release job and its dry run, screenshots, branding,
  docs;
- this file.

`AGENTS.md` got **rule 14** ("A task is not done until its context is
written"): update `CONTEXT.md`, update `AGENTS.md` when a rule or gotcha
changed, add the next `NN_name_of_feature.context.md`, list it in the index.
The rule was followed for this iteration itself: this file is that rule,
applied.

## 4. How the pull requests really came about (and what changed)

Worth recording because it changed the working rules:

1. **No credential existed** when the branches were pushed; the Actions token
   cannot open pull requests. The repository owner opened all seven by hand
   (17:44–17:45 UTC), including four from the throwaway `ci/macos-retry-*`
   branches that had nothing to merge.
2. **A personal access token was pasted into the chat** as a way out. It was
   used for a single test call, stored for minutes at
   `~/.config/yt-ui/gh-token` (mode 600) — never on disk anywhere else, never
   in the repository — and deleted the same hour once `gh auth login` was set
   up. Its scopes (`admin:org`, `admin:repo_hook`, `copilot`, `gist`,
   `project`, `repo`, `workflow`, …) were far broader than this repository
   needs; the advice stands: **revoke it**.
3. **`gh` is logged in** (keyring, account `auxfix`, scopes `gist`,
   `read:org`, `repo`, `workflow`). From that point the agent wrote the
   titles and descriptions of #3, #4 and #7, closed the four throwaway PRs
   with a comment, retitled #1 and #2, and verified that no copy of the pasted
   token remained (`git grep`, the scratch directory, the config directory).
4. **Throwaway retry branches are retired.** They were the only way to get a
   fresh run without a token; with `gh`, `gh run rerun <id> --failed` re-runs
   the cancelled job inside the same run. Every pushed branch is a full extra
   run — twice while a pull request is open — competing for the same scarce
   arm64 runners. `AGENTS.md` (macOS gotcha) and `CONTEXT.md` §11.14 now say
   this explicitly.
5. **The first PR the agent opened itself** is the one carrying this folder —
   pushed from `docs/context-folder` and created with
   `gh pr create --title <commit subject> --body-file <commit message>` per
   `AGENTS.md` ("Pull requests").

## 5. Process changes recorded elsewhere (pointers, not copies)

| Change | Where it lives |
| --- | --- |
| Rule 14 — context written after every task | `AGENTS.md` hard rules |
| Retry a capacity-cancelled macOS job with `gh run rerun --failed`, never via throwaway branches | `AGENTS.md` gotchas; `CONTEXT.md` §11.14 |
| `gh` availability and the public fallbacks that still work | `CONTEXT.md` §11.6–7 |
| Backlog: stop the `push`+`pull_request` double run, add a concurrency group | `CONTEXT.md` §13.6 |
| This folder's recipe | `docs/context/README.md` |

## How to work with it

- Re-verify a release any time: `GET /releases/tags/v0.0.2` is public; the
  asset list must show the four artifacts + `SHA256SUMS` + the screenshots,
  all non-empty.
- Re-pushing the tag is safe — the release job edits in place; it re-runs the
  whole pipeline first, so expect ~30 minutes with the macOS queue.
- The next task starts with `docs/context/06_….context.md` — copy 02 for a
  debugging-heavy iteration, this one for a shipping/handoff one.

## Left open

- ~~The `Release` job fails on every tag~~ — fixed in iteration 06 (flat
  staging upload, nest-tolerant script, Release rehearsal job).
- `v0.0.2` stays on the remote as a tagged-but-unreleased commit; the v0.1.0
  release notes must compare against v0.0.1, not against it.
- The artifacts are verified by CI (installed, mounted, engine run, license
  checked) but no human has clicked the windowed app on Windows or macOS —
  `CONTEXT.md` §13.1.
- Signing/notarization hooks are wired and untested (no certificates).
- The `push` + `pull_request` double run and the missing concurrency group
  (§13.6) — one workflow PR, three green pipelines.
- Node 20 → 24 action majors (§13.5), Intel macOS ffmpeg source before
  January 2027 (§13.4).

Next: none yet — this is the newest iteration.
