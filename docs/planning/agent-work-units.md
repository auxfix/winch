# Agent work units

A **work unit** is what one implementation-agent session receives: one issue or
a small bundle of issues that share a subsystem, a design decision and a
verification strategy. A bundle is a scheduling convenience, not permission to
close every member when one branch merges.

## Bundle registry

| Bundle | Queue | Purpose | Members | Prerequisites | Expected PRs | Risk | Owner gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `bundle:engine-updater-01` | Q0 | Make engine updates safe | [#80](https://github.com/auxfix/winch/issues/80), [#81](https://github.com/auxfix/winch/issues/81), [#82](https://github.com/auxfix/winch/issues/82), [#84](https://github.com/auxfix/winch/issues/84) (macOS support [#83](https://github.com/auxfix/winch/issues/83) rides along if small) | Current updater behaviour understood (already documented in the issues) | 1–2 backend PRs | High | none |
| `bundle:macos-media-01` | Q0 | Secure the macOS FFmpeg supply | [#78](https://github.com/auxfix/winch/issues/78) → [#79](https://github.com/auxfix/winch/issues/79) (children of #25) | Upstream facts verified | 1 research PR, 1 script PR | Critical | **yes** — source and Intel support statement |
| `bundle:desktop-verification-01` | Q1 | Real desktop evidence | [#87](https://github.com/auxfix/winch/issues/87), [#88](https://github.com/auxfix/winch/issues/88), [#89](https://github.com/auxfix/winch/issues/89) | A candidate installer; hardware | checklists, no code | High | **yes** — hardware and a person |
| `bundle:ci-release-01` | Q2 | Release path that fails safely | [#85](https://github.com/auxfix/winch/issues/85), [#110](https://github.com/auxfix/winch/issues/110) | — | 1–2 PRs | Moderate | none |
| `bundle:site-release-data-01` | Q3–Q4 | Download data and deployment recovery | [winch-site#16](https://github.com/auxfix/winch-site/issues/16), [winch-site#21](https://github.com/auxfix/winch-site/issues/21) | Manifest contract | 2 site PRs | Moderate | none |
| `bundle:docs-onboarding-01` | Q3 | README, guides and contributor entry | [#120](https://github.com/auxfix/winch/issues/120), [winch-site#17](https://github.com/auxfix/winch-site/issues/17) | — | 1 app PR, 1 site PR | Low | none |

Split a bundle when it contains two unrelated high-risk changes, mixes a
pending decision with implementation, needs different approval authorities, or
would create a long-lived integration branch.

## First ten executable units (ranked)

"Ready now" means every dependency is Done or none is required and no owner
decision blocks the first step.

| # | Unit | Issues | Mode | Why here | Prerequisites | Owner involvement |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | macOS FFmpeg facts | [#78](https://github.com/auxfix/winch/issues/78) | research, single run | A dated upstream deadline; the cheapest step that unblocks the decision | none | none |
| 2 | Engine updater integrity | [#80](https://github.com/auxfix/winch/issues/80) | implementation, single run | P0 data-integrity risk; small, pure and testable | none | none |
| 3 | Engine updater timeouts | [#81](https://github.com/auxfix/winch/issues/81) | implementation, single run (may share a PR with unit 2) | P0; same file and test surface | none | none |
| 4 | Updater single-flight and recovery | [#82](https://github.com/auxfix/winch/issues/82) | implementation, single run | P1; same subsystem | units 2–3 merged preferred | none |
| 5 | macOS updater support | [#83](https://github.com/auxfix/winch/issues/83) | implementation, single run | Observed defect on a supported platform | none | none |
| 6 | Tag-run re-queue fix | [#85](https://github.com/auxfix/winch/issues/85) | implementation, single run | Removes a manual release step before the next tag | none | none |
| 7 | CI pipeline reference | [#107](https://github.com/auxfix/winch/issues/107) | documentation, single run | Independent of code; unblocks CI follow-ups | none | none |
| 8 | macOS FFmpeg decision and implementation | [#79](https://github.com/auxfix/winch/issues/79) | decision then implementation | The only dated continuity risk | unit 1 | **yes** — D-01 |
| 9 | Upgrade and recovery fixtures | [#90](https://github.com/auxfix/winch/issues/90), [#93](https://github.com/auxfix/winch/issues/93) | implementation, one or two runs | Highest-value data-integrity evidence; agent can do it on Linux | none | none |
| 10 | Updater regression matrix | [#84](https://github.com/auxfix/winch/issues/84) | implementation, single run | Locks in units 2–4 | units 2–4 | none |

Units 1–7 and 9 are **ready now**. Unit 8 is ready after unit 1 and needs the
owner's decision. Human-assisted and blocked until hardware exists:
[#87](https://github.com/auxfix/winch/issues/87), [#88](https://github.com/auxfix/winch/issues/88), [#89](https://github.com/auxfix/winch/issues/89). External
dependency: [#18](https://github.com/auxfix/winch/issues/18) (certificates), [#130](https://github.com/auxfix/winch/issues/130) (owner
approval to contact upstream).

## Ready-to-use prompts

### Single issue

```text
# Winch — execute one approved GitHub issue
Repository: https://github.com/auxfix/winch (or https://github.com/auxfix/winch-site)
Issue: <issue URL>
Project: https://github.com/users/auxfix/projects/3/

You are implementing one existing, approved issue in the Winch project.
Do not redesign the roadmap or expand the issue into unrelated work.

Before implementation
1. Read the issue, its acceptance criteria, dependencies and linked decisions.
2. Read AGENTS.md and the relevant sections of CONTEXT.md and docs/planning/.
3. Check the branch, repository state and the protected-branch policy (never push to main).
4. Confirm the issue is still applicable to current main; record any discrepancy on the issue.
5. Locate the smallest relevant code and test surface.

Implementation
- Preserve working behaviour outside the approved scope; add regression evidence.
- Keep user-visible text in English and Russian (src/strings.ts and src/i18n.tsx).
- Preserve privacy, accessibility and licensing boundaries; no new services or dependencies without approval.
- Do not close nearby issues; do not publish a release.

Verification
1. Run the issue-specific verification and the repository gates
   (unset ARGV0 first on the dev machine).
2. Record actual commands and results; distinguish automated from manual; state what you could not verify.

Delivery
- Focused branch, reviewable commits, pull request referencing the issue with evidence per criterion.
- Update the project status truthfully as the work moves: In Progress when implementation starts, Review when the pull request is open, Verification/Done only when the evidence is recorded and the pull request is merged. Respect owner-controlled merging — never push to main.
- If the unit changes `src/` or `src-tauri/`, it is a release unit: in the same pull request bump all five version manifests to the next patch version and add `.github/release-notes/vX.Y.Z.md` with the `<!-- pipelines -->` marker (docs/planning/release-policy.md). The `Auto tag` job tags the merge commit and dispatches the tag run once main CI is green; research, documentation and CI-only units release nothing.
- After the merge, regenerate the local planning dashboard (`unset ARGV0; node scripts/planning-dashboard.mjs`) so the next unit starts from the current board. The published page follows the board on the next site deploy.
```

### Combined unit

```text
# Winch — execute an approved combined implementation unit
Unit: <bundle id, e.g. bundle:engine-updater-01>
Project: https://github.com/users/auxfix/projects/3/
Included issues: <issue URLs>

The listed issues are suitable for one coordinated agent run and remain
independently reviewable. Read each issue in full, confirm dependencies and
owner decisions are satisfied, identify overlapping files, and keep commits
logically separable. Maintain a separate acceptance checklist per issue; open
one coherent PR per repository; never mark an issue complete unless its own
criteria pass. Record deferred or blocked components separately.
```

### Investigation / decision

```text
# Winch — execute a bounded investigation
Issue: <issue URL>
This is research, not implementation. Establish the problem, the current
behaviour, the constraints, the cost of doing nothing, at least two
alternatives (including keeping the current design), a recommendation with
evidence, migration and testing implications, and remaining owner decisions.
Record findings where the issue says. Do not introduce a production dependency
or perform a refactor to prove a point.
```

### Verification only

```text
# Winch — verify an existing implementation
Issue: <issue URL> · Build: <version/commit/artifact> · Platform: <OS and arch>
Confirm the artefact identity, record the environment, execute the acceptance
scenarios with authorised test material, and record pass/fail/blocked/not
applicable for each. Keep personal data, credentials and private URLs out of
evidence. Do not repair unrelated defects during verification; file them.
An installer that exists is not a working installation.
```
