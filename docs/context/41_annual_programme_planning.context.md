# 41 — Annual programme planning: GitHub backlog, fields, milestones, views and handoff docs

| | |
| --- | --- |
| Iteration | 41 |
| Branch | `docs/annual-programme-2027` (planning documentation only), merged by the owner as `b54605e`; follow-up `planning-dashboard-site` merged as `cd21dbf` (rebased `3e9fb0b`, `d408ced`, `cd21dbf`), branch deleted |
| Pull request | [#134](https://github.com/auxfix/winch/pull/134) merged 2026-12-21T22:28Z; follow-up [#135](https://github.com/auxfix/winch/pull/135) merged 2026-12-21T23:25Z as `cd21dbf` |
| Site publication | `auxfix/winch-site` PR #23 (`c525d8a`), #24 (`fecc8ff`) and guard #26 (`a1dc2eb`) merged; page at https://auxfix.github.io/winch-site/planning/ — live snapshot-tier page since Deploy 50924923190 (HTTP 200, mode `snapshot`) |
| Request | the owner, 2026-12-21: for `ASSIGNMENT-v0.2.0.md` — "1) read 2) analyse 3) implement 4) report when done" |
| Baseline | app `82a5d0e` (v0.1.4 code = `5688236`; the owner's commit adds the assignment), site `82d2324`, project board #3 |
| Tests | unchanged planning-only iteration: cargo **289**, vitest **175**, site **42** |

## Request and goal

`ASSIGNMENT-v0.2.0.md` is a planning and project-organisation mandate: inspect
both repositories, reconcile the existing issues, and turn a twelve-month
programme into an operational GitHub project — labels, fields, statuses,
milestones, views, detailed issues, dependencies and agent work units — plus
planning documentation. It explicitly forbids implementing product features,
changing CI or publishing. "Implement" here therefore meant executing that
planning assignment end to end.

## What was built

**Project #3** (renamed "Winch — Engineering, Releases & Growth", description set):
- Status workflow of 11 states: Inbox, Discovery, Backlog, Ready, In Progress,
  Review, Verification, Blocked, Done, Deferred, Excluded (`Todo` → Inbox and
  `Testing` → Verification were renames, so no item lost its state).
- 9 custom fields: Priority, Queue, Order, Work Package, Run Group, Size, Risk,
  Decision Required, Verification.
- 12 saved views: 01 · Workbench, 02 · Next Agent Run, 03 · Annual Roadmap, 04 · First Queue, 05 · Release Train, 06 · Dependencies & Blockers, 07 · Verification Lab, 12 · Website & Documentation, 13 · Owner Decisions, 14 · Deferred & Excluded, 15 · Completed, 16 · All Items — Administration.
- Milestones v0.1.5 (Reliability and continuity), v0.2.0 (Stable desktop
  foundation), v0.3.0 (Architecture and product maturity).

**Backlog.** 72 new issues (62 in the app repository, 10 in the website repository) and 18
existing issues reconciled without rewriting them (6 enriched with a maintainer planning comment, 12 retained, 4
closed items moved from Testing to Done). Eighteen later-horizon Ready issues
were then brought to the assignment's 16/20 quality bar (`manifest_enrich.py`):
a current state verified against both repositories on 2026-12-22, a stated
motivation, explicit non-goals and a second acceptance criterion, each body
stamped with the commit it was checked at. Every planned issue carries a stable
`<!-- winch-work-id: ID -->`. Planned distribution: Discovery 11 · Backlog 19 · Ready 41 · Blocked 6 · Done 4 · Deferred 7 · Excluded 2; by
queue: Q0 12 · Q1 13 · Q2 19 · Q3 19 · Q4 9 · Q5 3 · Q6 2 · Backlog 12 · Conditional 1. Board after the run: Discovery 11 · Backlog 19 · Ready 41 · Blocked 6 · Done 22 · Deferred 7 · Excluded 2 — the 18
extra Done items are the closed history from before the plan.

**Relationships.** Six initiatives (INIT-A…F) as parent issues with native
sub-issues (71 links), and native "blocked by" links for prerequisites (21
links); bundles
`bundle:engine-updater-01`, `bundle:macos-media-01`,
`bundle:desktop-verification-01`, `bundle:ci-release-01`,
`bundle:site-release-data-01`, `bundle:docs-onboarding-01` label issues that
one agent session may execute together.

**Labels.** One taxonomy in both repositories (work type, area, platform,
operational needs/scope/risk/agent, bundles); only labels in use were created
(97 app, 32 site including the preserved legacy labels).

**Documentation** in `docs/planning/`: README (index), annual-programme,
execution-queues, project-board, agent-work-units, release-policy,
decision-register, risk-register, verification-summary, and the generated
inventory (md/json/csv).

**Master dashboard** (the owner's request the same evening: "a well
formatted source of truth with all tasks, visually, a master entry point to
spin tasks for an LLM"). `scripts/planning-dashboard.mjs` plus
`scripts/planning-dashboard/` (`app.js`, `style.css`) write ONE self-contained
page, `docs/planning/dashboard.html` — generated and gitignored, never
committed, because a stale dashboard is worse than none. It joins the
committed plan (`inventory.json`, the registers, the prompt templates) with
live GitHub state read through `gh` (issues of both repositories, the
Status/Priority/Queue/… field values of every project item, milestones, the
latest release, the remaining API budget) and renders: KPI cards, a stacked
status bar, "Start here" — the ten ranked units with live state and a
**Copy prompt** button per unit and per Ready issue — queue, initiative and
release progress, a status board, a filterable table of all items, the
owner decisions and risks, and a hygiene section (unplanned open issues,
items off the board, board-vs-plan drift, closed-but-not-Done). Without
GitHub (`--offline`, no sign-in or rate limit) it still renders from the
plan and says so in its badge. Verified with headless Chrome screenshots in
offline and live mode. The owner then asked for a site "which reflects
current state of development", so the landing site publishes the same page
at `https://auxfix.github.io/winch-site/planning/` on every deploy (about
hourly): its reusable `planning-page.yml` workflow checks out this
repository's `main` (scripts and `docs/planning` only), runs the generator
with `--site --fallback --report` in its own job with only a read-only
`PLANNING_TOKEN`, and ships the page as an artifact — three labelled tiers:
live board data, the site's committed snapshot, the plan's planned values.
For the deployed variant the palette was re-tuned to WCAG AA (every text
colour at least 4.5:1; the site's pa11y gate audits the page, 9/9 URLs, 0
errors) and the decision register, risk register and hygiene panel are left
out of the public page.

**Tooling** (kept outside the repositories in
`/home/auxfix/code/mii/winch-planning/2026-12-21/`): baseline snapshot,
`manifest_*.py` (the machine-readable plan), `01_configure.py`, `02_apply.py`
(idempotent, ledger-driven), `manifest_enrich.py`, `03_docs.py`,
`05_validate.py`, `metrics.json`.

## Why it is built this way

One project stays the operational source of truth; documents only navigate.
Stable work ids plus a ledger make every mutation resumable and idempotent, so
a failed batch never duplicates issues. First-queue issues are written as full
mini-assignments (verified state, scope, non-goals, acceptance criteria,
verification matrix, context); later-horizon issues are compact on purpose —
over-specifying a year ahead would be false precision. The assignment's two
overlapping taxonomies were reconciled into one (recorded in
`docs/planning/decision-register.md`).

## What went wrong

1. **First run died on a broken pipe.** Piping the apply script through
   `head -n 5` sent SIGPIPE after issue creation; stages after creation did not
   run. The rerun resolved every existing issue from the ledger and completed
   the rest without duplicates.
2. **GitHub CLI gaps.** `gh project field-create` offers no option flag and
   saved views cannot be created through the CLI; both were done through
   GraphQL (`updateProjectV2Field`, `createProjectV2View`). GraphQL variables
   must be passed with `--input`; single-select colours are limited to eight
   names; the item list returns `repository` as a string.
3. **Baseline drift.** The assignment was committed by the owner as `82a5d0e`
   after the planning baseline `5688236` was taken; issue bodies cite
   `5688236` for code facts (identical application code).
4. **Validation exceptions.** #25 and #26 are marked Ready without their own
   acceptance criteria: they are controlling/planning issues whose criteria
   live in their children and in `docs/planning/`.
5. **GraphQL budget exhausted.** Listing project items and editing issues
   through `gh project`/`gh issue` (GraphQL) for every issue spent the
   5,000-points-per-hour limit mid-run. The remaining stages waited for the
   reset; issue reads/writes/comments/labels moved to REST, project items
   are fetched once per stage, and `planlib.gh` serialises calls with
   back-off.
6. **GitHub changed the Projects API under the script.** The first field
   run failed for every item ("Argument 'value' … is required"):
   `updateProjectV2ItemFieldValue` now takes one `value: { … }` object and
   the `ProjectV2NumberField`/`ProjectV2TextField` fragment types are gone
   (read a field's name through `ProjectV2FieldCommon`), and
   `createProjectV2View` no longer accepts `filter` (it is set with
   `updateProjectV2View` right after creating). Found by introspecting the
   schema, fixed, and tried on one item before the rerun.
7. **`gh api -f` turns a GET into a POST.** Listing an issue's comments with
   `-f per_page=100` tried to create a comment (HTTP 422 "body wasn't
   supplied"). Every listing now passes `-X GET`.
8. **A transient HTTP 503 stopped the relations stage half-way.** The wrapper
   retried rate limits but not server errors. It now retries transient
   answers, the stage records every link and treats "already linked" as a
   success, so a rerun only repeats what is missing.
9. **The structural score put 18 Ready issues under the bar** (14–15 of 20):
   the later-horizon issues had no verified state, no motivation and no
   non-goals. Each fact in the enrichment was checked in the repositories
   first (no coverage, performance or end-to-end tooling; no onboarding text;
   no contributor or security document; no site security headers; no media
   fixtures), then the 18 bodies were rewritten and re-scored: minimum 16,
   first queue 20.
10. **The first generator reached `main` before its follow-up.** The owner
    merged #134 at 22:28Z, thirteen minutes before the follow-up commit
    (data tiers, `--site`, WCAG palette) was pushed to the branch. The site's
    workflow then ran the first generator from `main`: it ignored the
    unknown `--site`/`--fallback` flags, produced the local-mode page with
    planned values and the old palette, and the site's accessibility gate
    rejected it (256 contrast errors) — the gate was right. The follow-up
    went to a new branch rebased on `main` (#135), and the site workflow
    treats a generator that writes no `--report` file as unavailable
    (placeholder). The site's own PR (#24) was merged at 22:43Z as well,
    before that guard reached it: the site's deploy published the
    old-variant page at `/planning/` and its CI run on `main` went red
    (50917424819). The guard became site PR #26 and the owner merged it at
    23:10Z as `a1dc2eb`. Site CI on `main` is green (50922215581) and
    publishes the placeholder while app `main` still has the first
    generator. The real generator from #135 was verified on a runner through
    a throwaway site PR #25 that pointed the workflow at
    `planning-dashboard-site`: run 50922732828 green — report mode `snapshot`
    (90 planned items, 90 statuses read from the board, 10 ranked units) and
    every gate passed on the generated page (link check, HTML validation,
    pa11y on 9/9 URLs including `/planning/`, Lighthouse). PR #25 was closed
    and its branch deleted. Re-running the failed deploy job with `--failed`
    failed again with `Multiple artifacts named "github-pages"` because the
    job re-uploads the `github-pages` artifact; a fresh `workflow_dispatch`
    Deploy (50922996140) succeeded and put the placeholder live at
    `/planning/`. PR #135 was merged by the owner at 23:25Z as `cd21dbf`
    (rebased commits `3e9fb0b`, `d408ced`, `cd21dbf`; branch deleted),
    and the next Deploy (50924923190, dispatched on `main`) published the
    real snapshot-tier page at `/planning/`.


## Evidence

- Project: https://github.com/users/auxfix/projects/3/ ; application issues
  #72–#133; website issues
  #13, #14, #15, #16, #17, #18, #19, #20, #21, #22.
- Machine-checkable metrics (`metrics.json`): duplicate work ids
  0; field mismatches 0
  (none); implementation issues
  without acceptance criteria 0; Ready issues with unresolved dependencies
  0; excluded features scheduled 0; deferred items in an execution queue
  0; circular dependencies 0 (manifest validation); Ready issues scoring below 16/20 on the structural rubric:
  none; unrendered doc tokens none.
- Scoring method for the quality bar: automatic and structural, over all 39
  new Ready issues (ten rubric categories mapped to manifest fields) — not a
  manual review of every issue. Result: minimum 16/20,
  first-queue Ready issues [20].
- `node scripts/check-context.mjs` and the other gates were run on this branch
  before the PR was opened (see the PR).
- Site publication: `auxfix/winch-site` PR #23 `c525d8a` (README pointer),
  PR #24 `fecc8ff` (`/planning/` page and reusable `planning-page.yml`), PR
  #26 `a1dc2eb` (guard: a generator without `--report` is unavailable).
  Site main CI 50922215581 green; Deploy dispatch 50922996140 success — the
  live address returned HTTP 200 with the placeholder page (correct until
  #135 is on app `main`). Test PR #25 run 50922732828 green: planning job
  report mode `snapshot`, 90 planned items, 90 statuses, 10 ranked units;
  gates passed on the real page including pa11y 9/9 URLs; PR #25 closed and
  branch deleted.
- App PR #135 merged by the owner at 23:25Z as `cd21dbf` (rebased
  `3e9fb0b`, `d408ced`, `cd21dbf`); branch `planning-dashboard-site` deleted
  locally and remotely; `main` CI run 50923816941: Frontend, Rust, Linux and
  Windows bundle green, macOS bundle cancelled by runner capacity on attempt
  1 — `macos-requeue.yml` re-queued it automatically (attempt 2).
- Site Deploy 50924923190 (`workflow_dispatch` on site `main` after the
  merge) success: the planning job built the site-variant page from the
  committed snapshot and the deploy published it. Live
  https://auxfix.github.io/winch-site/planning/ returns HTTP 200 (145449
  bytes), title "Winch — development status", data tier `snapshot`, no
  placeholder. The follow-up docs commit also tightened the delivery prompt
  in `docs/planning/agent-work-units.md` (status sequence, regenerate the
  dashboard) and added "Keeping it current" to `docs/planning/README.md`.
- Not verified at the time of writing: the live tier on a runner (it needs
  the owner's `PLANNING_TOKEN` secret).

## How to work with it

- **Start from the dashboard.** `unset ARGV0; node scripts/planning-dashboard.mjs`
  regenerates `docs/planning/dashboard.html`; open it in a browser. The
  "Start here" section lists the ranked units with their live state and a
  Copy-prompt button; the hygiene section shows what does not add up.
  `--offline` renders from the plan alone, `--open` also opens it in the
  browser. Regenerate it whenever an issue moves — nothing is stored in the
  page. The published copy needs no action: the site rebuilds it on every
  deploy (live board data appears once the site repository has the
  `PLANNING_TOKEN` secret; until then it shows the committed snapshot).
  `docs/planning/README.md` ("Keeping it current") and the delivery prompt
  in `agent-work-units.md` say what to update as work moves: the board
  status/evidence on every issue, the plan files only on re-planning.
  `--json` writes the data snapshot the site keeps as its fallback.
  A change to the generator must keep `--site`, `--fallback`, `--from`,
  `--json` and `--report` working: the site's `planning-page.yml` calls
  exactly those.
- Pick work in the **02 · Next Agent Run** view or from
  `docs/planning/agent-work-units.md`; prompts are in the same file.
- To add planned work later: give the issue a unique
  `<!-- winch-work-id: ID -->`, set Priority, Queue, Order, Size, Risk,
  Decision Required and Verification, link its parent and blockers, and add it
  to `docs/planning/inventory.json` only through the planning tooling.
- Re-running `02_apply.py` is safe: it resolves ids before creating anything.
- Quarterly: reconcile the board against the repositories, re-score Ready
  items, and update `annual-programme.md` and the risk register.

## Left open

- For live board data on the published page the owner adds a classic token
  with only `read:project` as the site repository's `PLANNING_TOKEN` secret
  (agents never create secrets); until then `/planning/` shows the committed
  snapshot (`auxfix/winch-site` `data/planning-snapshot.json`), refreshed
  with `--json` and a site commit when the public page must follow the board.
  Verified on a runner: the snapshot tier through site PR #25 (50922732828)
  and the real Deploy on `main` after #135 (50924923190), the
  guard/placeholder path (50922215581). Not verified: the live tier with a
  real `PLANNING_TOKEN`.
- Owner decisions D-01…D-13 in `docs/planning/decision-register.md`; D-01
  (macOS FFmpeg supply) matters in January 2027.

- View order on the board (cosmetic, once by hand): the API cannot reorder
  views, and `01 · Workbench` and `03 · Annual Roadmap` were created last, so
  they sit at the end of the view list.
- The planning tooling and its ledger live outside the repositories
  (`/home/auxfix/code/mii/winch-planning/2026-12-21/`);
  `docs/planning/inventory.json` is the copy that travels with the code.
- Hardware and a person for Windows/macOS/Linux desktop acceptance.
- Existing backlog carried over: updater hardening (now Q0 issues), Intel
  macOS ffmpeg source (Q0), Node 24 action majors (Q2), `refs/original/`
  cleanup (Q2, owner decision).
