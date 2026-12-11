# 06 — CI hygiene: one run per push, a concurrency group, the automatic macOS re-queue

| | |
| --- | --- |
| Iteration | 06 — pull request 1 of the v0.1.0 assignment ([`ASSIGNMENT-v0.1.0.md`](../../ASSIGNMENT-v0.1.0.md), §9 row 1) |
| Branch | `ci/hygiene`, stacked on the context-folder commit (pull request #9) |
| Rules | C-1 (concurrency), C-2 (one run per push), C-3 (macOS capacity policy) |
| Files | `.github/workflows/ci.yml`, `.github/workflows/macos-requeue.yml`, `scripts/macos-requeue.sh`, `scripts/ci-release.sh` |
| Also | the fix for the `Release` job that failed on the first real tag run, and the **Release rehearsal** job |
| Pre-flight | all eleven checks of §3, logged in `CONTEXT.md` → "Pre-flight — v0.1.0" |

## The request

"`ci/hygiene` — C-1, C-2; the C-3 policy written down, and the automatic
re-queue workflow as far as it can be verified. Done when merged; one run
per push observed." It is the first PR because it "pays for the rest of the
run": every later push was costing two full workflow runs, macOS runner
included.

## What was built

**C-2 — one run per push.** The `pull_request` trigger is removed from
`ci.yml`. Every branch push still runs the whole workflow (`branches:
["**"]`), so a PR head is verified on its own commit; the pull request shows
those checks. What the old trigger cost: for each open PR, each push started
two identical runs — six Linux-class jobs and **two** macOS jobs on a scarce
runner pool. On 2026-12-11 that was visible all day: runs
48839570490/48839599579/48839653023/… were cancelled duplicates.

**C-1 — concurrency.**

```yaml
concurrency:
  group: ci-${{ github.event_name }}-${{ github.ref }}
  cancel-in-progress: >-
    ${{ github.event_name == 'push' && github.ref_type == 'branch' && github.ref != 'refs/heads/main' }}
```

One run per ref. A superseded push on a feature branch frees its runners;
a tag run and a push to `main` are never cancelled (they publish).

**C-3 — the macOS re-queue.** A new workflow, `macos-requeue.yml`
(`workflow_run` on `CI`, `completed`; `permissions: actions: write`,
`contents: read`; its own concurrency group) runs
`scripts/macos-requeue.sh` after every CI run. The script re-runs the failed
jobs of that run **only** when all of these hold:

| Condition | Why |
| --- | --- |
| the macOS job's conclusion is `cancelled` | the only "failure" that is not one ("not acquired by Runner of type hosted") |
| every other job is `success` or `skipped` | a real failure somewhere else must stay red |
| fewer than three attempts were made | bounded: at most two automatic re-runs |
| the run is for the branch tip, or for a tag (no branch ref) | never resurrect a superseded commit |
| the run is `completed` | someone (or something) is already re-running it |

## Why it is built this way

- **No `pull_request` trigger rather than a restricted one.** The push run
  already proves the head commit; a second run adds no information. Fork PRs
  are not a case for a personal repository.
- **The re-queue is a separate workflow, not a step inside CI.** A job cannot
  re-run its own run; a `workflow_run` workflow gets the finished run's id
  and attempt count for free.
- **The tip guard matters more than it looks.** With C-1, a superseded run is
  cancelled while its macOS job is queued — which looks exactly like a
  capacity cancellation from the inside (macOS `cancelled`, everyone else
  green). Comparing the run's SHA with the branch tip tells the two apart.
- **Re-run failed jobs, not the run.** Linux, Windows and the gates keep
  their results; only the macOS job (and what depends on it) runs again.

## What went wrong

Nothing reached CI. The stub test harness itself needed four fixes before it
ran (a quoted array expansion is not treated as assignments, a `cd` that
resolved to `/`, a missing `STUB_JOBS`); the script under test did not
change. Worth remembering: a test that cannot run proves nothing — read its
first output before trusting a green line.

## The broken `Release` job, fixed here

The first real tag run (`v0.0.2`, [run 48856471538](https://github.com/auxfix/yt-dlp-ui/actions/runs/48856471538))
built every artifact and then failed with `expected exactly one *.AppImage
in dist/, found 0`. The cause is in the upload log: the Linux job uploaded
two paths, so `upload-artifact` made their least common ancestor the root
and `dist-linux` held `appimage/…` and `deb/…`; `download-artifact` kept
that layout. A stubbed dry run with flat dummy files could never show it.

| Change | Where |
| --- | --- |
| stage both Linux bundles in one flat directory and upload that | `ci.yml`, `linux` job |
| flatten a nested `dist/` before counting; `RELEASE_DRY_RUN=1` stops after verify + `SHA256SUMS` + notes | `scripts/ci-release.sh` |
| **Release rehearsal** job: on every branch push (`github.ref_type != 'tag'`), download `dist-*` exactly like `Release` and run the script with `RELEASE_DRY_RUN=1` | `ci.yml`, `rehearsal` job |

Why a job and not a fixture test: the failure was in the wiring between
three actions across three runners, which only the real artifacts of a real
run reproduce. The rehearsal is that proof — two minutes on an Ubuntu
runner, without the publish.

A rehearsal runs on a branch, so the script got two rules: it rehearses with
the newest real `v*.md` notes, and it writes a placeholder instead of
calling `generate-notes` for a tag that does not exist.

## Evidence

`bash /tmp/ytui-scratch/test-requeue.sh` — nine scenarios against a stub
`gh`, all passing; the stub's call log shows reads only, then exactly one
`run rerun <id> --failed` for the cases that should re-run. Both workflow
files parse (`yaml.safe_load`). `bash -n` clean. The release script: RED →
GREEN on the real layouts (`test-rehearsal.sh`, eight checks; the eighth —
the release title sourced from `brand/brand.json` — added by PR 2) — the script
as it was on `main` fails on the nested layout; the new one passes nested
and flat, still fails on a missing DMG, calls nothing but `gh run list` in
a rehearsal, and without the flag refuses to publish from a branch.

What cannot be verified before the merge: the workflow only becomes active
from the default branch, so its first real run happens on the next CI
completion after it is on `main` — expected output for a healthy run: "the
macOS job is success — nothing to do". The capacity case can only be seen
when GitHub cancels a macOS job again.

## How to work with it

- Push once or twice per PR; an amended commit supersedes the old run
  automatically.
- Never cancel a queued run whose commit is still the branch tip — the
  re-queue would start it again. Let it finish, or push the successor.
- If a macOS job stays cancelled and the re-queue did not catch it:
  `gh run rerun <id> --failed`.
- A capacity cancellation is never a reason to change code.

## Left open

- Whether a re-run made with the default `GITHUB_TOKEN` fires `workflow_run`
  a second time (so that the loop reaches attempt 3 by itself) — observed on
  the first real capacity cancellation; manual `gh run rerun --failed` covers
  it either way.
- "One run per push observed" is confirmed with the next PR's checks.

Next: 07 — the brand (pull request 2).
