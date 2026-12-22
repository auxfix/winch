# 43 — Release cadence: a patch per app unit, a minor per queue, automatic tags (D-14)

| | |
| --- | --- |
| Iteration | 43 |
| Work id | `REL-CADENCE-01` (roll-out, [#138](https://github.com/auxfix/winch/issues/138)) · also files `OS-DOWNGRADE-01` ([#139](https://github.com/auxfix/winch/issues/139)) and `SITE-VERSIONS-01` ([winch-site#27](https://github.com/auxfix/winch-site/issues/27)) |
| Branch | `planning/release-cadence` (documentation and planning only) |
| Pull request | [#140](https://github.com/auxfix/winch/pull/140) |
| Issue | [#138](https://github.com/auxfix/winch/issues/138) (policy recorded; milestone re-map and automatic tag still open), [#139](https://github.com/auxfix/winch/issues/139), [winch-site#27](https://github.com/auxfix/winch-site/issues/27) |
| Baseline | app `715b269` (unit 1 / #78 merged; main CI 51026084757 all seven jobs green, Release rehearsal included), site `a1dc2eb` |
| Tests | unchanged: cargo **289**, vitest **175**, site **42** — no product code, manifest or script touched |

## Request and goal

After unit 1 merged, the owner changed the release practice: "after each of unit of work we should bump patch version and make a release and each q will give minor bump … each new unit of work if it related to app functionality should has released artifact … also seems like we need history of versions kind of archive of all versions on site. so in case of degradation we could download stable previous version."

Two choices the owner confirmed: **numbering** = patch per app unit, minor at queue exit (Q0 patches v0.1.5, v0.1.6, … then v0.2.0 at Q0 exit; Q1 ends v0.3.0; Q2 ends v0.4.0; the existing milestone themes shift one queue); **tag approval** = tag automatically on green main, with no separate owner tag approval — until an automatic tag workflow exists, the agent pushes the tag once main CI is green.

The goal was to turn that into a recorded decision, a rewritten release policy, updated agent instructions and tracked work — without changing product code or shipping a release.

## What was built

- **Decision D-14 in `PLAN.md`** (decision log) and in `docs/planning/decision-register.md`: patch per app unit, minor per queue, automatic tag on green main, every published version downloadable, a downgrade must not lose user data. `D-05` (the single v0.1.5 scope decision) is marked superseded — "the first Q0 app unit ships as v0.1.5".
- **`docs/planning/release-policy.md` rewritten** (templates in the planning workspace first, then generated): the release cadence table (per-queue patch ranges and exit versions through v0.8.0, v1.0.0 stays a decision gate); release kinds (unit patch, queue minor, emergency correction, website-only); the per-unit and queue-exit gate lists (bump + notes in the unit PR, green main CI including Release rehearsal, tagged commit, tag run green, C-12/C-13/C-14 recorded on the unit issue, owner acceptance, unit context covers the release); regression-and-downgrade rules; the transition table for board milestones and trackers until `REL-CADENCE-01` lands; known operational facts (`CI-MAC-01`, re-push safety, fresh site deploy on `check:live`).
- **`docs/planning/agent-work-units.md` Delivery block**: a unit that changes `src/` or `src-tauri/` is a release unit — its pull request carries the five-manifest patch bump and `.github/release-notes/vX.Y.Z.md` with `<!-- pipelines -->`; research, documentation and CI-only units release nothing.
- **Three planned issues created on board #3** via the planning tooling (`manifest_d.py`, `06_cadence_apply.py`; fields, labels and parent links checked by `05_validate.py` and the board readback):
  - [#138](https://github.com/auxfix/winch/issues/138) `REL-CADENCE-01`, P0, Q0, order 45, Ready, WP-REL / RUN-37, verification "Release rehearsal" — re-map milestones (Q0 → v0.2.0, Q1 → v0.3.0, Q2 → v0.4.0), re-scope REL-015 and REL-020, add the automatic tag workflow, record the first patch release it produces.
  - [#139](https://github.com/auxfix/winch/issues/139) `OS-DOWNGRADE-01`, P1, Q0, order 40, Ready, WP-OS-04 / RUN-05, verification "Integration tests" — fixtures prove the previous release reads files a newer release wrote (settings verified, history/queue not yet).
  - [winch-site#27](https://github.com/auxfix/winch-site/issues/27) `SITE-VERSIONS-01`, P1, Q0, order 30, Ready, WP-WEB-05 / RUN-26, verification "Integration tests" — `/versions/` and `/ru/versions/` listing every release from the manifest with installers, checksums and notes.
- **`docs/planning/` regenerated** from the templates: 93 items (Q0 now 15), README start-here line, annual programme, execution queues, inventory (json/csv/md), decision register.
- **`AGENTS.md`** release bullet gained the cadence rule and the manual-tag fallback until the automatic workflow exists (#138).
- **`CONTEXT.md`** snapshot (HEAD `715b269`, branch `planning/release-cadence`, Q0 execution started, 93-item programme, 44 context files) and work-log section; this record and its index row.

## Why it is built this way

- **The policy lands first, the roll-out second.** Milestone renames, tracker re-scoping and an automatic tag workflow touch the board and `.github/workflows/ci.yml` — a workflow change must be proven by a real CI run (rule 9) and an automatic tag can only be proven by a real main push. Recording the policy and filing `REL-CADENCE-01` keeps this change reviewable and purely documentary; the transition table makes the gap explicit so nobody reads the old milestone names as the new scheme.
- **The bump and the notes travel inside the unit's pull request.** The `Release rehearsal` job runs `scripts/ci-release.sh` with `RELEASE_DRY_RUN=1` on every branch push, so a malformed notes file or missing `<!-- pipelines -->` marker fails on the PR itself, not at the tag. It also means the unit's own evidence comment can list the version that carries it.
- **Docs-only units release nothing** — unit 1 (#78) shipped two documents and no version bump; the first patch release under the new cadence will be unit 2 (#80) as v0.1.5. A release per documentation change would train the owner to ignore the releases.
- **Automatic tags with no tag approval** was the owner's choice. The safe manual version of it (agent pushes the annotated tag only after main CI is green on the merge commit, and only when the manifests carry an untagged version) is written into the policy and `AGENTS.md`, and #138 replaces it with a workflow step.
- **Three issues, not one.** The website archive is a site-repository feature (`winch-site#27`); downgrade safety is Rust fixtures (`#139`); the roll-out needs a real main push (`#138`). Bundling them into one issue would repeat the "one release scope" pattern D-14 retired.

## What went wrong

1. **The automated `AGENTS.md` edit aborted with `AssertionError: 0`.** The anchor sentence wrapped differently than assumed: the file has `…then push the tag once main is\n  green.`, not `…then push the tag once main is green.\n`. Grepped the exact lines and used a direct edit on the wrapped text.
2. **A first draft of the cadence paragraph embedded the planning template placeholder `{{issue:REL-CADENCE-01}}` into `AGENTS.md`.** That syntax is only resolved in `docs/planning/*` templates; in `AGENTS.md` it would have been literal text. Replaced with `#138`.
3. **The `CONTEXT.md` context-file count had drifted.** It still said "42 long-form files (`00`–`41`" although the tree already had 43 files (`00`–`42`) after unit 1. Corrected to 44 files (`00`–`43`) with this record.
4. **The planning manifest is applied selectively for new items.** `02_apply.py` imports the full manifest; re-running its stages over everything would re-process already-created issues. A dedicated `06_cadence_apply.py` validates the full manifest, narrows `ITEMS` to the three new ids and runs only `create`, `fields` and `relations` against the existing ledger (backed up first as `ledger.before-cadence.json`).

## Evidence

- `PLAN.md` decision-log entry of 2026-12-22; `docs/planning/decision-register.md` (D-14 recorded, D-05 superseded); `docs/planning/release-policy.md`; `docs/planning/agent-work-units.md` Delivery block; `CONTEXT.md` snapshot and work log.
- Board readback on 2026-12-22 (`gh project item-list 3`): #138 Ready / P0 / Q0 / order 45 / WP-REL / RUN-37 / verification "Release rehearsal"; #139 Ready / P1 / Q0 / order 40 / WP-OS-04 / RUN-05 / "Integration tests"; winch-site#27 Ready / P1 / Q0 / order 30 / WP-WEB-05 / RUN-26 / "Integration tests"; parents linked to `INIT-A`.
- Baseline: main CI run [51026084757](https://github.com/auxfix/winch/actions/runs/51026084757) on `715b269` — all seven jobs green, including Release rehearsal.
- Local gates on this branch before the PR: `node scripts/check-context.mjs`, `node scripts/test-check-context.mjs` (8/8), `bash scripts/check-brand.sh`, `node scripts/planning-dashboard.mjs --offline --out /tmp/cadence-dashboard.html`.
- CI: the checks on pull request [#140](https://github.com/auxfix/winch/pull/140); run link and results are in the PR description.

## How to work with it

- **Next app unit (#80, `ENG-UPD-01`) is the first patch release.** In its pull request bump all five manifests to **0.1.5** (`package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`) and add `.github/release-notes/v0.1.5.md` containing `<!-- pipelines -->`. After the owner merges and main CI is green on the merge commit, push the annotated tag `v0.1.5` on that commit (until #138 adds the automatic workflow).
- **Do not bump the version for documentation, planning or CI-only units** (#78, #85, #138, #139, this PR). Never reuse a version number.
- **A queue ends with a minor release.** When Q0's required issues are Done with evidence, the last release under the old number line is renamed/retitled to v0.2.0 per `docs/planning/release-policy.md` "Release cadence" and "Transition" — the exact procedure is in #138.
- **Edit planning docs in the workspace templates, not in the repo.** Change `/home/auxfix/code/mii/winch-planning/2026-12-21/templates/*.md`, then run `python3 03_docs.py` to regenerate `docs/planning/`; hand edits to generated files are overwritten.
- **The old milestone names on the board are transitional.** Until #138 lands, Q0 items sit in `v0.1.5 — Reliability and continuity`, Q1 items in `v0.2.0 — Stable desktop foundation`, Q2 items in `v0.3.0 — Architecture and product maturity`; the policy's table gives the mapping. The three new issues (#138, #139, winch-site#27) have no milestone yet and receive theirs in the re-map.
- **Downgrade has one verified leg.** `settings::migrate` already treats a newer `schemaVersion` like current (known keys loaded, unknown preserved); history and queue are #139's work. Until it is Done, the README/site regression note should not claim downgrade safety beyond what is verified.

## Left open

- Owner merge click on [#140](https://github.com/auxfix/winch/pull/140); after the merge, the branch is deleted and the local dashboard regenerated.
- `REL-CADENCE-01` (#138): milestone re-map, REL-015 / REL-020 re-scoping, the automatic tag workflow and the first patch release it produces — Ready on the board, not started.
- `OS-DOWNGRADE-01` (#139): history and queue downgrade fixtures and the recorded rule in the release policy.
- `SITE-VERSIONS-01` ([winch-site#27](https://github.com/auxfix/winch-site/issues/27)): `/versions/` and `/ru/versions/`, home-page links, native Russian copy, tests.
- First patch release under the new cadence: unit 2 (#80) as v0.1.5. Unit 1 (#78) was documentation only and released nothing.
- `PLANNING_TOKEN` is still not added to the site repository, so the public `/planning/` page remains in snapshot tier; its committed snapshot predates the cadence documents and this 93-item programme (it will not show D-14 or #138/#139 until the snapshot is refreshed or the token exists).
