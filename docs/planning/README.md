# Winch — development planning index

Last reconciled: 2026-12-22 (UTC)
Application baseline: v0.1.4, `auxfix/winch` at `82a5d0e` (application code identical to `5688236`; `82a5d0e` adds the source assignment)
Website baseline: `auxfix/winch-site` at `82d2324`
GitHub project: https://github.com/users/auxfix/projects/3/
Source assignment: [`ASSIGNMENT-v0.2.0.md`](../../ASSIGNMENT-v0.2.0.md)

This folder is the navigation layer for the annual programme. The GitHub
project is the operational source of truth for **what is being worked on**;
these files explain **how the programme is organised** and do not duplicate
the live backlog by hand.

## Master dashboard — the visual entry point

`docs/planning/dashboard.html` shows every task with its live status: what
is ready to hand to an agent (with a copy-ready prompt), what waits on the
owner, progress per queue, initiative and release, and what does not add up
between the plan and the board. It is **generated and gitignored** — never
committed, because a stale dashboard is worse than none. Regenerate, then
open it in a browser:

```bash
unset ARGV0; node scripts/planning-dashboard.mjs      # add --offline when GitHub is unreachable
unset ARGV0; node scripts/planning-dashboard.mjs --open   # regenerate and open it in the browser
```

The local file is the entry point for agent sessions on this machine: GitHub
shows an `.html` file as source, and a committed copy would be stale within
a day. The landing site also publishes the same page at
<https://auxfix.github.io/winch-site/planning/>, rebuilt on every deploy
(about hourly): live board data when the site repository has the
`PLANNING_TOKEN` secret, otherwise from the snapshot committed there. A
generator that fails — or one too old to write its `--report` file — yields a
small placeholder instead of breaking the site deploy. The
site runs this repository's `scripts/planning-dashboard.mjs --site`, so keep
that mode working (record: `auxfix/winch-site` `docs/decisions.md`, item 12).

The page only reflects the issue and the board. When something on it is
wrong, fix the issue or the board and regenerate.

### Keeping it current

The dashboard is never edited by hand — it is derived from two sources, and
those are what you keep up to date:

- **The project board** (source of truth for state): move the issue's Status
  as work progresses (In Progress → Review → Verification → Done), link the
  pull request, record evidence on the issue, and close it when the
  acceptance criteria are met. Change Priority, Queue, Order, parent or
  blocker links only when re-planning. The built-in project workflows also
  move a closed issue to Done and surface linked or merged pull requests.
- **These files** (source of truth for the plan): edit the queue narrative,
  work units and prompts, decision register or risk register only when the
  plan itself changes — for example when a new issue is added or the order
  of the queues is revised.

Then regenerate: the local page reads the board live
(`unset ARGV0; node scripts/planning-dashboard.mjs --open`), and the
published page at `/planning/` rebuilds on the next site deploy — live board
data when `PLANNING_TOKEN` is set on the site repository, otherwise from the
committed `data/planning-snapshot.json` (refresh that snapshot with
`node scripts/planning-dashboard.mjs --json <file>` and a commit in
`auxfix/winch-site` when the public page must follow the board without the
token).

## Start here

- Current project board: https://github.com/users/auxfix/projects/3/
- First execution queue: the **04 · First Queue** view on the board (queue `Q0`)
- Ready work for the next agent run: the **02 · Next Agent Run** view (status `Ready`)
- Owner decisions: the **13 · Owner Decisions** view and [decision-register.md](decision-register.md)
- Agent work units: [agent-work-units.md](agent-work-units.md)
- Verification gaps: [verification-summary.md](verification-summary.md)
- Current roadmap: [annual-programme.md](annual-programme.md) and [execution-queues.md](execution-queues.md)
- How the board works: [project-board.md](project-board.md)
- Release rules and cadence (a patch per app unit, a minor per queue): [release-policy.md](release-policy.md)
- Risks: [risk-register.md](risk-register.md)
- Issue inventory (generated): [inventory.md](inventory.md) · [inventory.json](inventory.json)

## Current engineering priorities

1. **Q0 — continuity (P0):** the macOS FFmpeg source loses Intel release builds in January 2027 ([#78](https://github.com/auxfix/winch/issues/78), [#79](https://github.com/auxfix/winch/issues/79)), and the engine updater has no checksum verification, no timeout and no backend guard ([#80](https://github.com/auxfix/winch/issues/80), [#81](https://github.com/auxfix/winch/issues/81), [#82](https://github.com/auxfix/winch/issues/82)).
2. **Q1 — a foundation with evidence:** real desktop verification ([#87](https://github.com/auxfix/winch/issues/87), [#88](https://github.com/auxfix/winch/issues/88), [#89](https://github.com/auxfix/winch/issues/89)), upgrade and recovery fixtures ([#90](https://github.com/auxfix/winch/issues/90), [#93](https://github.com/auxfix/winch/issues/93)), a privacy reference ([#96](https://github.com/auxfix/winch/issues/96)) and a reporting policy ([#95](https://github.com/auxfix/winch/issues/95)).
3. **Q2 — architecture and CI that a maintainer can reason about:** the inventory first ([#97](https://github.com/auxfix/winch/issues/97), [#107](https://github.com/auxfix/winch/issues/107)), then bounded follow-ups; no behaviour changes hidden inside refactors.

## Important constraints

- **Permanent boundaries:** nothing around DRM (#15); no platform password collection (#16); no telemetry, accounts or Winch-operated server; local-first.
- **Operating rules:** `main` is protected — the owner's merge click is the only way anything lands; every change passes the seven gates in [AGENTS.md](../../AGENTS.md); a task is not done until its context is written.
- **External dependencies with dates:** ffmpeg.martin-riedl.de Intel release builds end January 2027; GitHub-hosted macOS arm64 runners are scarce around 17:00 UTC; Node 20 action runtimes are being retired.
- **Unverified by anyone:** the Windows and macOS windowed apps, signing, and several live download paths (see [verification-summary.md](verification-summary.md)).

## How to start an agent run

1. Open the **02 · Next Agent Run** view; take the lowest `Order` item whose
   `Requires` links are all Done (or take a bundle listed in
   [agent-work-units.md](agent-work-units.md)).
2. Give the agent the issue URL and the prompt template for a single issue or
   a combined unit ([agent-work-units.md](agent-work-units.md#prompts)).
3. The agent reads `AGENTS.md`, the issue and the linked decisions, checks the
   issue against current `main`, implements only the authorised scope, runs the
   gates, opens a PR and records evidence.
4. Move the item `Ready → In Progress → Review → Verification → Done` by hand
   or through the board's built-in workflows; never treat a merged PR as proof
   of a human desktop test.

## How to change the roadmap

Record the decision in [decision-register.md](decision-register.md) (owner
decisions) or as a lightweight ADR under `docs/architecture/decisions/`
(engineering decisions), then update the affected issues' queue, milestone and
dependencies on the board. Queue changes need a reason in the issue; a
deferred item is reconsidered only when its trigger fires.
