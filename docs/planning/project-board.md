# Project board — fields, statuses, labels and views

Project: https://github.com/users/auxfix/projects/3/ — "Winch — Engineering, Releases & Growth", covering `auxfix/winch` and `auxfix/winch-site`.

This file documents the operating model. It was established by the 2026-12-21
planning run and is authoritative until a later decision record changes it.

## Statuses

Status describes what is happening to the work, not how urgently it is wanted.

| Status | Meaning | Enter when | Leave when |
| --- | --- | --- | --- |
| Inbox | New, untriaged information | A new report or idea arrives | Categorised and assessed |
| Discovery | Investigation or decision required | The problem is not understood enough to specify | Recommendation and evidence recorded |
| Backlog | Valid future work | Scope is understood but not scheduled | Prioritised with dependencies established |
| Ready | Independently executable | Definition of Ready satisfied | Implementation starts |
| In Progress | Active execution | An agent or human has claimed the work | Reviewable change exists |
| Review | Awaiting review or owner merge | A pull request is open | Approved or returned |
| Verification | Implementation awaiting evidence | Changes are available | Acceptance criteria demonstrated |
| Blocked | Cannot progress for a defined reason | Explicit blocker identified | Blocker resolved |
| Done | Accepted completed work | Definition of Done satisfied | Only on a regression |
| Deferred | Deliberately postponed | Not approved or scheduled | Reconsideration trigger fires |
| Excluded | Permanent scope boundary | Documented owner decision | Only the owner changes it |

Rules: Backlog is not Ready. Discovery is not implementation approval. A merged
PR does not prove desktop or release verification. A Blocked item names its
blocker and the next review condition. A Deferred item names its trigger.

The previous options `Todo` and `Testing` were renamed to `Inbox` and
`Verification`; no item lost its status.

## Fields

| Field | Type | Use |
| --- | --- | --- |
| Status | single select | Workflow state above |
| Priority | single select | `P0` release-blocking integrity, data loss or imminent dependency failure · `P1` high-value reliability, verification or user impact · `P2` planned improvement · `P3` useful enhancement or experiment · `P4` long-term or speculative |
| Queue | single select | Execution wave `Q0`–`Q6`, or `Backlog` (unscheduled) / `Conditional` (needs an external event) |
| Order | number | Order inside a queue, spaced by ten |
| Work Package | text | Initiative work-package id from the annual programme (e.g. `WP-ENG-02`) |
| Run Group | text | Agent-run family (e.g. `RUN-01`); issues sharing a run family may be executed together |
| Size | single select | `XS` `S` `M` `L` `XL` — complexity, not time |
| Risk | single select | `Low` `Moderate` `High` `Critical` |
| Decision Required | single select | `None` `Owner` `Budget` `External` `Legal` |
| Verification | single select | The most demanding evidence level required |
| Milestone, Labels, Repository, Assignees, Linked pull requests, Parent issue | native | GitHub's own fields |

Programme stage, confidence and target period are carried by labels, the
queue and the milestone rather than by extra fields; the assignment's longer
field list was reduced on purpose (assignment §45.3, "avoid excessive custom
fields").

## Labels

Both repositories use one taxonomy. Only labels that at least one issue uses exist.

- **Work type:** `type:bug` `type:regression` `type:stability` `type:refactor` `type:architecture` `type:test` `type:security` `type:performance` `type:feature` `type:ux` `type:documentation` `type:infrastructure` `type:release` `type:research` `type:decision` `type:marketing` `type:community` `type:maintenance` `type:epic` `type:ci`
- **Area:** `area:engine` `area:updater` `area:queue` `area:history` `area:metadata` `area:filesystem` `area:settings` `area:persistence` `area:network` `area:diagnostics` `area:errors` `area:authentication` `area:proxy` `area:privacy` `area:accessibility` `area:i18n` `area:design-system` `area:testing` `area:ci` `area:packaging` `area:dependencies` `area:release` `area:website` `area:seo` `area:documentation` `area:legal` `area:community` `area:upstream` `area:branding` `area:project-management` `area:architecture` `area:react` `area:tauri`
- **Platform:** `platform:linux` `platform:windows` `platform:macos` `platform:cross-platform` `platform:web`
- **Operational:** `needs:owner-decision` `needs:budget` `needs:hardware` `needs:manual-verification` `needs:external-confirmation` `needs:product-evidence` `needs:architecture-review` `needs:legal-review` `needs:release-evidence` · `scope:deferred` `scope:excluded` · `risk:data-integrity` `risk:compatibility` `risk:supply-chain` `risk:breaking-change` · `agent:ready` `agent:research-only` `agent:human-required` `agent:combine` `agent:isolated`
- **Bundles:** `bundle:engine-updater-01` `bundle:macos-media-01` `bundle:desktop-verification-01` `bundle:ci-release-01` `bundle:site-release-data-01` `bundle:docs-onboarding-01`
- **Legacy, preserved:** `bug` `enhancement` `documentation` `accessibility` `question` `good first issue` `help wanted` `P1` `manual-test` `linux` `windows` `macos` `ui` `queue` `history` `preview` `downloader` `settings` (old issues keep them; new work uses the taxonomy above).

A normal issue carries one type, one or two areas, its platform scope and
only justified operational labels.

## Views

| View | Layout | Shows |
| --- | --- | --- |
| 01 · Workbench | Board | Active work: everything open except Done, Excluded, Deferred and Backlog |
| 02 · Next Agent Run | Table | `Ready` items — pick the next unit here |
| 03 · Annual Roadmap | Roadmap | Open work by period |
| 04 · First Queue | Table | Queue `Q0` |
| 05 · Release Train | Table | Release-tracking and committed work |
| 06 · Dependencies & Blockers | Table | `Blocked` items |
| 07 · Verification Lab | Board | `Verification` items |
| 12 · Website & Documentation | Table | Website-repository work |
| 13 · Owner Decisions | Table | Items needing an owner or budget decision |
| 14 · Deferred & Excluded | Table | Scope boundaries |
| 15 · Completed | Table | Done history |
| 16 · All Items — Administration | Table | Everything, all fields |

Views whose filter GitHub rejects are listed as manual operations in the
planning report; see the ledger in the planning workspace.

## Work-in-progress limits (operating rules)

| Stage | Limit |
| --- | --- |
| Active implementation packages | 2 |
| Shared-core architecture packages | 1 |
| Review | 3 |
| Verification | 4 |
| Active discovery packages | 2 |
| Release trains | 1 |

## Built-in project workflows in use

Auto-add to project, auto-add sub-issues, item closed → Done, auto-close issue
on merged PR, PR linked/merged → surface review. They never mark work Done
without a closed issue, and a closed issue is only Done when its acceptance
evidence is linked.

## Stable identifiers

Every planned issue carries `<!-- winch-work-id: ID -->` in its body or in its
maintainer planning comment. The id never changes when a title changes, and a
re-run of the planning tooling resolves ids before creating anything.
