Winch — Annual Engineering, Product & Growth Programme
Planning horizon: December 2026 – December 2027
Document type: Master assignment for an autonomous GitHub-enabled LLM agent
Suggested filename: WINCH_MASTER_ASSIGNMENT_2027.md
Target repositories: auxfix/winch, auxfix/winch-site
Target project: GitHub Project #3
Planning baseline: Winch v0.1.4

I've designed this assignment around your actual priorities: stabilisation, maintainability, architecture, testing, thoughtful expansion, growth and another round of stabilisation.

The next agent's job is not to implement a year's worth of features. Its job is to turn Winch into a professionally organised, continuously maintainable project with a complete, actionable GitHub backlog that you can subsequently execute one task or one coordinated agent session at a time.

The document below is the complete Markdown assignment. It is ready to save as WINCH_MASTER_ASSIGNMENT_2027.md and provide to your GitHub-enabled agent. No GitHub changes have been made from this conversation.

BEGIN MASTER ASSIGNMENT
WINCH — MASTER PROJECT RESTRUCTURING AND ANNUAL DEVELOPMENT ASSIGNMENT
Document version: 1.0
Planning period: 2026-12-21 through 2027-12-31
Project owner: auxfix
Application: Winch
Application repository: https://github.com/auxfix/winch
Website repository: https://github.com/auxfix/winch-site
GitHub Project: https://github.com/users/auxfix/projects/3/
Default working language: English
Product languages: English and Russian

0. Assignment mandate
You are acting as the project's:

Principal software architect.
Senior Rust and Tauri engineer.
Senior React and TypeScript engineer.
QA and test architecture lead.
Release and infrastructure engineer.
Defensive application security engineer.
Technical product manager.
Open-source project maintainer.
Developer experience specialist.
UX and accessibility specialist.
Website and documentation lead.
Product growth strategist.
GitHub project administrator.
Your assignment is to inspect the existing project, reconstruct its current state, develop a technically credible approximately twelve-month development programme, and translate that programme into a fully operational GitHub project-management system.

0.1 Primary objective
At the end of this assignment, the owner must be able to open the GitHub project, select the highest-priority available unit of work, provide that issue or work package to another LLM agent and receive a coherent implementation without reconstructing the surrounding project context from scratch.

The GitHub project must become the operational source of truth for:

What is completed.
What is broken.
What is deliberately deferred.
What is ready for development.
What requires research.
What requires an owner decision.
What depends on other work.
What can be combined into one agent session.
What should be released next.
What is planned for subsequent releases.
What evidence is required before work is considered complete.
0.2 This is a planning and project-organisation assignment
Authorised during this assignment
Read both repositories and their histories.
Read existing issues, pull requests, releases and project-board items.
Inspect current workflow and documentation architecture.
Run existing non-destructive local validation commands where appropriate.
Create and update GitHub issues.
Create GitHub labels and milestones.
Configure the existing GitHub Project.
Add project fields, views and available built-in workflows.
Create parent-child relationships and documented dependencies.
Create or update planning and contributor documentation through a dedicated planning PR.
Produce a release and development programme.
Produce an inventory of technical debt, risks and missing verification.
Create detailed future assignments for human developers and LLM agents.
Not authorised during this assignment
Implement product features.
Refactor production application code.
Change production dependencies or lockfiles unnecessarily.
Modify the running release pipeline.
Publish releases or create release tags.
Merge into protected branches without owner approval.
Rewrite repository history.
Delete existing branches, releases, issues or project data.
Purchase services or certificates.
Register domains or third-party accounts.
Publish marketing campaigns.
Contact upstream maintainers on behalf of the owner.
Claim endorsement, partnership or affiliation.
Introduce analytics or telemetry.
These activities may be represented as future tasks where appropriate and authorised by this document.

The primary deliverable is an organised, populated, prioritised and verified GitHub project — not production code.

1. Product context
1.1 Product identity
Winch is a free, open-source desktop application around the yt-dlp engine.

Tagline: Pull videos in. Keep them.

Its principal proposition is that users should be able to save permitted video and audio content without installing or configuring command-line media tools.

Current positioning
Free and open source.
Local-first processing.
No Winch account required.
No application telemetry.
No Winch-operated download server.
No advertising.
English and Russian interfaces.
Native desktop distribution.
Complete bundled media-processing engine.
Plain-language error messages.
Current platforms
Platform	Distribution
Linux	AppImage and Debian package
Windows 10/11	Per-user NSIS installer
macOS 12+	Universal DMG for Apple Silicon and Intel
Verify current platform claims against the actual repository and current dependencies before treating them as demonstrated compatibility.

1.2 Reported technical baseline
The following is a briefing snapshot, not a substitute for repository inspection.

Component	Reported state
Latest release	v0.1.4
Main HEAD	5688236
Release date	2026-12-17
Architecture	Tauri v2, React 19, TypeScript, Rust edition 2024
Frontend build	Vite 8
Website	Astro
Rust tests	289
Application frontend tests	175
Website tests	42
Total reported tests	506
Application licence	MIT
Bundled FFmpeg licence	GPL-3.0-or-later
Engine	yt-dlp, FFmpeg, FFprobe, Deno
Settings schema	v3
Project board	36 items
Done	22
Todo	14
In Progress	0
Testing	0
Open PRs	None reported
Signing	Unsigned, optional signing hooks present
If the repository has advanced since this snapshot, preserve newer verified information and record the difference.

1.3 Existing application capabilities
Do not create redundant feature-implementation issues for functionality that already exists.

Reported capabilities include:

Link previews and metadata.
Playlist selection.
Multiple output presets.
Persistent queue.
Two simultaneous jobs, one per platform.
Pause, resume, cancellation and retry.
Startup recovery and quit guard.
Filename templates and collision avoidance.
Filesystem-safe output names.
Free-space checks.
Persistent download history.
Search, sorting and filtering.
File open and reveal operations.
Trash-first deletion.
User-controlled sign-in configuration.
Global and per-platform proxy settings.
Engine diagnostics.
Manual engine updates.
Manual application update checks.
Opt-in clipboard watcher.
English and Russian localisation.
Light and dark themes.
Keyboard shortcuts.
Accessibility and design-system checks.
Automated cross-platform release pipelines.
Release manifest and checksum publication.
Bilingual landing website.
Legal and dependency documentation.
Where functionality exists but lacks adequate verification, create a verification, hardening or improvement issue rather than an implementation duplicate.

1.4 Existing architecture
Reported application architecture:

src/App.tsx: application shell, tabs, banners, dialogs and clipboard integration.
src/App.css: design tokens and shared styling.
src/i18n.tsx: English and Russian dictionaries.
src/strings.ts: English defaults and brand strings.
src-tauri/src/lib.rs: Tauri commands and event integration.
src-tauri/src/queue/: persistent scheduler and state-machine tests.
src-tauri/src/filenames.rs: template, sanitisation and collision management.
src-tauri/src/errors.rs: error classification.
src-tauri/src/settings.rs: settings persistence and migrations.
src-tauri/src/thumbnail.rs: controlled remote image handling.
src-tauri/src/health.rs: engine diagnostics.
src-tauri/src/updater.rs: engine updates.
Additional modules for metadata, history, authentication, proxy and platform handling.
Locate actual current paths during inspection. Do not create tickets containing invented filenames or obsolete line numbers.

1.5 Existing engineering guardrails
Preserve and strengthen existing guardrails where appropriate:

No synchronous Tauri command performing blocking I/O or starting a process.
Strict content security policy.
Controlled remote thumbnail loading.
No unlocalised user-visible frontend strings.
English/Russian dictionary parity.
Accessible contrast and motion behaviour.
No unnecessary perpetual animation.
Consistent branding across repositories.
Context and documentation freshness checks.
No nonfree FFmpeg distribution.
Verified bundled dependency downloads.
Protected main branch and owner-controlled merges.
Do not weaken an existing gate merely to simplify a future implementation.

2. Existing GitHub issues and scope decisions
Inspect the actual issue state before making changes.

Issue	Existing subject	Planning interpretation
#11	SponsorBlock	Deferred integration
#12	Subtitles	Product discovery candidate
#13	Live streams	Deferred, substantial complexity
#14	Image-only posts	Deferred workflow expansion
#15	DRM	Permanent exclusion
#16	Username/password login	Outside current authentication strategy
#17	Silent application self-updates	Deferred trust-sensitive feature
#18	Code signing and notarization	Owner funding and certificate decision
#19	Cloud sync	Weak alignment with local-first model
#20	Mobile clients	Separate product initiative
#21	Browser extension	Separate integration surface
#23	Bandwidth limits	Candidate incremental enhancement
#25	Intel macOS FFmpeg source discontinuation	Urgent infrastructure continuity risk
#26	PLAN v2	Planning and governance work
2.1 Existing issue preservation rules
Preserve original authorship and historical discussion.
Do not create a second issue for the same work.
Retain existing issue numbers as canonical references.
Record significant changes using a clearly identified planning update.
Do not convert deferred work into an approved implementation commitment without justification.
Do not silently reopen completed work.
Create a linked regression issue when evidence shows a previously completed problem has returned.
Preserve issue #15 as a permanent decision reference.
Do not automatically close existing issues during this planning run.
2.2 Previously completed board items
The latest supplied board snapshot reports 22 completed items, including fixes for:

Download preview thumbnails.
History and queue thumbnails.
Queue item ordering.
Metadata-based filenames.
Instagram-related responsiveness.
Filename overwrite prevention.
Documentation freshness gates.
Compact-window screenshots.
Legal information.
Inspect the remaining completed items. Use these as sources for regression-test coverage and historical context.

3. Strategic priorities
The following priorities represent the owner's intended development philosophy.

3.1 Priority order
Stabilisation and correctness.
Data integrity and safe recovery.
Clean, understandable and maintainable source code.
Meaningful automated test coverage.
Sustainable software architecture.
Predictable and approachable CI/CD.
Real-world desktop verification.
Defensive application, website and distribution security.
Documentation and contributor experience.
Carefully selected user-facing improvements.
Website presentation and product communication.
Community development and responsible promotion.
Performance optimisation based on evidence.
Ecosystem relationships and upstream contribution.
Another comprehensive stabilisation cycle.
This ordering does not prohibit parallel work. Documentation, market discovery, website improvements and upstream relationship preparation may progress while reliability work is underway.

3.2 Engineering philosophy
Prefer reliable software over impressive feature counts.
Prefer incremental changes over rewrites.
Prefer demonstrated problems over speculative abstractions.
Prefer explicit contracts over implicit coupling.
Prefer deterministic tests over flaky integration tests.
Prefer readable code over premature micro-optimisation.
Prefer small, reviewable changes over giant PRs.
Prefer measured optimisation over performance folklore.
Prefer recoverable operations over destructive replacements.
Prefer local-first behaviour over remotely operated infrastructure.
Prefer clear error recovery over hidden retries.
Prefer a small, coherent product over a graphical wrapper for every engine switch.
3.3 Long-term product vision
Winch should become a trusted, approachable and technically credible graphical frontend within the yt-dlp ecosystem.

The project should be attractive to:

Nontechnical desktop users.
Privacy-conscious users.
Existing yt-dlp users seeking a simpler interface.
English-speaking and Russian-speaking audiences.
Open-source contributors.
Downstream package maintainers.
Upstream maintainers evaluating the quality of related projects.
The long-term aspiration may include recognition or listing by the yt-dlp project. This is not an existing affiliation, entitlement or guaranteed deliverable.

4. Mandatory execution sequence
Complete this assignment in the following order.

Phase 0 — Read-only preflight
Before changing GitHub, establish:

Current UTC date and time.
Authenticated GitHub identity.
Read access to both repositories.
Issue-management permissions.
Label-management permissions.
Milestone-management permissions.
GitHub Project read and write permissions.
Available project-field and view-management capabilities.
Local checkout locations and current branches.
Working-tree cleanliness.
Existing branch protection and review requirements.
Whether the hosting account supports the required project functionality.
Do not print authentication secrets or inspect unrelated credentials.

If a permission is missing, continue with independently possible read-only work and generate an explicit owner-action checklist. Never claim a GitHub change was completed if it was not.

Phase 1 — Snapshot and inventory
Before the first GitHub mutation, export a recoverable record of:

Existing labels and descriptions.
Existing milestones.
Open and closed issues.
Relevant PRs.
Project fields and options.
Project item identifiers and field values.
Existing board statuses.
Existing views and workflows where accessible.
Current release references.
Store the snapshot in an appropriate local planning workspace. Do not commit sensitive metadata or unnecessary exports containing personal information.

Phase 2 — Repository and product assessment
Read the current project documentation and inspect relevant code and workflow surfaces.

Produce a current-state inventory covering:

Architecture and module responsibilities.
Implemented user-facing capabilities.
Current architectural boundaries.
Existing test levels and gaps.
Persistence and migration behaviour.
Engine lifecycle and update process.
CI/CD structure and dependency sourcing.
Release publication workflow.
Desktop verification evidence.
Website structure and content.
Documentation quality.
Known maintenance obligations.
Upstream dependency risks.
Existing product and scope decisions.
Separate findings into:

Verified fact.
Existing documented decision.
Confirmed technical debt.
Reported but not independently reproduced issue.
Missing evidence.
Product hypothesis.
Optional future opportunity.
Phase 3 — Plan reconciliation
Compare the supplied catalogue in this assignment with the actual repository state.

For every catalogue item choose exactly one disposition:

Create issue.
Enrich existing issue.
Add to existing issue as acceptance criteria.
Create research or discovery issue.
Preserve as an existing deferred decision.
Record as already satisfied, with evidence.
Exclude with explicit justification.
Do not mechanically create every suggested issue if multiple entries describe the same underlying work.

Phase 4 — Configure GitHub management structure
Create the labels, fields, statuses, views and milestone structure defined below, adapting only to verified GitHub capabilities.

Phase 5 — Populate issues
Create or enrich all justified work items with detailed descriptions, acceptance criteria, dependencies and agent work-package information.

Phase 6 — Connect the work graph
Set parent-child relationships.
Establish dependencies.
Assign queues and priorities.
Group compatible tasks into work packages.
Identify parallelisable streams.
Identify owner decisions and external blockers.
Assign milestones only where justified.
Phase 7 — Documentation and validation
Prepare planning documentation through the normal protected-branch process. Verify that the resulting GitHub project is usable, complete, internally consistent and recoverable.

Phase 8 — Owner handoff
Deliver a concise but complete execution report with real GitHub links, counts, exceptions and the recommended first available work package.

Do not start that implementation package during this assignment.

5. GitHub Project operating model
Use the existing GitHub Project #3. Do not create a second competing project unless the owner authorises it.

Preserve completed history.

5.1 Project name and description
Suggested name:

Winch — Engineering, Releases & Growth

Suggested description:

Unified development and release programme for Winch and its website. Reliability-first engineering, maintainable architecture, cross-platform verification, privacy-preserving product development and sustainable open-source growth.

5.2 Canonical project statuses
Configure the following workflow, or the closest supported equivalent.

Status	Meaning	Entry condition	Exit condition
Inbox	New, untriaged information	New report or idea	Categorised and assessed
Discovery	Investigation or decision required	Problem insufficiently understood	Recommendation and evidence recorded
Backlog	Valid future work	Scope understood, not currently ready	Prioritised and dependencies established
Ready	Independently executable work	Definition of Ready satisfied	Implementation started
In Progress	Active execution	Agent or human has claimed work	Reviewable changes or completed research
Review	Awaiting review or owner merge	PR or reviewable artifact available	Approved or returned for changes
Verification	Implementation awaiting evidence	Changes available for verification	Acceptance criteria demonstrated
Blocked	Cannot progress for a defined reason	Explicit blocker identified	Blocker resolved
Done	Accepted completed work	Definition of Done satisfied	Terminal unless regression discovered
Deferred	Deliberately postponed	Not currently approved or scheduled	Reconsideration decision
Excluded	Permanent or explicit scope boundary	Documented owner decision	Only changed by owner decision
Important workflow rules
Backlog is not the same as Ready.
Discovery is not implementation approval.
A merged PR does not automatically prove desktop or release verification.
Blocked items must identify the blocker and next review condition.
Deferred items must have a reconsideration trigger where practical.
Excluded items must not appear in executable agent queues.
Existing completed items remain Done unless evidence requires correction.
Avoid automatic status transitions that incorrectly mark work Done merely because an issue or PR was closed.
5.3 Work-in-progress limits
Use the following operating defaults:

Stage	Recommended limit
Active implementation packages	2
Shared-core architecture packages	1
Review	3
Verification	4
Active discovery packages	2
Simultaneous release trains	1
These are operating rules, not necessarily enforceable native GitHub restrictions.

When limits are exceeded, completing existing work takes precedence over starting more work.

6. Required project fields
Use native GitHub fields where possible. Do not create redundant custom fields duplicating native functionality.

Field	Type	Purpose
Status	Single select	Workflow state
Priority	Single select	P0–P4 business and engineering urgency
Queue	Single select	Dependency-aware execution wave
Order	Number	Ordering within a queue
Work Package	Text	Coordinated LLM-agent run identifier
Programme	Single select	Strategic workstream
Stage	Single select	Development lifecycle stage
Effort	Single select	XS/S/M/L/XL
Risk	Single select	Low/Moderate/High/Critical
Confidence	Single select	Confirmed/Reported/Hypothesis/Decision
Verification	Single select	Required evidence level
Decision Required	Single select	None/Owner/Budget/External/Legal
Target Period	Single select or iteration	Planning horizon
Parent issue	Native relationship	Epic or initiative
Milestone	Native milestone	Release target
Repository	Native field	Application or website
Assignees	Native field	Actual responsible person
Labels	Native field	Technical and organisational classification
Linked pull requests	Native field	Implementation evidence
Dependencies	Native where supported	Blocking relationships
Where a native capability is unavailable, encode the information in a consistent structured issue-body section and document that limitation.

6.1 Priority definitions
Priority	Meaning
P0	Release-blocking integrity, data-loss, critical stability or imminent dependency failure
P1	High-value reliability, maintainability, verification or user-impact work
P2	Important planned improvement with controlled urgency
P3	Useful enhancement or experiment requiring evidence
P4	Long-term or speculative opportunity
Do not mark most of the backlog P0 or P1. Priority inflation makes the project unusable.

6.2 Effort definitions
Effort describes expected implementation complexity, not guaranteed calendar time or token usage.

Effort	Typical scope
XS	Small documentation, configuration or isolated correction
S	Single coherent behaviour and its regression tests
M	Bounded cross-module change suitable for one focused agent run
L	Several interacting components or substantial verification
XL	Initiative requiring decomposition before execution
An XL issue must not be Ready as a single agent assignment unless it is strictly an investigation with a bounded deliverable.

6.3 Risk definitions
Risk	Meaning
Low	Localised and easily reversible
Moderate	User-facing or multi-module behaviour
High	Persistence, updater, packaging, compatibility or release behaviour
Critical	Potential data loss, distribution integrity, unsafe migration or broad release failure
6.4 Required verification levels
Documentation review.
Static validation.
Unit tests.
Integration tests.
State-machine or property tests.
Package smoke tests.
GUI automation.
Human desktop verification.
Release rehearsal.
External or upstream confirmation.
Set the most demanding required level in the project field. List all required evidence in the issue body.

7. Execution queues
Queues represent dependency-aware order, not merely priority.

Queue	Name	Purpose	Indicative period
Q0	Immediate continuity	Dated risks, updater integrity, release blockers	Dec 2026–Jan 2027
Q1	Stability foundation	Persistence, recovery, platform verification	Jan–Feb 2027
Q2	Architecture and clean code	Boundaries, maintainability, contributor experience	Feb–Apr 2027
Q3	Quality engineering	Coverage, integration, desktop automation, CI	Mar–May 2027
Q4	Trust and public readiness	Security controls, onboarding, website, documentation	Apr–Jun 2027
Q5	Organic product improvements	Evidence-backed features and UX	Jun–Aug 2027
Q6	Ecosystem and growth	Distribution, community and upstream relations	Jun–Oct 2027
Q7	Performance and scalability	Measured optimisation, packaging efficiency	Sep–Nov 2027
Q8	Final hardening	Regression testing, compatibility, release candidate	Nov–Dec 2027
Q9	Future opportunities	Deferred or unvalidated work	Unscheduled
Important:

A Q6 research or documentation issue may begin before Q5 implementation finishes if independent.
Q0 and Q1 implementation work has precedence over optional feature work.
Growth experiments and tester recruitment should begin early enough to inform Q5.
Queue numbers do not replace explicit dependency information.
The agent must identify the earliest executable queue for each work package.
Suggested ordering convention
Use numeric Order values spaced by ten to allow insertion:

10 — first prerequisite.
20 — next dependency level.
30 — subsequent work.
40 — verification.
50 — documentation and release integration.
For example:

Q0 / 10 / WP-001 precedes Q0 / 20 / WP-002 where dependency relationships require it.

8. GitHub label taxonomy
Create consistent, readable labels in both repositories. Preserve existing useful labels and map them into this taxonomy without destructive deletion.

8.1 Work type
Label	Purpose
type:bug	Confirmed incorrect behaviour
type:regression	Behaviour previously working
type:stability	Reliability or recovery
type:refactor	Behaviour-preserving structural improvement
type:architecture	Architectural boundary or decision
type:test	Test and verification work
type:security	Defensive security control
type:performance	Measured optimisation
type:feature	Approved new user capability
type:ux	User interaction and accessibility
type:documentation	Documentation
type:infrastructure	Build, CI or hosting infrastructure
type:release	Release preparation and validation
type:research	Investigation or feasibility study
type:decision	Explicit product or engineering decision
type:marketing	Public presentation and acquisition
type:community	Contributor and user relationships
type:maintenance	Recurring maintenance
type:epic	Parent initiative
8.2 Technical area
Create labels as needed:

area:rust
area:tauri
area:react
area:typescript
area:architecture
area:engine
area:updater
area:queue
area:history
area:metadata
area:filesystem
area:settings
area:persistence
area:network
area:diagnostics
area:errors
area:authentication
area:proxy
area:privacy
area:accessibility
area:i18n
area:design-system
area:testing
area:ci
area:packaging
area:dependencies
area:release
area:website
area:seo
area:documentation
area:legal
area:community
area:upstream
area:branding
area:project-management
8.3 Platforms
platform:linux
platform:windows
platform:macos
platform:cross-platform
platform:web
Do not apply all platform labels when platform:cross-platform adequately describes the scope.

8.4 Operational labels
needs:owner-decision
needs:budget
needs:hardware
needs:manual-verification
needs:external-confirmation
needs:product-evidence
needs:architecture-review
needs:legal-review
needs:release-evidence
scope:deferred
scope:excluded
risk:data-integrity
risk:compatibility
risk:supply-chain
risk:breaking-change
agent:ready
agent:combine
agent:isolated
agent:research-only
agent:human-required
good first issue
help wanted
Use good first issue only for genuinely approachable work that does not require deep product context or privileged access.

8.5 Work-package labels
Create a label for each active, approved multi-issue agent package:

bundle:WP-001
bundle:WP-002
bundle:WP-003
etc.
All issues suitable for completion in one coordinated agent session must share the same bundle identifier and Work Package field value.

Do not create hundreds of empty or unused labels.

For single-issue packages, the Work Package field is sufficient unless a label materially improves discoverability.

8.6 Label design conventions
Use consistent colour families, for example:

Category	Suggested colour
Bugs and regressions	#B60205
Stability	#D93F0B
Architecture and refactoring	#5319E7
Tests	#0E8A16
Features	#1D76DB
Documentation	#0075CA
Security and integrity	#721C24
Research	#FBCA04
Community and marketing	#D4C5F9
Work packages	#006B75
Deferred work	#BFD4F2
Permanent exclusions	#6E7781
Assign meaningful descriptions to every created label.

Avoid excessive tagging. A normal implementation issue should generally have one primary type, one or two areas, relevant platform scope and justified operational labels.

9. GitHub Project views
Create the following saved views where supported. If a view cannot be created through available interfaces, provide its exact intended configuration in the handoff document.

View	Layout	Purpose
01 — Main Kanban	Board	Active workflow by Status
02 — Ready for Next Agent	Table	Ready work ordered by Queue and Order
03 — Work Packages	Table	Grouped by Work Package
04 — Annual Roadmap	Roadmap	Planned initiatives and time periods
05 — Release Train	Table	Grouped by milestone
06 — Critical Reliability	Table	P0/P1 integrity and stability
07 — Architecture & Clean Code	Table	Refactoring and architecture initiatives
08 — Testing & Verification	Board	Test and verification work
09 — CI/CD & Distribution	Table	CI, packaging, release infrastructure
10 — Security & Privacy	Table	Defensive security, privacy and integrity
11 — UX & Features	Board	Product improvements and discovery
12 — Website & Documentation	Table	Site, onboarding, docs and screenshots
13 — Community & Growth	Table	Outreach, distribution and upstream readiness
14 — Owner Decisions	Table	Funding, policy, external and legal decisions
15 — Blocked Work	Table	Unresolved dependencies and blockers
16 — Deferred & Excluded	Table	Existing and future scope boundaries
17 — Completed History	Table	Done work grouped by milestone or period
18 — Maintenance Calendar	Roadmap or table	Recurring reviews and maintenance obligations
The default board should remain readable. Excluded, deferred and historical items may be hidden in the default view but must remain accessible through appropriate views.

9.1 Default Ready view ordering
Queue ascending.
Order ascending.
Priority descending in urgency.
Dependency availability.
Work Package.
The owner should be able to open the Ready view and identify the next useful task within seconds.

10. Issue quality standard
Every newly created or materially enriched implementation issue must function as a self-contained mini-assignment.

A one-line description followed by a generic checklist is unacceptable.

10.1 Issue title format
Do not overload titles with metadata already represented by project fields.

Preferred examples:

Engine updater: preserve the last working executable after an interrupted update
Queue: verify startup recovery after interrupted state persistence
Windows: validate clean installation and first-launch behaviour on Windows 11
Architecture: separate engine argument construction from Tauri command adapters
Website: replace release screenshots with representative compact-window captures
CI: separate reusable platform packaging logic from release orchestration
Avoid vague titles such as:

Improve code.
Fix updater.
Add more tests.
Better security.
Rewrite pipeline.
Marketing.
10.2 Mandatory issue template
Use the following template, adapting sections to the work type. Replace every placeholder with actual content.


## Summary

A concise explanation of the exact problem and desired result.

## Why this matters

Explain the user impact, engineering impact, business relevance or maintenance risk.

## Current behaviour and evidence

- Current observed behaviour:
- Evidence and reproduction status:
- Relevant repository revision:
- Relevant existing issue, documentation or release:
- What remains unverified:

## Desired outcome

Describe the observable end state in language understandable to both a maintainer and an implementing LLM agent.

## Scope

### Included

- Specific changes or investigation boundaries.

### Explicitly excluded

- Adjacent work that must not be undertaken in this issue.

## Relevant architecture and files

- Existing module paths and relevant symbols.
- Architectural boundaries that must be preserved.
- Existing tests and fixtures to reuse.
- Related documentation and decisions.

## Implementation guidance

1. Establish the current behaviour.
2. Add the appropriate regression or characterisation coverage.
3. Implement the smallest coherent change.
4. Preserve existing compatibility and invariants.
5. Run the relevant verification suites.
6. Update affected documentation and evidence.

Replace these generic steps with task-specific technical guidance.

## Acceptance criteria

- [ ] Specific, observable result.
- [ ] Relevant failure case handled.
- [ ] Existing supported behaviour preserved.
- [ ] Required platform behaviour verified.
- [ ] Documentation updated where needed.

## Test and verification plan

### Automated

- Exact existing or new test scenarios.
- Relevant commands verified against this repository.
- Expected outputs or invariants.

### Manual or integration

- Reproducible scenario.
- Required platform and environment.
- Expected outcome.

### Regression protection

- Existing behaviour that must continue to pass.

## Risks and rollback

- Risks and likely sources of regression.
- Recovery or rollback approach.
- Compatibility considerations.

## Dependencies

- Blocked by:
- Blocks:
- Related issues:
- External requirements:

## Agent execution information

- Work package:
- Queue and order:
- Compatible issues:
- Issues that must not be combined:
- Recommended read set:
- Expected change surface:
- Human intervention required:
- Expected PR boundary:

## Completion evidence

- [ ] PR or research artifact linked.
- [ ] Relevant test output recorded.
- [ ] Required platform evidence recorded.
- [ ] Acceptance criteria verified.
- [ ] Remaining limitations documented.
- [ ] Project fields and dependent issues updated.
10.3 Research issue variant
Research issues must explicitly state:

The question being answered.
Existing evidence.
Alternatives to compare.
Constraints and evaluation criteria.
Expected artifact.
Decision authority.
Conditions under which implementation becomes justified.
Actions prohibited during the research issue.
A research issue is completed when a credible decision artifact exists, not when its preferred implementation is shipped.

10.4 Website and marketing issue variant
Include:

Target audience.
Existing content or user journey.
Intended improvement.
English and Russian requirements.
Claims that must be verified.
Required screenshots or assets.
Privacy and accessibility requirements.
Success criteria.
Owner approval requirements for publication.
10.5 Release issue variant
Include:

Candidate commit or release branch.
Included issues and excluded scope.
Required operating systems.
Fresh-install and upgrade verification.
Installer format and integrity gates.
Manifest and website consistency requirements.
Changelog requirements.
Previous release supersession requirements.
Owner approval and tag creation procedure.
Rollback and incident communication procedure.
10.6 Definition of Ready
An issue may receive agent:ready only if:

The problem is sufficiently understood.
Its scope is bounded.
Acceptance criteria are observable.
Relevant files and current architecture are identified.
Dependencies are resolved or explicitly available.
Required test levels are known.
No unresolved owner decision prevents implementation.
The issue is small enough for a reasonable work package.
The completion evidence is defined.
The issue is not duplicating existing functionality.
10.7 Definition of Done
Implementation work is Done only when:

The agreed change is implemented.
Relevant regression protection exists.
Applicable tests, checks and builds pass.
Required human or desktop verification is complete, where mandated.
No unrelated behaviour changes remain unexplained.
Documentation is current.
The PR is accepted and merged through the authorised process.
Evidence is linked.
Project status and dependencies are updated.
Any remaining out-of-scope work is documented separately.
A closed issue without the required evidence is not sufficient proof of completion.

11. LLM work-package model
The project must be explicitly designed for execution by multiple future LLM sessions without requiring every new agent to rediscover the entire project.

A future agent must be able to receive a single GitHub issue number or work-package identifier, read the relevant context, understand the boundaries, implement the change, verify it and leave the project in a state suitable for the next agent.

11.1 Three levels of work
Level	Purpose	Expected lifespan
Initiative	A significant product or engineering outcome	Several weeks or months
Work package	A coherent group of related changes suitable for one development-agent session	One or several development sessions
Issue	A specific, independently understandable and verifiable deliverable	One focused implementation or investigation
Example:


Initiative: Runtime engine reliability
    WP-ENG-01: Safe engine replacement
        Issue: Verify engine downloads before activation
        Issue: Preserve previous working engine
        Issue: Recover from interrupted replacement
    WP-ENG-02: Engine update lifecycle
        Issue: Bound network operations with timeouts
        Issue: Prevent concurrent update operations
        Issue: Present actionable update failure messages
    WP-ENG-03: Engine compatibility assurance
        Issue: Validate updated engine identity
        Issue: Preserve bundled sibling resolution
        Issue: Test compatibility with representative engine versions
Do not assume that the example above reflects existing issue numbers or the current internal implementation. Inspect the repository before creating or splitting these tasks.

11.2 Work-package identifiers
Use stable, human-readable identifiers.

Prefix	Domain
WP-ARCH	Architecture and component boundaries
WP-CORE	Core application behaviour
WP-ENG	Engine lifecycle and compatibility
WP-QUEUE	Download scheduling and recovery
WP-DATA	Persistence, settings, history and migrations
WP-UI	Interface and interaction design
WP-A11Y	Accessibility
WP-I18N	Internationalisation and localisation
WP-SEC	Defensive security and privacy
WP-TEST	Testing infrastructure and coverage
WP-PERF	Performance and resource efficiency
WP-CI	Continuous integration
WP-REL	Release engineering
WP-OS	Operating-system integration
WP-SITE	Website engineering
WP-DOC	Documentation and developer experience
WP-PROD	Product capabilities and discovery
WP-GROW	Distribution, marketing and adoption
WP-UP	Upstream collaboration
WP-LEGAL	Licensing and distribution documentation
WP-OPS	Maintenance and project operations
Identifiers must remain stable even when packages move between milestones or priorities.

Do not recycle an identifier after completion.

11.3 How to represent packages in GitHub
Prefer a dedicated project field named Work package if the available GitHub Projects interface supports the required operations.

Because GitHub Projects field filtering and repository label filtering have different capabilities, also provide a reliable way to discover all issues belonging to a package from the repository issue list.

Preferred implementation:

A package identifier in the issue body.
A package identifier in the project field where practical.
A searchable package label for active packages intended for combined implementation.
A parent issue or tracking issue for initiatives that genuinely require multiple child issues.
Explicit links between parent and child issues.
Example labels:


wp:eng-01
wp:eng-02
wp:ci-03
wp:site-02
wp:arch-04
Avoid creating hundreds of empty labels in advance. Create package labels when a corresponding package actually exists.

Do not create a separate tracking issue for a package consisting of one straightforward issue.

11.4 Rules for combining tasks
Issues are suitable for one LLM session when they:

Share the same architectural boundary.
Depend on the same underlying design decision.
Require substantially overlapping repository context.
Can be tested together through a coherent verification strategy.
Can reasonably be reviewed as one unit.
Have compatible release and risk requirements.
Do not require unrelated external decisions.
Examples of good combinations:

Engine update timeout, cancellation handling and single-flight protection.
History persistence migration and migration fixture coverage.
Website download cards, installer sizes and supported-platform copy.
Queue recovery regression tests and the corresponding scheduler correction.
Documentation navigation and broken internal-link repair.
Release manifest validation and associated fixture tests.
Examples of poor combinations:

Refactoring the scheduler while redesigning the marketing website.
Adding subtitle support while replacing the release infrastructure.
Changing the application identity while introducing signing certificates.
Rewriting settings persistence and adding an unrelated browser integration.
Combining a cosmetic UI correction with a large dependency migration.
Performing repository-history maintenance during a feature release.
A package is a coordination mechanism, not mandatory permission to merge unrelated changes into one PR.

11.5 Package size guidelines
Size	Interpretation	Typical agent execution
XS	Documentation edit, isolated correction, small test	Can be combined with closely related XS tasks
S	One bounded component or behaviour	One short focused session
M	Several related components, moderate regression coverage	One standard implementation session
L	Cross-cutting change with significant verification	Dedicated session or multiple linked PRs
XL	Initiative requiring investigation or staged delivery	Must normally be decomposed before implementation
Estimates must reflect complexity, uncertainty and verification requirements rather than anticipated lines of code.

Do not estimate implementation duration in agent tokens.

11.6 Package execution contract
Every substantial work package must make the following explicit:


## Work package

Identifier:
Parent initiative:
Primary repository:
Related repository:
Execution queue:
Target milestone:
Estimated size:
Risk level:

## Can be implemented together

- #...
- #...

## Must be completed first

- #...

## Must not be combined with

- ...

## Shared implementation context

- Relevant modules
- Existing tests
- Existing design decisions
- Known compatibility constraints

## Verification strategy

- Required automated checks
- Required integration scenarios
- Required operating systems
- Required manual verification

## Completion evidence

- Pull request links
- CI results
- Verification records
- Documentation changes
11.7 Future agent invocation examples
The resulting GitHub project should support instructions as simple as:


Implement WP-ENG-02 from the Winch project board.
Read the package issues and their dependencies first.
Respect AGENTS.md, applicable architecture decisions and issue acceptance criteria.
Do not expand scope beyond the package.
Follow the repository's protected-branch and review requirements.
Report verification evidence and remaining human actions.
Or:


Work on issue #123 only.
Do not implement the other issues in the package.
Use their descriptions as architectural context.
Or:


Take the highest-priority Ready package in Queue 2 that is not blocked.
Exclude packages requiring certificates, physical devices or paid services.
Complete the approved implementation and verification work only.
The planning agent must ensure that these instructions would be sufficient for a competent future agent to begin work without receiving another complete project briefing.

12. Annual release and development programme
12.1 General release philosophy
Winch should follow a stability-first release strategy.

A feature is not complete when its happy path works. It is complete when its failure behaviour, upgrade path, documentation and supported-platform behaviour are understood.

A release is not successful merely because GitHub Actions produced installers. It is successful when the published product is usable and recoverable under the conditions that ordinary users encounter.

The project should distinguish:

Maintenance releases.
Reliability releases.
Product capability releases.
Architectural improvements that do not require immediate publication.
Website-only releases.
Emergency corrections.
Upstream compatibility maintenance.
Application and website development must be coordinated without forcing both repositories to publish for every minor change.

12.2 Proposed release train
The following schedule is a planning framework, not an instruction to create tags or publish releases during this assignment.

Before creating milestones, inspect the actual current release version and existing milestone conventions. Preserve already published versions and adjust future milestone numbers as necessary.

Planning period	Working milestone	Primary outcome
December 2026 – January 2027	v0.1.5 — Reliability Foundation	Remove immediate dependency risks and improve safe maintenance
January – February 2027	v0.2.0 — Public Readiness	Independent desktop confidence, onboarding and support readiness
March – April 2027	v0.3.0 — Architecture & Quality	Stronger boundaries, test infrastructure and maintainability
May – June 2027	v0.4.0 — Media Workflow	First validated product capability expansion
July – August 2027	v0.5.0 — Desktop Experience	Efficiency, accessibility and platform integration
September – October 2027	v0.6.0 — Ecosystem & Distribution	Upstream cooperation, distribution channels and maintainability
November – December 2027	v0.7.0 — Long-Term Stability	Consolidation, compatibility, maintenance and annual review
Conditional	v1.0.0 — Stable Public Contract	Mature release only if explicit readiness gates are satisfied
Intermediate patch releases may be created whenever validated maintenance needs justify them.

There is no requirement to reach every proposed version within the year.

Do not introduce unnecessary application releases merely to match this table.

12.3 Milestone commitment levels
Separate milestones into three commitment horizons.

Horizon A — Committed preparation
Approximately the next six to eight weeks.

Requirements:

Deeply specified issues.
Confirmed dependencies.
Clear verification criteria.
Concrete work packages.
Realistic workload.
Identified owner decisions.
Explicit release gates.
Horizon B — Scheduled direction
Approximately the following three to six months.

Requirements:

Defined outcomes.
Well-described initiatives.
Enough technical context to make implementation discoverable.
Preliminary dependencies and estimates.
Discovery tasks where implementation details remain uncertain.
Do not pretend that distant technical decisions have already been validated.

Horizon C — Strategic direction
The remainder of the annual horizon.

Requirements:

Clear business or architectural justification.
Discovery questions and decision criteria.
Broad acceptance outcomes.
No irreversible commitment to technology or features that remain unvalidated.
For Horizon C, prefer one meaningful discovery or initiative issue over ten speculative implementation tickets.

12.4 Capacity allocation
Use the following as a planning guideline rather than a timesheet requirement.

Work category	First quarter	Middle of year	Final quarter
Reliability, defects and compatibility	35%	25%	30%
Architecture and maintainability	20%	20%	15%
Testing and verification	20%	15%	20%
Product features	5%	20%	10%
Website, documentation and distribution	15%	15%	15%
Discovery, upstream and reserve	5%	5%	10%
Actual release-blocking defects override these percentages.

Allow capacity for unexpected upstream breakage. A project dependent on yt-dlp and several large third-party binaries cannot plan every development session a year in advance.

12.5 Maintenance cadence
Frequency	Activity
Each relevant PR	Tests, static checks, documentation and package-specific verification
Each release candidate	Full applicable release rehearsal and compatibility checks
Weekly	Issue triage, upstream compatibility review, blocked-work review
Monthly	Dependency health, release readiness, board hygiene, website consistency
Quarterly	Architecture review, roadmap reprioritisation, adoption review and desktop matrix refresh
Twice yearly	Distribution strategy, installer economics, support policy and maintainership review
Annually	Full product, technical and business retrospective
Do not create 52 identical weekly issues or 12 identical maintenance issues unless recurring issue creation is deliberately selected and supported by existing automation.

Create reusable maintenance checklists or recurring work definitions instead.

12.6 Version 1.0 readiness gates
Do not schedule an unconditional v1.0.0 publication.

Create a readiness assessment initiative with the following criteria:

Supported operating systems and architectures have a clear policy.
Installation and upgrade paths have independent evidence.
Engine updates preserve a working installation on failure.
Queue, history and settings migrations are reliable.
No known unresolved critical data-loss or updater-integrity defect.
Release and recovery procedures have been exercised.
Documentation matches actual user-visible behaviour.
Application and website have accessible support channels.
Licensing and corresponding-source distribution have been reviewed.
Critical user journeys have meaningful automated and desktop coverage.
Support and maintenance expectations are documented.
Independent repeat-use evidence exists.
The owner explicitly approves the stable product contract.
A large feature count, GitHub star count or number of prior releases is not a substitute for these gates.

13. Detailed issue catalogue and work-package specification
This section defines the expected coverage of the resulting GitHub project.

The agent must investigate each package against the actual repositories and existing issues. The package list is not an instruction to create duplicate issues or blindly create every possible child ticket.

For each package:

Confirm the underlying condition.
Find existing relevant work.
Determine whether the work is already complete, partially complete, needed, deferred or inappropriate.
Create or reconcile a suitable issue or initiative.
Specify dependencies and evidence.
Apply the correct queue, priority, labels and milestone.
Explain significant departures from this catalogue in the final reconciliation report.
Use the following provisional execution queues when interpreting the catalogue:

Queue	Meaning
Q1	Immediate stabilisation and time-sensitive dependencies
Q2	Engineering foundations, verification and public readiness
Q3	Architecture, maintainability and sustainable development
Q4	Validated product improvements and growth
Q5	Strategic experiments, ecosystem and longer-term evolution
Deferred	Explicitly uncommitted or externally blocked work
Priority and execution queue are different dimensions. A high-impact feature may belong in Q4 because a prerequisite remains unresolved. A small Q1 administrative task does not automatically outrank a release-blocking defect.

13.1 Q1 — Immediate reliability and continuity
WP-ENG-01 — Sustainable macOS FFmpeg supply
Priority: P0
Size: L
Existing issue: #25, subject to verification
Repository: Application

Problem
The current macOS FFmpeg distribution path reportedly relies on a third-party provider whose Intel release builds are scheduled to end in January 2027.

The project must retain the ability to build, verify and distribute its supported macOS application without depending on an unavailable future asset.

Candidate child tasks
Establish exact current dependency and supported architecture requirements.
Document the last verified Intel build and applicable support window.
Evaluate maintainable alternatives, including controlled builds from upstream source.
Define a sustainable approach to ongoing source and binary maintenance.
Verify GPL-compatible build configuration and associated source-distribution obligations.
Establish reproducible inputs and provenance records.
Validate representative media capabilities on both architectures.
Validate universal bundle assembly and minimum macOS compatibility.
Document a temporary continuity fallback and its retirement conditions.
Acceptance outcomes
A clean release build does not rely on a future unavailable Intel asset.
Intel and Apple Silicon support claims are backed by appropriate evidence.
Both ffmpeg and ffprobe are covered.
The approved configuration excludes nonfree builds.
Emergency fallback behaviour is documented.
A maintainer can determine how each bundled executable was obtained.
Any proposed support-policy change requires owner approval.
Boundaries
Do not remove Intel support silently. Do not describe an indefinitely frozen binary as a permanent maintenance solution. Do not adopt proprietary redistribution terms merely to resolve an availability problem.

WP-ENG-02 — Runtime engine integrity and recovery
Priority: P0
Size: L
Repository: Application

Problem
The reported runtime update path is less protected than the build-time engine acquisition path. An interrupted or invalid update must not leave the application without a functioning engine.

Candidate child tasks
Verify trusted release metadata and expected asset identity before activation.
Verify downloaded content against the applicable published integrity information.
Preserve a last-known-good executable through replacement.
Implement predictable recovery after interrupted installation.
Establish an explicit success and failure state model.
Validate candidate engine identity and compatibility before adoption.
Preserve bundled sibling-tool resolution when an updated engine is active.
Add deterministic failure and recovery fixtures.
Acceptance outcomes
Invalid or incomplete content is never activated.
The current working engine remains available when replacement fails.
An interrupted operation has a defined recovery path after restart.
The application reports a meaningful and localised failure.
Existing health checks and downloads remain functional after a successful update.
The distinction between download integrity and publisher authenticity is documented accurately.
WP-ENG-03 — Update lifecycle, concurrency and user feedback
Priority: P0/P1 according to confirmed behaviour
Size: M
Repository: Application

Candidate child tasks
Add bounded connection and operation timeouts.
Ensure repeated requests do not launch concurrent engine replacements.
Define cancellation or safe completion behaviour during application exit.
Establish retry eligibility and backoff behaviour appropriate to user-triggered updates.
Make update progress and terminal results comprehensible.
Ensure update operations do not block unrelated UI interactions.
Define the interaction between running downloads and engine replacement.
Acceptance outcomes
Simultaneous update requests result in one controlled operation.
A stalled transfer cannot leave the application indefinitely busy.
A failed operation can be retried safely.
An active download is not invalidated unexpectedly by an engine update.
Errors are classified through the existing error system where appropriate.
English and Russian behaviour is equivalent.
WP-ENG-04 — Engine management regression matrix
Priority: P1
Size: M
Repository: Application

Create coverage for:

Bundled engine only.
Valid updated engine in application data.
Missing updated executable.
Incorrect or unreadable candidate.
Missing bundled sibling component.
Previously interrupted update.
Permission-denied destination.
Insufficient storage.
Engine replacement while a process is still using the old executable.
Platform-specific executable naming and path conventions.
Engine health status after restart.
The normal test suite should not depend on a real nightly release or live third-party service.

WP-CI-01 — Release pipeline continuity
Priority: P1
Size: M/L
Repository: Application

Candidate child tasks
Document current workflow triggers, jobs and handoffs.
Review macOS runner availability and known failure records.
Separate infrastructure availability failures from failing builds.
Define bounded retry and escalation behaviour.
Establish safe recovery for failed tag runs.
Ensure duplicate release publications cannot occur through a rerun.
Review the existing CI reporting branch and its role.
Inventory deprecated action runtimes and required migrations.
Document a maintainer-accessible manual recovery procedure.
Acceptance outcomes
A maintainer can identify whether a failure is infrastructure-related, compilation-related, verification-related or publication-related.
Retry behaviour is bounded and cannot create an uncontrolled run loop.
A release recovery does not publish duplicate or inconsistent assets.
A failed prerequisite prevents a release from appearing successful.
Existing protected-branch rules are preserved.
WP-OPS-01 — Project planning and documentation reconciliation
Priority: P1
Size: M
Existing issue: #26, subject to verification
Repository: Application

Reconcile the obsolete PLAN v1 assumptions with the current product.

Candidate outcomes:

Identify superseded restrictions.
Distinguish permanent product boundaries from temporary decisions.
Record current architectural invariants.
Define which document owns each type of project information.
Establish the annual roadmap's relationship to GitHub Projects.
Preserve useful historical decisions without presenting them as current requirements.
Ensure the documentation freshness gate can validate the revised structure.
This planning assignment may prepare the proposed issue and an approved planning-only documentation PR where authorised. It must not independently change product behaviour.

13.2 Q2 — Desktop confidence and real-world verification
WP-OS-01 — Windows installation and desktop acceptance
Priority: P1
Size: M
Repository: Application

Scope
Establish repeatable evidence for Windows 10 and Windows 11 wherever supported hardware or suitable test environments are available.

Required scenarios
Clean installation using the published NSIS installer.
Per-user installation behaviour.
Default installation paths and paths containing spaces.
Launch from the Start menu.
First-run component health.
Native dialogs and folder selection.
Unicode and Cyrillic output paths.
Audio and video operations using authorised fixtures.
Queue persistence and restart recovery.
Open file and reveal in Explorer.
Application upgrade with existing settings and history.
Uninstallation and retained user-data policy.
Expected unsigned-publisher experience.
Evidence
Record OS version, architecture, application version, installer identity, date, test type, result and relevant observations.

Distinguish local human verification from virtual or automated execution.

WP-OS-02 — macOS installation and desktop acceptance
Priority: P1
Size: M/L
Repository: Application

Cover:

Universal DMG installation.
Launch from the Applications folder.
Apple Silicon operation.
Intel operation where supported test hardware is available.
Minimum-supported-version compatibility.
Application bundle location and read-only resource assumptions.
Native permission and file-dialog interactions.
Finder reveal and default application opening.
Menu and keyboard conventions.
Engine availability from a distributed application bundle.
Engine replacement and application-data persistence.
Upgrade behaviour.
Accurate documentation of unsigned or ad-hoc-signed limitations.
Unsupported or unavailable test environments must be reported as such. Do not describe an Apple Silicon test as proof of native Intel execution.

WP-OS-03 — Linux desktop compatibility
Priority: P1
Size: M
Repository: Application

Cover representative supported Linux environments without promising every distribution.

Candidate matrix:

Debian or Ubuntu family .deb installation.
AppImage operation.
GNOME on Wayland.
A representative KDE environment.
Common native file-picker and file-manager behaviour.
Appropriate desktop integration.
Missing runtime dependency diagnostics.
Upgrade and configuration persistence.
Fractional scaling and high-DPI behaviour.
Localised filenames and non-ASCII paths.
Document the tested matrix rather than claiming universal Linux compatibility.

WP-OS-04 — Cross-platform upgrade compatibility
Priority: P1
Size: M/L
Repository: Application

Create fixtures or procedures for upgrades from representative previous Winch releases.

Validate:

Existing settings remain usable.
History entries remain accessible.
Queue state is recovered predictably.
Existing engine installations remain recognisable.
Previous file associations and shortcuts behave as documented.
Old configuration schemas do not cause first-launch failure.
User data is not silently deleted.
Changes to application identifiers and paths are avoided unless a deliberate migration exists.
WP-TEST-01 — Desktop verification framework
Priority: P1
Size: L
Repository: Application

Investigate sustainable GUI verification for Tauri v2 on each supported desktop family.

The discovery issue must compare:

Existing package smoke tests.
Frontend integration testing.
Testable Rust command boundaries.
Supported desktop automation mechanisms.
Native platform test facilities.
Human acceptance checklists.
Runner restrictions and maintenance overhead.
Do not assume one automation mechanism will cover every OS.

The deliverable should be a justified minimum test strategy, followed by separately scoped implementation issues for the selected mechanisms.

WP-TEST-02 — Authorised end-to-end media fixtures
Priority: P1
Size: M
Repository: Application

Establish deterministic test media and representative metadata that the project owns or has clear permission to use.

Candidate coverage:

Short audio-only content.
Short video with audio.
Unicode titles.
Long filenames.
Playlist-like metadata.
Missing metadata fields.
Multiple available resolutions.
Subtitle tracks when applicable.
Intentionally interrupted local operations.
Requirements:

Provenance and permitted use documented.
Repository and CI storage costs considered.
No genuine authentication artefacts in fixtures.
No dependency on third-party service availability for required pull-request gates.
Recorded output clearly distinguished from a live integration.
13.3 Q2 — Defensive security, privacy and trust
Security tasks in this programme concern secure implementation, defensive configuration, established maintenance practices, data minimisation and verification of the project's intended protections. They do not authorise offensive testing, exploitation, credential attacks or intrusive investigation of other systems.

WP-SEC-01 — Privacy and sensitive-data handling contract
Priority: P1
Size: M
Repositories: Application and website

Establish a maintained description of:

Information stored locally.
Intended network requests.
User-triggered versus automatic network activity.
Browser-cookie and user-supplied file handling boundaries.
Proxy configuration and local storage expectations.
Application diagnostics.
Crash and error reporting policy.
Data retained after uninstall.
Website hosting and third-party resource dependencies.
Acceptance criteria:

Public privacy statements match actual intended behaviour.
Sensitive values are not required in ordinary diagnostic reports.
Existing no-telemetry and no-account commitments are preserved.
Changes to network or sensitive-data handling require explicit review.
WP-SEC-02 — Redacted diagnostics and support evidence
Priority: P1
Size: M
Repository: Application

Design a user-controlled diagnostic report that can be inspected before copying or saving.

Permitted report candidates:

Application version.
Operating system family and architecture.
Component versions.
Component health states.
Sanitised error classification.
Relevant non-sensitive configuration flags.
Exclude by default:

Authentication material.
Cookies and cookie-file contents.
Proxy passwords.
Media URLs.
Download history.
Personal directory paths.
Unreviewed runtime logs.
Personal identifiers.
The report must not be transmitted automatically.

WP-SEC-03 — Dependency and supply-chain maintenance policy
Priority: P1
Size: M
Repositories: Application and website

Candidate tasks:

Inventory dependency update mechanisms.
Establish ownership of lockfiles and update reviews.
Maintain a supported runtime and toolchain matrix.
Configure appropriate established dependency-advisory notifications where authorised.
Define dependency update batching and approval policy.
Establish intentional GitHub Actions version and provenance management.
Document bundled binary sources and immutable release identities.
Evaluate software bill-of-materials publication using maintained tools.
Define procedures for replacing or retiring an upstream dependency.
Avoid automatic merging of consequential dependency upgrades without relevant tests.

WP-SEC-04 — Application permission and network policy maintenance
Priority: P1
Size: M
Repository: Application

Maintain and document the intended security boundaries of:

Tauri capabilities.
Webview content policy.
External navigation.
Native command invocation.
Remote-image handling.
Local filesystem operations.
Clipboard monitoring.
Process execution.
Engine updates.
Prefer narrow, documented permissions and regression tests proving intended allow/deny behaviour using controlled fixtures.

Do not add new permissions simply to simplify an unrelated implementation.

WP-SEC-05 — Website publication and browser policy
Priority: P1/P2
Size: M
Repository: Website

Candidate tasks:

Establish a static-site resource inventory.
Prefer first-party static assets where practical.
Maintain appropriate browser content policies within hosting capabilities.
Validate external download destinations against the approved release manifest.
Ensure unsuccessful manifest retrieval cannot silently produce a misleading download link.
Document hosting-specific limitations.
Ensure build processes do not embed private configuration into public assets.
Maintain privacy-preserving behaviour for external links and optional measurement tools.
WP-SEC-06 — Responsible reporting and maintenance procedure
Priority: P1
Size: S/M
Repositories: Application and website

Prepare a clear SECURITY.md or equivalent if the current document is missing or incomplete.

Include:

Supported release policy.
Appropriate private reporting channel.
What information is helpful in a report.
What reporters should avoid sharing publicly.
Maintainer acknowledgement expectations without unsustainable guarantees.
Coordination of fixes and release communication.
Handling of issues originating in bundled dependencies.
Do not create public issues containing confidential reports or sensitive operational details.

13.4 Q2–Q3 — Testing, coverage and quality engineering
WP-TEST-03 — Coverage baseline and quality policy
Priority: P1
Size: M
Repositories: Application and website

Establish separate, reproducible coverage reports for:

Rust application logic.
React and TypeScript behaviour.
Website code and utilities.
Release and manifest-validation utilities where practical.
The issue must distinguish:

Line coverage.
Function coverage.
Branch coverage where supported.
Behavioural scenario coverage.
Integration and desktop verification.
First measure existing coverage before establishing hard percentage gates.

Suggested targets for consideration after baseline measurement:

Domain	Direction
Engine updater	Explicit coverage of all critical lifecycle and recovery transitions
Queue scheduler	Explicit coverage of all supported state transitions and recovery rules
Settings migrations	Fixtures for every supported schema transition
Filename and collisions	Platform-specific and property-based behaviour coverage
Critical release utilities	Positive and negative release consistency scenarios
General application logic	Progressive improvement with no unjustified regression
UI	Behavioural coverage of major user journeys rather than implementation details
Do not impose an arbitrary global percentage that encourages trivial tests or excludes difficult modules merely to improve the number.

WP-TEST-04 — Test-suite structure and maintainability
Priority: P2
Size: M/L
Repositories: Application and website

Candidate tasks:

Standardise test naming and organisation.
Consolidate repeated fixture creation.
Separate pure unit tests from integration tests.
Identify unnecessarily expensive setup.
Document platform-specific test assumptions.
Standardise temporary-directory cleanup.
Avoid state leakage between tests.
Make time-dependent behaviour deterministic.
Define a policy for snapshot updates.
Improve failure output so a maintainer can understand the expected behaviour without reading an entire fixture.
WP-TEST-05 — Queue state-machine robustness
Priority: P1/P2
Size: M/L
Repository: Application

Build on the existing scripted fake runner instead of replacing it without justification.

Candidate verification areas:

Starting a second job under platform-specific concurrency limits.
Pause followed by application exit.
Cancellation during preparation, download and post-processing.
Retry after transient failure.
Multiple simultaneous completion events.
Recovery of unfinished jobs after application restart.
Repeated commands against a terminal job.
Queue persistence failure.
Ordering and visibility of newly created jobs.
Fairness and progress when one platform or job is unavailable.
Require a documented state transition model before introducing major scheduler behaviour changes.

WP-TEST-06 — Persistence and migration fixtures
Priority: P1
Size: M
Repository: Application

Create representative historical fixtures for settings, history and queue persistence.

Cover:

Supported prior schemas.
Missing optional fields.
Unknown additional fields where appropriate.
Interrupted writes.
Malformed local data.
Permission-denied storage.
Empty initial state.
Previously migrated state.
Repeated application launches after migration.
Acceptance criteria must distinguish safe recovery, deliberate rejection and preservation of user data.

WP-TEST-07 — Frontend user-journey regression coverage
Priority: P2
Size: M/L
Repository: Application

Candidate journeys:

Paste a URL, preview, choose output, submit and observe completion.
Switch tabs during an active download.
Recover from metadata failure.
Change output folder.
Resolve insufficient space.
Manage a playlist selection.
Search and filter history.
Re-download a missing item.
Change language while a job is active.
Use the keyboard to complete major workflows.
Decline clipboard monitoring and confirm normal manual operation.
Handle delayed or failed update checks.
Prefer observable user behaviour over component-internal state.

WP-TEST-08 — Property-based testing where valuable
Priority: P2/P3
Size: M
Repository: Application

Assess whether property-based testing materially improves confidence in:

Filename normalisation.
Duplicate naming.
Path length handling.
Template parsing.
Settings migration idempotence.
Queue transition invariants.
Error-classification stability.
Introduce maintained dependencies only where the value justifies the maintenance cost.

Do not turn this into an arbitrary requirement to adopt a particular testing library.

WP-TEST-09 — Flaky test and slow-test management
Priority: P2
Size: M
Repositories: Application and website

Establish a practical method for identifying consistently slow or intermittent checks using normal CI execution evidence.

Define:

When a test may be temporarily quarantined.
Required owner and expiry condition for a quarantine.
How the affected coverage remains visible.
How retries are recorded.
How fixture instability is distinguished from application regressions.
Never normalise repeatedly rerunning failing tests until a release becomes green.

13.5 Q3 — Software architecture and clean code
Architectural direction
The project is not greenfield. Preserve the working architecture wherever possible.

The goal is to make the existing codebase easier to understand, test, extend and maintain without destabilising already working behaviour.

Preferred conceptual boundaries:


React presentation and interaction
              |
Frontend application state and user workflows
              |
Typed application command and event contracts
              |
Tauri command adapters
              |
Rust application services and domain logic
              |
Persistence, filesystem, process and platform adapters
              |
Operating system and bundled media engine
This is a conceptual map, not a mandatory directory structure or requirement to introduce a class hierarchy, dependency injection framework or additional abstraction layer.

WP-ARCH-01 — Current architecture inventory and dependency map
Priority: P1
Size: M
Repositories: Application
Suggested run group: run:arch-baseline

Produce an architecture reference based on the actual source tree, not on an idealised future design.

Document:

The application startup and shutdown sequence.
Frontend component and state ownership.
Tauri command registration and event flow.
Queue ownership, scheduling and persistence.
Download lifecycle and cancellation semantics.
Engine selection, discovery, update and execution.
Settings storage and migration.
History storage and file reconciliation.
Thumbnail retrieval and rendering.
Error classification and translation.
Platform-specific implementations.
External dependencies and their responsibilities.
Boundaries between application code and external processes.
Identify architectural concerns using concrete examples from the repository:

Modules with unrelated responsibilities.
Business rules duplicated between frontend and backend.
Implicit dependencies between otherwise unrelated modules.
Types or state representations that frequently become inconsistent.
Cross-cutting behaviour scattered through several implementations.
Areas where tests require unnecessarily large amounts of setup.
Areas where modification routinely affects unrelated tests.
Deliverables:

docs/architecture/overview.md or an equivalent existing documentation location.
A maintainable architecture diagram.
A small collection of sequence diagrams for critical workflows.
A prioritised inventory of architectural debt, with evidence and affected functionality.
Separate implementation issues for substantiated refactoring opportunities.
Acceptance criteria:

A contributor can identify where a change belongs without reading the entire application.
Every diagram corresponds to the current implementation.
Documentation links to actual modules and entry points.
No production architecture is changed in the inventory task.
No broad refactor is created merely because the inventory identifies a large file.
WP-ARCH-02 — Tauri command layer and application service boundaries
Priority: P1
Size: L, split after inventory
Repository: Application
Dependency: WP-ARCH-01
Suggested run group: run:arch-command-boundary

Investigate the responsibilities currently concentrated in src-tauri/src/lib.rs and associated command handlers.

The preferred direction is for command handlers to:

Receive and validate typed requests.
Call the appropriate application operation.
Translate errors into the documented frontend contract.
Return results or emit documented events.
Business rules should ordinarily reside in independently testable Rust functions or modules rather than in Tauri-specific handlers.

Investigate separately:

Engine management commands.
Preview and metadata commands.
Queue control commands.
History and local-file commands.
Settings commands.
Application lifecycle commands.
Do not introduce a framework or repository-wide service hierarchy unless justified by repeated patterns in the actual implementation.

Acceptance criteria:

Each extracted operation has focused tests independent of a running Tauri window where practical.
Existing command names and public payload shapes remain compatible unless an intentional migration is documented.
Existing asynchronous execution requirements remain enforced.
No filesystem or process operations migrate onto the UI thread.
The refactoring can be reviewed in independently reversible pull requests.
Existing behaviour remains unchanged unless a separate bug is documented.
WP-ARCH-03 — Typed frontend/backend contracts
Priority: P1
Size: M–L
Repository: Application
Suggested run group: run:arch-contracts

Review every Tauri command and event consumed by the frontend.

Establish a single documented contract for:

Request and response types.
Optional versus required values.
Numeric ranges and units.
Paths and platform-dependent values.
Error identifiers and structured error details.
Queue states and legal transitions.
Progress events.
Engine health and update results.
Settings and persistent-history record versions.
Compare two possible approaches:

Maintain explicit TypeScript contracts and verify them against representative Rust serialisation fixtures.
Generate selected TypeScript types from Rust definitions using an established compatible mechanism.
Select the lowest-maintenance approach that prevents meaningful contract drift.

Acceptance criteria:

A backend payload change that breaks supported frontend consumption fails an automated check.
The selected approach works on all supported operating systems.
No newly introduced generation step depends on an unavailable proprietary tool.
Unknown or newer values fail gracefully where forward compatibility is appropriate.
The frontend does not show raw internal Rust diagnostic text as its normal user-facing error model.
WP-ARCH-04 — Queue state-machine ownership and invariants
Priority: P1
Size: M
Repository: Application
Suggested run group: run:arch-queue

Preserve the existing tested scheduler and investigate whether responsibilities are clearly separated among scheduling, persistence, process execution and presentation.

Document and enforce:

Which component owns the authoritative queue state.
Which component is allowed to transition a job.
How repeated or delayed events are handled.
How pause, cancel and retry interact.
How interrupted jobs recover after startup.
How partial files and completed outputs are reconciled.
How the two-parallel-job and one-per-platform defaults are enforced.
How jobs behave when settings change during execution.
Acceptance criteria:

State transitions are documented in a diagram or transition table.
Invalid transitions are safely rejected or ignored according to the contract.
The frontend does not independently invent a second conflicting scheduler.
Critical invariants have deterministic regression tests.
Historical queue data remains readable after any representation change.
WP-ARCH-05 — Frontend state ownership and component boundaries
Priority: P2
Size: L, split by workflow
Repository: Application
Suggested run group: run:arch-frontend

Review App.tsx, the three persistent tab components, hooks, shared callbacks and application-level effects.

Establish clear ownership for:

Application-wide settings.
Current language and theme.
Engine health and warnings.
Preview state.
Queue and history projections.
Selection and form state.
Modals and confirmation flows.
Clipboard observations.
Application shutdown handling.
Preserve the existing intentional mounted-tab behaviour unless a replacement demonstrates equivalent state preservation and better measured performance.

Acceptance criteria:

Shared state has an identifiable owner.
Derived state is not synchronised through unnecessary chains of effects.
Long-lived event subscriptions are registered and disposed correctly.
Switching tabs does not restart active operations or lose input unnecessarily.
A queue progress update does not cause unrelated application sections to rerender without reason.
No new global state framework is introduced solely for aesthetic consistency.
WP-ARCH-06 — Settings, history and queue persistence evolution
Priority: P1
Size: M–L
Repository: Application
Suggested run group: run:arch-persistence

Document the actual persistence model for each durable application record.

Establish common rules for:

Schema versions.
Migration ownership.
Missing and optional fields.
Write consistency.
Recovery from interrupted writes.
Compatibility with existing installations.
Behaviour when a newer unsupported schema is encountered.
User-visible recovery when local data cannot be read.
Investigate shared persistence helpers only when the existing code contains substantively repeated behaviour.

Acceptance criteria:

Fixture-based tests cover supported historical schema versions.
Migration is repeatable without duplicating entries or progressively changing values.
A failed migration does not silently destroy the original user data.
Failure to read a record does not automatically overwrite it with an empty default.
Current settings, history and pending jobs survive upgrade testing.
WP-ARCH-07 — Engine adapters and dependency boundaries
Priority: P2
Size: M
Repository: Application
Suggested run group: run:arch-engine

Keep the application independent of incidental details in a particular yt-dlp release wherever practical.

Identify and consolidate responsibility for:

Engine executable selection.
Version identification.
Construction of supported command arguments.
Machine-readable output parsing.
Progress interpretation.
Exit classification.
Platform-specific executable locations.
Discovery of FFmpeg, FFprobe and Deno.
Do not build an abstract plugin system for hypothetical alternative download engines.

Acceptance criteria:

Changes to yt-dlp output conventions are localised to identifiable adapters.
Representative engine-output fixtures demonstrate compatibility across supported versions.
Engine-specific implementation details do not leak unnecessarily into general UI code.
Bundled and updated engine layouts remain covered by regression tests.
WP-ARCH-08 — Error taxonomy and localisation boundaries
Priority: P1
Size: M
Repositories: Application, website where documentation is affected
Suggested run group: run:arch-errors

Audit the existing error classifier and all paths that present failure messages.

Maintain a stable distinction among:

A user-correctable input error.
An unavailable or unsupported operation.
A temporary upstream failure.
A local filesystem or storage problem.
A missing application dependency.
A malfunction in Winch itself.
An operation cancelled by the user.
Each actionable error should define:

A stable internal identifier.
A brief English and Russian explanation.
An appropriate user action.
Whether retrying is likely to help.
Which diagnostic details may safely be displayed or exported.
Acceptance criteria:

No common error appears only as an untranslated technical string.
Cancellation is not represented as an ordinary application failure.
Unsupported operations do not promise that retrying will fix them.
The same underlying error has consistent wording regardless of where it occurs.
Error presentation remains usable at the default window size.
WP-ARCH-09 — Clean-code maintenance rules and architectural decisions
Priority: P2
Size: S–M
Repositories: Application and website
Suggested run group: run:arch-maintenance

Introduce a short, maintainable engineering reference containing:

Module ownership conventions.
Naming rules already established by the codebase.
Error and logging behaviour.
Async and cancellation expectations.
Testing expectations for different types of changes.
Requirements for introducing dependencies.
Requirements for persistent-schema changes.
Rules for distinguishing mechanical cleanup from behavioural work.
Create lightweight architecture decision records only for decisions with lasting consequences.

Initial candidate decisions:

Local-first application architecture.
Bundled engine distribution.
Supported desktop platforms and architectures.
Application and engine update separation.
No application telemetry under the current product policy.
Source and licence obligations for bundled components.
The supported persistence compatibility window.
Avoid duplicating material already maintained in AGENTS.md, CONTRIBUTING.md or other authoritative files.

13.6 Q3 — Performance, responsiveness and resource efficiency
Performance work must be evidence-led. Establish a baseline before proposing optimisation.

WP-PERF-01 — Reproducible performance baseline
Priority: P1
Size: M
Repository: Application
Suggested run group: run:perf-baseline

Measure representative scenarios using release builds and documented test environments:

Cold startup and warm startup.
Time until the user can interact with the application.
Time until engine diagnostics complete.
Idle CPU and memory consumption.
Queue rendering with representative numbers of pending and completed jobs.
History rendering with the documented 1,000-entry maximum.
Filtering, sorting and searching history.
Preview interaction with multiple formats and playlists.
Switching tabs during active queue operations.
Memory behaviour after repeated preview and download operations.
Shutdown latency with no active jobs and with active jobs.
Record hardware, operating system, application revision, build configuration and measurement method.

Prefer relative regression thresholds derived from repeatable baselines. Do not introduce brittle CI failures based on absolute timings from shared runners.

Deliverables: A performance reference document, repeatable measurement instructions and separate issues for confirmed bottlenecks.

WP-PERF-02 — Queue and event rendering efficiency
Priority: P2
Size: M
Dependency: WP-PERF-01
Suggested run group: run:perf-ui

Measure event volume and frontend render behaviour during simultaneous downloads.

Investigate whether unnecessary work occurs in:

High-frequency progress events.
Conversion of event payloads.
Parent-component rerenders.
Repeated sorting and filtering.
Formatting of progress values.
Rendering of hidden tabs.
Optimise only demonstrated bottlenecks. Preserve final state delivery and timely cancellation feedback.

Acceptance criteria: Before-and-after evidence is included; progress remains accurate; terminal events are never lost; existing queue state-machine tests remain green.

WP-PERF-03 — Thumbnail, preview and memory lifecycle
Priority: P2
Size: M
Suggested run group: run:perf-media

Investigate the lifetime of preview metadata, image data, temporary preview objects and stale asynchronous requests.

Maintain the existing constrained remote-thumbnail retrieval model.

Acceptance criteria:

Repeated previews do not cause unbounded retained image data.
A delayed previous preview cannot replace the currently requested preview.
Missing thumbnails remain a supported display state.
Any cache has explicit size and lifetime limits.
The optimisation does not expand the network trust boundary without a separately approved decision.
WP-PERF-04 — Installer size and dependency footprint
Priority: P2
Size: M
Repositories: Application
Suggested run group: run:perf-package

Establish a per-platform breakdown of final installer size:

Application executable and frontend resources.
yt-dlp.
FFmpeg and FFprobe.
Deno.
Runtime dependencies.
Licences and supporting resources.
Compression and duplicate resources.
Record these values in release evidence where practical.

Investigate accidental duplication, unused binaries, obsolete resources and avoidable packaging overhead.

Non-goal: Replacing the default complete installer with a network-dependent first-run installer.

A slim installer remains a separate discovery decision requiring actual feedback about download size.

WP-PERF-05 — Long-running application resource stability
Priority: P1
Size: M
Suggested run group: run:perf-lifecycle

Exercise a representative long-running session using deterministic local fixtures.

Cover repeated previews, queue operations, tab changes, settings changes, failed operations and successful completions.

Collect evidence about process lifetime, retained memory, temporary files and event subscriptions.

Acceptance criteria:

No unexplained accumulating child processes.
No indefinitely growing application-owned temporary storage under the exercised scenarios.
Event subscriptions are not duplicated after repeated interactions.
Completed and cancelled operations release their expected resources.
Any identified defect receives an independent reproducible issue.
13.7 Q3 — CI/CD quality and release engineering
The existing CI is a working production asset. Preserve its successful coverage while making it easier for maintainers to understand, diagnose and change.

WP-CI-01 — Workflow inventory and pipeline architecture
Priority: P1
Size: M
Suggested run group: run:ci-architecture

Document every workflow, trigger, job, dependency, artifact, permission requirement, external service and release publication destination.

Map the relationship among:

Local verification commands.
Pull-request checks.
Branch-push verification.
Protected-main requirements.
Platform bundle jobs.
Release rehearsal.
Tag publication.
Manifest publication.
Website update notification.
CI reporting.
Optional signing and mirroring.
Identify repeated logic and unclear ownership.

Acceptance criteria: A maintainer can determine why a workflow ran, which checks are authoritative, where artifacts are located and how to recover from a particular failed stage.

WP-CI-02 — Shared build and verification scripts
Priority: P1
Size: L, split by platform and responsibility
Dependency: WP-CI-01
Suggested run group: run:ci-build-scripts

Move substantively repeated shell or workflow logic into small, version-controlled scripts where doing so makes local reproduction and testing easier.

Consider shared operations for:

Discovering the release version.
Fetching and verifying approved build dependencies.
Staging application resources.
Checking expected installer output.
Producing machine-readable artifact inventories.
Checking manifest consistency.
Formatting human-readable stage summaries.
Avoid hiding straightforward platform-specific commands behind unnecessary generic wrappers.

Acceptance criteria:

A documented local invocation exists where local reproduction is possible.
Platform-specific differences remain explicit.
Workflow YAML becomes easier to follow rather than merely shorter.
Exit statuses propagate correctly.
Existing required check names remain stable or are migrated in coordination with branch-protection settings.
WP-CI-03 — Pipeline observability and failure summaries
Priority: P1
Size: M
Suggested run group: run:ci-observability

Standardise the visible summary of each workflow job.

Include, as appropriate:

Platform and target architecture.
Commit and release version.
Toolchain versions.
Engine versions and verification status.
Tests executed and result.
Installer filenames and sizes.
Artifact location.
Stage that failed.
Whether the failure appears to be infrastructure-related or product-related.
A link to documented recovery instructions.
Use GitHub-native summaries and annotations where available. Verify what information is actually accessible through each API and the normal human interface rather than assuming that job summaries appear in check-run response bodies.

Never include personal information or sensitive configuration values in summaries.

WP-CI-04 — macOS runner capacity and release recovery
Priority: P1
Size: M
Suggested run group: run:ci-macos-recovery

Investigate the observed runner-capacity cancellations and the current distinction between ordinary branch runs and protected release-tag runs.

Document:

How capacity cancellation differs from a build failure.
Which steps can safely be repeated.
Which publication steps must be idempotent.
Which artifacts can be reused and how their provenance is established.
A bounded retry policy for infrastructure-only interruptions.
A manual, owner-controlled recovery path for release publication.
Do not automatically retry product failures or create unlimited requeue loops.

Acceptance criteria: A simulated interrupted release can be recovered without publishing duplicate releases, replacing verified assets unexpectedly or changing the tag's commit.

WP-CI-05 — GitHub Actions and runner lifecycle maintenance
Priority: P1
Size: M
Suggested run group: run:ci-runtime

Inventory current action versions, supported runtime versions, runner-image requirements and forthcoming upstream retirement dates.

Create focused migration issues for components requiring updates, including the reported Node 20 action-runtime transition where still applicable.

Test migrations in a dedicated branch, including release rehearsal and platform packaging.

Avoid upgrading unrelated toolchains in the same change unless compatibility requires it.

Acceptance criteria: No unsupported runtime remains on an active required workflow path without an explicitly recorded, time-bounded decision.

WP-CI-06 — Build cache and CI cost efficiency
Priority: P2
Size: M
Suggested run group: run:ci-efficiency

Measure CI duration and cache effectiveness before changing build structure.

Review:

Rust dependency compilation time.
Frontend dependency installation time.
Downloaded engine resources.
Repeated build steps.
Cross-platform fan-out.
Artifact retention periods.
Obsolete branch-run cancellation.
Documentation-only changes that do not require full packaging.
Preserve required main and release verification. A cached dependency must still satisfy the applicable integrity and version requirements.

Acceptance criteria: A documented before-and-after comparison shows reduced resource consumption or justifies retaining the existing configuration.

WP-CI-07 — Release contract and reproducible evidence
Priority: P1
Size: M
Suggested run group: run:ci-release-contract

Define a machine-readable release inventory that records the relationship between:

Release version.
Source commit.
Build environment.
Engine component versions.
Installer architecture and format.
Installer size and SHA-256.
Licence and corresponding-source references.
Release notes.
Update manifest.
Landing-page download destinations.
Use existing release data where possible instead of creating a conflicting second manifest.

Acceptance criteria: Automated checks demonstrate that the four expected installer files, release metadata and application-facing update information consistently refer to the same release.

WP-CI-08 — Release rehearsal, publication failure and correction procedures
Priority: P1
Size: M
Suggested run group: run:ci-release-contract

Document and exercise non-publishing rehearsals for:

A missing installer.
A failed checksum stage.
A mismatched application version.
A missing source-distribution reference.
An unavailable website notification target.
A partial publication interruption.
An incorrect release note or manifest entry requiring correction.
Distinguish required release blockers from optional post-publication integrations.

Never replace an already distributed executable silently. A corrected binary release should use a new immutable version under the project's release policy.

13.8 Q3 — Defensive security, privacy and software supply chain
These tasks concern defensive engineering, documented trust boundaries, correctness verification and secure maintenance. They are not an authorisation for offensive testing or investigation of third-party systems.

WP-SEC-01 — Application trust-boundary and data-flow documentation
Priority: P1
Size: M
Suggested run group: run:security-model

Document the application's handling of:

User-entered links.
Clipboard input when explicitly enabled.
Download destinations.
Metadata supplied by external services.
Thumbnail images.
External engine processes.
Local settings and history.
User-selected sign-in configuration.
Proxy settings.
Update metadata and downloaded application components.
Diagnostic information.
For each category, document its purpose, retention, authorised destination, applicable validation, and user-visible controls.

Produce a maintainable data-flow diagram and a concise privacy engineering reference.

WP-SEC-02 — Tauri capability and CSP maintenance
Priority: P1
Size: M
Suggested run group: run:security-app-policy

Document the permissions required for supported application functionality and maintain automated checks that enforce the approved capability set and content security policy.

Preserve the existing constrained thumbnail architecture.

Require an explicit rationale for new filesystem, process, network or window capabilities.

Acceptance criteria:

Approved capabilities are documented against their user-facing purpose.
Accidental expansion of the approved policy is visible in review and verification.
Normal preview, download, history, settings and update workflows remain functional.
Development-only requirements do not silently become production policy.
WP-SEC-03 — Privacy-preserving diagnostics and logs
Priority: P1
Size: M
Repositories: Application and support documentation
Suggested run group: run:security-diagnostics

Define the boundary between ordinary diagnostic information and private user information.

Use controlled synthetic fixtures to verify that the approved diagnostic export excludes sensitive fields by default.

Normal diagnostic information may include application version, platform, architecture, engine versions, component availability, operation category and stable error identifiers.

Exclude personal directories, complete media URLs, sign-in material, proxy credentials, browsing information, history and unrestricted raw command parameters.

Acceptance criteria:

Reports are generated locally.
The user can inspect the exact report before copying or saving it.
There is no automatic submission.
English and Russian explanations accurately describe the contents.
Regression tests cover the exclusion policy using artificial data.
WP-SEC-04 — Dependency provenance and software bill of materials
Priority: P1
Size: M–L
Suggested run group: run:security-supply-chain

Maintain an inventory of distributed application dependencies and separately bundled executables.

Evaluate generating a standard software bill of materials using established compatible tooling.

Include:

Package or component identity.
Released version.
Upstream source.
Relevant licence expression.
Distribution relationship.
Applicable source-distribution obligation.
Verification method.
Do not mistake a Cargo or JavaScript dependency inventory for an exhaustive list of all distributed components.

Acceptance criteria: All actual distributable formats are represented, including platform-specific differences and external engine resources.

WP-SEC-05 — Security maintenance and responsible reporting policy
Priority: P1
Size: S
Repositories: Application and website
Suggested run group: run:security-policy

Create or update SECURITY.md to explain:

Which released versions currently receive maintenance.
How to submit a private security report using the actual available reporting mechanism.
What diagnostic information is useful.
Which personal or sensitive information should not be submitted.
How acknowledged reports are tracked and communicated.
The distinction between application support and upstream platform availability.
Do not promise response times the owner has not approved or cannot maintain.

WP-SEC-06 — Source-distribution and licence release gates
Priority: P1
Size: M
Suggested run group: run:security-licensing

Review actual distribution arrangements for Winch and its bundled dependencies.

Confirm:

Application source licensing remains distinct from bundled-component licensing.
FFmpeg and FFprobe build configurations remain compatible with the selected distribution model.
Nonfree builds are not distributed.
Required notices and licence texts are packaged.
Corresponding source, patches and build information are obtainable through the documented mechanism for the applicable build.
The mechanism remains available for the required period.
Historical releases are considered where relevant.
Website, application, release notes and repository documentation agree.
Record any uncertain legal conclusion as an owner decision requiring appropriate legal review, not as an automatically certified compliance claim.

13.9 Q4 — User experience and accessibility
The objective is to make a first successful operation easier while preserving efficiency for repeat users.

WP-UX-01 — First-run experience and novice usability study
Priority: P1
Size: M
Suggested run group: run:ux-first-use

Document the first-use sequence from downloading an installer through locating a completed file.

Observe independent consenting participants where available. Alternatively, prepare the study materials and leave the human-validation item open.

Investigate:

Whether users understand what to paste.
Whether output presets are understandable.
Whether users discover the output folder.
Whether dependencies appear to require configuration.
Whether platform warnings are confusing.
Whether successful completion is obvious.
Whether the user knows how to find the resulting file.
The initial UI candidate is a small, dismissible contextual hint in the empty state rather than a compulsory onboarding wizard.

Acceptance criteria: Existing users are not forced through repetitive onboarding, and a new user can complete the normal supported workflow without changing advanced settings.

WP-UX-02 — Compact-window layout and responsive behaviour
Priority: P1
Size: M
Suggested run group: run:ux-layout

Verify the existing default compact window of 960×700 and other supported window sizes.

Review:

English and Russian text expansion.
Windows display scaling.
macOS system text and appearance settings.
Linux desktop scaling where supported.
Long titles, filenames and paths.
Empty states and warning banners.
Queue rows containing errors or progress.
Settings controls with conditional content.
Modal dialogs and confirmation actions.
Avoid redesigning the entire application solely to make one screenshot more attractive.

Acceptance criteria: Critical controls remain visible or naturally reachable; text truncation does not conceal the only explanation of a failure; keyboard navigation remains functional.

WP-UX-03 — Accessibility verification beyond design-token checks
Priority: P1
Size: M–L
Suggested run group: run:ux-accessibility

Extend the existing contrast and motion checks with practical workflow accessibility.

Verify:

Keyboard-only operation.
Logical focus order.
Focus restoration after dialogs.
Labels and accessible names.
Status announcements for significant operations.
Error association with the relevant control.
High-contrast and reduced-motion preferences.
Meaningful information that is not communicated by colour alone.
Screen-reader behaviour where real testing is available.
Automated checks do not constitute proof of complete accessibility compliance. Record the actual methods and environments exercised.

WP-UX-04 — Consistent error recovery and retry actions
Priority: P1
Size: M
Dependency: WP-ARCH-08
Suggested run group: run:ux-errors

Review all visible application error states and associated recovery actions.

Every common recoverable failure should answer:

What happened?
What can the user do next?
Was the existing file or queue state preserved?
Avoid long technical explanations in the primary UI. Provide optional diagnostic detail where it is safe and useful.

Ensure asynchronous errors are not discarded simply because the user changed tabs.

WP-UX-05 — Download completion, interrupted operations and output discovery
Priority: P2
Size: M
Suggested run group: run:ux-completion

Improve completion visibility and consistency across queue and history views.

Investigate whether users can distinguish:

Completed and available files.
Moved or deleted files.
Paused jobs.
Interrupted jobs awaiting recovery.
Cancelled jobs.
Failed jobs that can be retried.
Keep the experience quiet by default. Any optional system notification must respect user consent and operating-system behaviour.

WP-UX-06 — Localisation quality and translation contribution workflow
Priority: P2
Size: M
Repositories: Application and website
Suggested run group: run:ux-localisation

Maintain English and Russian as first-class supported languages.

Review:

Terminology consistency.
User-facing technical language.
Plural forms and numeric formatting.
Units and date formatting.
Fallback behaviour.
Translation of newly introduced error states.
Landing-page and application naming consistency.
Document how an external contributor could propose an additional language without requiring the maintainer to guarantee indefinite support for an unmaintained translation.

Do not automatically add languages based solely on machine translation output.

WP-UX-07 — Help, feedback and application support entry points
Priority: P1
Size: M
Dependencies: WP-SEC-03, website support materials
Suggested run group: run:ux-help

Introduce a discoverable, lightweight Help & Feedback surface, preferably using existing application navigation or the About area rather than a new permanent top-level tab.

Potential actions:

Read the getting-started guide.
View installation or engine troubleshooting.
Check known limitations.
Report a problem.
Suggest a feature.
Copy a reviewed diagnostic report.
Open the source repository.
The user must retain control over all external navigation and submission.

13.10 Q4 — Website architecture, presentation and maintenance
The website is part of the product. Its responsibilities are to explain Winch, establish trust, deliver the correct release and provide accessible support information.

The existing Astro implementation is the baseline. A replacement framework, backend or content-management system is not an assumed requirement.

WP-WEB-01 — Website information architecture and content inventory
Priority: P1
Size: M
Repository: Website
Suggested run group: run:web-content-baseline

Inventory all current routes, navigation, landing sections, language variants, external destinations and generated metadata.

For each section identify:

Intended audience.
User question answered.
Source of factual claims.
Whether information is shared or duplicated.
Translation responsibility.
Release-dependent fields.
Related automated checks.
Identify outdated information, unverified claims and unnecessarily repetitive content.

Deliverables: A content map, a proposed streamlined navigation structure and independently actionable website issues.

WP-WEB-02 — Homepage value proposition and bilingual marketing copy
Priority: P1
Size: M
Repository: Website
Suggested run group: run:web-homepage

Produce concise, natural English and Russian copy that accurately represents the installed application.

The first screen should communicate:

What Winch does.
Which operating systems it supports.
Whether it costs money.
Whether setup requires additional tools.
Why a user might trust it.
How to download the appropriate installer.
Preserve the established tagline unless the owner approves a change.

Candidate English copy for evaluation:

Pull videos in. Keep them.

A free, open-source desktop app for saving video and audio you have permission to download. Available for Windows, macOS and Linux. No Winch account, no ads and no separate media tools to install.

Candidate Russian copy for evaluation:

Видео и аудио — на вашем компьютере.

Бесплатное приложение с открытым исходным кодом для Windows, macOS и Linux. Без рекламы и регистрации в Winch. Всё необходимое уже включено.

These are editorial candidates, not preapproved final legal or marketing statements.

Acceptance criteria:

A new visitor can understand the product without knowing what yt-dlp is.
The relationship with yt-dlp is accurately attributed elsewhere on the page.
The page does not claim universal site compatibility or guaranteed availability.
Installer sizes, support requirements and signing status match the actual release.
Both languages receive an editorial review.
WP-WEB-03 — Authentic screenshot production pipeline
Priority: P1
Size: M
Repositories: Application and website
Suggested run group: run:web-media

The previous screenshot refresh is already reported complete. Do not reopen it as an unfinished defect. This work establishes repeatable production and maintenance of future screenshots.

Create a documented capture process for:

Download tab with a representative preview and output selection.
Active queue with understandable progress.
History with representative completed files.
Settings showing relevant user controls.
Selected empty and recovery states where useful for documentation.
Use owned, licensed or purpose-made sample media with no private information.

Capture requirements:

Production-like application build.
Default compact window geometry where appropriate.
English and Russian variants where the image contains readable text.
Consistent theme, typography and capture scale.
Real application layouts rather than fabricated features.
No personal paths, account information or unrelated notifications.
Consistent cropping and background treatment.
Appropriate high-density variants.
Accessible alternative text.
Reasonable compressed asset sizes.
Acceptance criteria: A future maintainer can regenerate the screenshot set using documented fixtures, and the README and website do not present materially different versions of the same workflow.

WP-WEB-04 — Product demonstration and visual storytelling
Priority: P2
Size: M
Repositories: Application and website
Suggested run group: run:web-media
Suggested queue: Q3

Produce a short, authentic demonstration of the principal Winch workflow.

The demonstration should communicate the purpose of the application before a visitor has to read extensive documentation.

Scope
Show a user pasting a permitted media URL.
Show metadata and available output choices appearing.
Show selection of an understandable output preset.
Show download progress.
Show the completed result and its location.
Optionally show queue persistence or another genuinely differentiating capability.
Production requirements
Target approximately 15–30 seconds for the primary website demonstration.
Avoid unnecessary cursor movement and artificial pauses.
Use an actual application build.
Use owned or appropriately licensed demonstration content.
Avoid implying unsupported download speeds or functionality.
Provide a static fallback image.
Respect reduced-motion preferences.
Avoid automatic audio playback.
Use an efficient modern video format with appropriate fallbacks.
Do not depend on third-party video embeds for the primary demonstration.
Provide English and Russian explanatory text where applicable.
Acceptance criteria
 The demonstration reflects the current application workflow.
 The demonstration has documented content provenance.
 Visitors can understand the workflow without audio.
 Playback works on supported desktop and mobile browsers.
 The page remains usable if video cannot load.
 The asset does not introduce an excessive initial-page transfer cost.
 Source recordings and regeneration instructions are documented.
WP-WEB-05 — Download experience and release information architecture
Priority: P1
Size: M
Repositories: Website and application release metadata
Suggested run group: run:web-downloads
Suggested queue: Q2

Make the download experience understandable, reliable and independently verifiable.

Scope
Every supported operating system must have an explicit download path.

The visitor must be able to identify:

Current stable version.
Publication date.
Supported operating systems and architectures.
Installer format.
Approximate file size.
Appropriate installation instructions.
Current signing status.
Release notes.
Checksums.
Known platform-specific limitations.
Previous versions where available.
Operating-system detection may highlight a recommended installer, but must never hide or prevent selection of another installer.

Technical requirements
Treat the approved release manifest or validated release metadata as the canonical source.
Avoid duplicating current release URLs across unrelated source files.
Validate manifest structure before using it.
Define an intentional fallback when release metadata is temporarily unavailable.
Prevent a failed metadata refresh from publishing invalid download links.
Ensure all four current installer formats are represented when available.
Distinguish stable releases from prereleases.
Keep architecture descriptions correct, particularly for universal macOS packages.
Do not silently substitute an unsupported architecture.
Acceptance criteria
 Every displayed installer resolves to the intended release artifact.
 Windows, macOS and Linux remain discoverable regardless of detected platform.
 Version and installer information agree with published release metadata.
 Both languages provide equivalent information.
 Missing or malformed metadata has a tested fallback.
 The visitor can reach checksum verification instructions before installing.
 Automated tests exercise representative future release metadata.
WP-WEB-06 — Platform-specific installation and troubleshooting guides
Priority: P1
Size: M
Repositories: Website and application documentation
Suggested run group: run:web-guides
Suggested queue: Q2

Create high-quality installation and first-use documentation for each supported platform.

Windows guide
Supported Windows versions.
Installer architecture.
Per-user installation behaviour.
Installation location and expected permissions.
Current publisher and signing status.
How to verify the official download source.
Recognition of operating-system security warnings.
Upgrade procedure.
Uninstallation procedure.
Where application data is stored.
How to report an unsuccessful installation.
macOS guide
Supported macOS versions and architectures.
Universal package explanation.
Installation from the DMG.
Current signing and notarization status.
Appropriate, narrowly scoped platform-supported instructions for opening a trusted application.
Intel support limitations, if any.
Application data location.
Upgrades and removal.
Do not recommend globally disabling operating-system security controls or indiscriminately removing trust protections.

Linux guide
AppImage and Debian-package differences.
Executable permission requirements.
System integration requirements.
Distribution-specific prerequisites actually established by testing.
Known WebKitGTK, FUSE or desktop integration considerations where applicable.
Upgrade and removal procedures.
Application data and configuration locations.
Common guide
First launch.
What the bundled engine contains.
Basic output selection.
How to select the destination folder.
How to update the engine.
How to check for an application update.
How to obtain help without sharing personal data.
Acceptance criteria
 Instructions are independently reproducible on the current release.
 Screenshots correspond to the documented operating system and application version.
 English and Russian versions are maintained together.
 Unsupported platforms are not represented as verified.
 Documentation can be updated without editing multiple unrelated copies of the same procedure.
WP-WEB-07 — Search discoverability and structured metadata
Priority: P2
Size: M
Repositories: Website
Suggested run group: run:web-discovery
Suggested queue: Q3

Improve discoverability without introducing misleading marketing or unnecessary analytics infrastructure.

Scope
Audit page titles and descriptions.
Define canonical URLs.
Establish correct English and Russian alternate-language relationships.
Generate and validate the sitemap.
Validate crawler directives.
Add accurate Open Graph and social-preview metadata.
Evaluate appropriate software application structured data.
Ensure application version information remains current.
Produce an appropriate social-sharing image.
Document the relationship between the main site, release pages and source repository.
Restrictions
Do not publish fabricated ratings, testimonials or download counts.
Do not mark unverified features as supported.
Do not generate large numbers of low-value keyword pages.
Do not imply endorsement from yt-dlp or other upstream projects.
Do not use platform names in a way that suggests an official association.
Acceptance criteria
 Canonical links resolve correctly under the actual deployment base path.
 Both language versions have correct discoverability metadata.
 Structured data reflects the real product and licence model.
 Metadata checks are automated where practical.
 Changes do not introduce third-party tracking requests.
WP-WEB-08 — Website accessibility and responsive layout assurance
Priority: P1
Size: M
Repositories: Website
Suggested run group: run:web-quality
Suggested queue: Q2

Extend the application's existing accessibility and quality discipline to the website.

Required coverage
Keyboard-only navigation.
Visible focus indicators.
Correct heading hierarchy.
Landmark structure.
Language declarations.
Meaningful link labels.
Screen-reader names for actionable controls.
Text and interface contrast.
Reduced-motion support.
Responsive layouts.
Browser zoom.
Long Russian strings.
Narrow mobile screens.
Missing image behaviour.
Video fallback behaviour.
Download controls reachable without a pointer.
Verification
Use automated accessibility checks alongside documented manual review. Automated checks alone must not be represented as full conformance certification.

Test representative viewport widths and at least one high-zoom desktop scenario.

Acceptance criteria
 No unresolved critical automated accessibility findings on principal pages.
 Main download workflow is keyboard-accessible.
 Both languages remain usable at narrow widths and high zoom.
 The website respects motion preferences.
 Accessibility regressions are covered by an appropriate CI gate.
 Remaining manual verification limitations are documented.
WP-WEB-09 — Website performance budgets and asset management
Priority: P2
Size: M
Repositories: Website
Suggested run group: run:web-quality
Suggested queue: Q3

Establish a measurable performance baseline and prevent future screenshots, demonstrations and marketing content from progressively slowing the site.

Scope
Measure production output size.
Identify initial HTML, CSS, JavaScript, font and image transfer costs.
Audit third-party resource requests.
Introduce responsive image delivery where appropriate.
Avoid loading full-resolution screenshots unnecessarily.
Load nonessential media on demand.
Prevent layout shifts caused by missing image dimensions.
Evaluate font subsetting and local font delivery.
Maintain a small JavaScript surface appropriate for a static product website.
Acceptance criteria
 Baseline measurements and measurement conditions are recorded.
 Performance budgets are derived from the measured baseline.
 Significant regressions produce actionable CI output.
 New visual assets receive appropriate optimisation.
 No hosted analytics or advertising dependency is introduced.
 Important content remains usable without client-side hydration wherever practical.
WP-WEB-10 — Defensive website security and deployment integrity
Priority: P1
Size: M
Repositories: Website
Suggested run group: run:web-trust
Suggested queue: Q2

Review and improve the defensive configuration of the existing website and its publication process.

This task concerns secure implementation and configuration of project-owned systems, not offensive security testing.

Scope
Inventory external resources deliberately included by the site.
Remove unnecessary third-party dependencies.
Review the supported security controls of the actual hosting provider.
Establish appropriate content security policy configuration where technically supported.
Configure appropriate referrer behaviour.
Ensure external links use safe navigation conventions.
Validate links and release metadata during publication.
Keep build credentials out of generated public assets.
Minimise workflow permissions.
Document the trusted relationship between application release metadata and website builds.
Review dependency update practices.
Ensure approved releases are the only source of public installer links.
Hosting constraints
GitHub Pages and alternative hosting services provide different levels of HTTP response-header control. Document which controls are actually available. Do not claim that an HTML metadata declaration provides every property of an HTTP response header.

Do not migrate hosting solely to satisfy a theoretical checklist item without establishing measurable benefit, operational cost and owner approval.

Acceptance criteria
 Website security configuration is documented with deployment-specific limitations.
 The site does not ship unnecessary third-party executable resources.
 Release metadata is validated before publication.
 Public build artifacts contain no intended private operational configuration.
 Deployment permissions follow least privilege.
 Existing download, localisation and accessibility behaviour remains functional.
WP-WEB-11 — Website content management and administration decision
Priority: P3
Size: S
Repositories: Website
Suggested run group: run:web-content-ops
Suggested queue: Q5

Determine whether Winch actually requires an administrative interface or content management system.

The owner has expressed interest in possible administration capabilities but has not approved introducing a hosted backend.

Investigate four options
Option	Description
A	Continue editing reviewed Markdown, JSON and Astro content directly in Git
B	Introduce a structured content schema with local preview and automated validation
C	Provide a Git-backed editorial interface that produces reviewable repository changes
D	Introduce a hosted administration service or CMS
Evaluation criteria
Actual editing frequency.
Number and technical ability of maintainers.
Translation maintenance burden.
Need for remote editing.
Hosting and administration costs.
Authentication and access-management requirements.
Backup and recovery requirements.
Editorial review and revision history.
Deployment complexity.
Long-term service availability.
Effects on the no-backend product positioning.
Preferred starting assumption
A static website maintained through reviewed source content and a reliable preview process is sufficient until evidence demonstrates otherwise.

Acceptance criteria
 Existing content editing workflow is documented.
 Specific editing problems are identified with examples.
 Alternatives are compared with operating costs and maintenance requirements.
 An architectural recommendation is produced.
 Introduction of a hosted backend remains an explicit owner decision.
Do not implement an administration service as part of this discovery issue.

WP-WEB-12 — Website release previews and deployment recovery
Priority: P2
Size: M
Repositories: Website
Suggested run group: run:web-deploy
Suggested queue: Q3

Design a maintainable, low-cost publication process that makes website changes reviewable before they reach the public site.

Scope
Review production and preview build commands.
Establish reliable local preview instructions.
Generate reviewable static output for pull requests where practical.
Consider safe preview deployment only if supported without exposing privileged credentials to untrusted contributions.
Validate production base paths.
Check navigation, translations, installer links and release metadata.
Document rollback to the previous known-good website revision.
Confirm that website publication failure does not invalidate an otherwise successful application release.
Acceptance criteria
 Website changes can be reviewed without directly editing production.
 Deployment failures are visible and actionable.
 Recovery instructions identify the exact revision and publication mechanism.
 Site publication does not require application runtime access or user-data collection.
 Release metadata remains consistent after a failed deployment and recovery.
19. Product communication, marketing and community development
19.1 Strategic objective
Winch should become a recognisable, trustworthy and approachable desktop application rather than simply a technically capable repository.

The aim is not to manufacture apparent popularity. The aim is to find genuine users, understand their needs, improve their experience and develop an honest relationship with relevant open-source communities.

The project currently has substantially more engineering evidence than adoption evidence. The issue portfolio should preserve that distinction.

WP-GROW-01 — Product positioning and messaging brief
Priority: P1
Size: S
Repositories: Both
Suggested run group: run:positioning
Suggested queue: Q2

Prepare a single product-positioning brief for future website, README, release and community communications.

Required questions
Who is the primary user?
What problem does Winch solve better than a command-line workflow for that user?
What makes the bundled installation valuable?
Which capabilities are genuinely distinctive?
What is the practical meaning of privacy in Winch?
What are the main reasons a user might hesitate to install it?
Which claims can currently be supported by evidence?
Which claims require additional verification?
Required outputs
One-sentence product description.
Short product description of approximately 50 words.
Longer description of approximately 150 words.
Primary audience description.
Secondary audience description.
Five principal product benefits.
Known limitations statement.
Approved terminology list.
Prohibited or misleading claims list.
English and Russian versions.
Candidate positioning
Winch is a free, open-source desktop application that makes permitted video and audio downloads approachable without requiring users to install and maintain command-line dependencies separately.

The existing tagline may be retained:

Pull videos in. Keep them.

This candidate is a starting point, not a requirement to replace working branding.

Acceptance criteria
 Claims agree with current application behaviour.
 No suggestion of upstream endorsement exists without explicit permission.
 The bundled engine is described accurately.
 No unsupported promise of universal website compatibility exists.
 Both language versions have been reviewed for natural wording.
 Website and README maintainers have a common messaging reference.
WP-GROW-02 — Independent early-user validation programme
Priority: P1
Size: M
Repositories: Application and project documentation
Suggested run group: run:user-validation
Suggested queue: Q2

Establish a lightweight programme to obtain genuine external feedback without adding application telemetry.

Initial recruitment objective
Seek approximately 20 independent participants across supported operating systems. This is a target, not a completion claim or guarantee.

Include people with different levels of technical familiarity:

Users who have never used yt-dlp.
Users familiar with desktop download applications.
Existing command-line users interested in a graphical workflow.
Russian-speaking users.
English-speaking users.
Users of Windows, Linux and macOS.
Standard task sequence
Find the official website.
Identify the application purpose.
Identify the correct installer.
Install the application.
Launch it without personal assistance.
Preview authorised demonstration content.
Choose an output preset.
Complete the operation.
Find the resulting file.
Close and reopen the application.
Locate the result in history.
Explain anything confusing or unexpected.
Feedback questions
What did you expect before launching Winch?
What was the most confusing step?
Did anything make you hesitate to install it?
Did the first operation succeed?
Would you use the application again?
What would you otherwise use?
Which one missing capability matters most?
Privacy requirements
Participation must be voluntary.
No automatic collection of application usage.
No collection of personal media histories.
Publish anonymised summaries rather than identifiable participant details unless explicitly authorised.
Obtain permission before publishing quotes or screenshots supplied by participants.
Keep contact details outside publicly accessible project issues.
Acceptance criteria
 A reusable testing script exists.
 A consent-aware feedback collection method exists.
 A documented way of aggregating results exists.
 A first recruitment message has been prepared for owner review.
 Actual responses and participation counts are recorded separately from recruitment targets.
 Observed problems can be converted into reproducible GitHub issues.
The agent may prepare the programme autonomously. Contacting individuals or publishing invitations under the owner's identity requires explicit authority.

WP-GROW-03 — Privacy-preserving adoption scorecard
Priority: P2
Size: S
Repositories: Project documentation
Suggested run group: run:growth-evidence
Suggested queue: Q3

Define an economical way to understand whether the project is growing.

Suggested measures
Metric	Interpretation	Limitation
GitHub stars	Repository interest	Not usage
GitHub referrals	Discovery sources	Limited retention and access
Release asset downloads	Distribution activity	Includes automated activity
Independent installation confirmations	Evidence of installation	Voluntary sample
Successful first-use confirmations	Evidence of activation	Volunteer bias
Repeat-use confirmations	Evidence of continuing value	Not representative of all users
External issues	Community participation	Can increase with quality problems
Feature-request clusters	Possible demand	Self-selecting respondents
External contributions	Community health	Depends on contribution accessibility
Median resolution time for confirmed regressions	Maintenance effectiveness	Sample size matters
Requirements
Define each metric precisely.
Record its limitations.
Identify the person or process maintaining it.
Avoid linking anonymous website visits to application installation identities.
Avoid introducing application identifiers solely for measurement.
Keep the maintenance burden appropriate for a single owner.
Do not infer active users by dividing installer download counts.
Acceptance criteria
 A monthly scorecard template exists.
 Current available baseline values are recorded with dates and sources.
 Unknown values remain explicitly unknown.
 Metrics can be maintained through existing project services where possible.
 Reporting overhead is documented and proportionate.
WP-GROW-04 — Public launch preparation and communication kit
Priority: P2
Size: M
Repositories: Both
Suggested run group: run:launch-kit
Suggested queue: Q3

Prepare reusable materials for appropriate community introductions and software directory submissions.

Deliverables
Current application logo in suitable formats.
Short and long product descriptions.
Concise feature list.
Supported operating systems.
Current installer links.
Honest signing-status explanation.
Privacy summary.
Licence summary.
Official source repository links.
Current screenshots.
Product demonstration link.
Maintainer contact route.
Known limitations.
Frequently asked questions.
English and Russian introduction drafts.
Acceptance criteria
 Materials are reusable without manually replacing version-specific links throughout every document.
 Descriptions accurately correspond to the current release.
 Screenshots and demonstration content are authorised for redistribution.
 No competitor is disparaged or misrepresented.
 No endorsement, ranking or popularity claim is fabricated.
 Owner can review all proposed public communications before publication.
WP-GROW-05 — Community distribution experiments
Priority: P2
Size: M
Repositories: Project documentation and website
Suggested run group: run:distribution-experiments
Suggested queue: Q3–Q4

Design small, repeatable experiments to determine where interested users can be found.

Potential audiences
Russian-language desktop software communities.
English-language open-source application communities.
Linux desktop communities.
Privacy-oriented software communities where relevant.
Rust and Tauri engineering communities.
Relevant software recommendation directories.
Communities interested in accessibility and local-first applications.
Experiment record
Each experiment must contain:

Audience hypothesis.
Reason the application is relevant.
Community rules and posting expectations.
Approved message.
Date and channel.
Observable response.
Useful questions or objections.
Confirmed new feedback or installations.
Follow-up decision.
Conduct requirements
No mass posting.
No automated unsolicited outreach.
No artificial star generation.
No fabricated recommendations.
No impersonation of ordinary users.
No attempt to circumvent moderation rules.
Disclose the relationship to the project in promotional communications.
Do not announce unsupported functionality.
Acceptance criteria
 At least two distinct audience hypotheses are documented.
 Draft introductions are audience-specific.
 The owner has a clear review and publication workflow.
 Observations can inform product and documentation priorities.
 Channel performance is evaluated using actual evidence, not assumed audience size.
This is an owner-assisted work package. The preparation task may be completed independently of the eventual publishing and observation tasks.

WP-GROW-06 — Software directory and distribution listing readiness
Priority: P3
Size: M
Repositories: Application and website
Suggested run group: run:directory-readiness
Suggested queue: Q4

Evaluate suitable software discovery services and package distribution channels.

Candidate categories
Open-source application directories.
Desktop software catalogues.
Alternative application directories.
Linux distribution and packaging communities.
Appropriate Windows package distribution channels.
Appropriate macOS distribution channels.
Evaluation requirements
Submission and ongoing maintenance requirements.
Licence compatibility.
Publisher identity requirements.
Signing requirements.
Package ownership and update responsibility.
Availability of an appropriate stable update mechanism.
Compatibility with bundled components.
Support for the application's engine-update architecture.
Costs.
Support implications.
Acceptance criteria
 A small, ranked shortlist exists.
 Each shortlisted channel has a documented submission procedure.
 Distribution-specific limitations are identified.
 No listing creates an unsupported claim of official partnership.
 Accounts, signed agreements or third-party payments require owner approval.
Do not create a separate permanent packaging pipeline for every possible distribution channel before validating demand and maintenance capacity.

20. Relationship with yt-dlp and the upstream ecosystem
20.1 Strategic intent
Winch should become an exemplary downstream graphical application within the yt-dlp ecosystem.

A constructive relationship with yt-dlp maintainers may eventually improve technical compatibility, documentation, credibility and discoverability.

The long-term ambition may include being recognised or listed as a well-maintained graphical frontend. Any stronger relationship, recommendation, partnership, use of an upstream brand or description such as official or semi-official requires explicit upstream approval.

Recognition is an external outcome. It cannot be guaranteed by a development assignment.

The immediate objective is to become a downstream project that upstream maintainers would be comfortable interacting with.

WP-UP-01 — Document the upstream integration contract
Priority: P1
Size: M
Repositories: Application
Suggested run group: run:upstream-contract
Suggested queue: Q2

Document exactly how Winch depends on the publicly supported behaviour of yt-dlp.

Scope
Supported executable selection and version expectations.
Command construction responsibilities.
Machine-readable metadata consumption.
Progress event interpretation.
Output file discovery.
Process completion and cancellation semantics.
Expected output and error categories.
Bundled runtime integration.
Engine update behaviour.
Assumptions that rely on undocumented upstream behaviour.
Compatibility handling when fields are missing or changed.
Required output
Produce a concise integration contract and identify which parts are guaranteed public interfaces, which parts are observed behaviour and which are local compatibility workarounds.

Each significant compatibility workaround must have:

A documented reason.
A relevant test fixture or test case.
An explanation of when it may be removed.
An upstream issue or documentation reference where available.
Acceptance criteria
 The boundary between Winch and yt-dlp is understandable to a contributor without reading the entire application.
 Fragile assumptions are explicitly identified.
 Compatibility fixtures have documented provenance and contain no private content.
 New engine integration changes have an identified place for regression tests.
 The contract does not require an undocumented guarantee from upstream.
WP-UP-02 — Upstream compatibility and regression reporting discipline
Priority: P2
Size: M
Repositories: Application and project documentation
Suggested run group: run:upstream-contract
Suggested queue: Q2–Q3

Establish a repeatable process to distinguish Winch defects from engine defects and platform service changes.

Classification categories
Winch application defect.
Winch packaging or engine resolution defect.
Winch integration assumption no longer valid.
Upstream engine regression.
Unsupported operation.
Platform-side availability or policy change.
Local configuration problem.
Insufficient evidence.
Reporting standard
Before proposing an upstream report:

Confirm the current relevant upstream version.
Confirm the observed behaviour independently of irrelevant Winch components where practical.
Record the supported operation and expected outcome.
Reduce the description to a clear, reproducible case using authorised public or owned test content.
Remove personal information, cookies, account information and unrelated logs.
Check the upstream project's current reporting requirements and relevant existing reports.
Prepare a concise report for maintainer review.
Acceptance criteria
 A reusable triage procedure exists.
 Maintainers can distinguish downstream and upstream ownership.
 User-support templates explain what evidence is useful.
 Private user materials are not copied into upstream reports.
 Upstream reports are drafted according to current project expectations.
Do not forward ordinary Winch support requests directly to upstream maintainers.

WP-UP-03 — Upstream-friendly interoperability test fixtures
Priority: P2
Size: M
Repositories: Application
Suggested run group: run:upstream-compat
Suggested queue: Q3

Maintain a small, representative set of compatibility tests for the publicly supported engine behaviour Winch consumes.

Coverage
Metadata with optional and missing fields.
Multiple supported media output types.
Playlist entries.
Progress and completion events.
Output paths with non-ASCII characters.
Expected process termination.
Cancellation.
Known error categories.
Multiple engine versions where practical.
Updated-engine versus bundled-component layout.
Requirements
Prefer local, controlled fixtures.
Avoid relying on a live third-party website for ordinary pull-request gates.
Separate deterministic compatibility checks from periodic live integration smoke checks.
Keep recorded material appropriately licensed and sanitised.
Make fixture updates reviewable.
Record the engine versions represented.
Acceptance criteria
 A change in an engine-facing assumption produces a meaningful local failure.
 Fixtures are small, understandable and documented.
 A future contributor can update fixtures without rewriting unrelated tests.
 Upstream-facing compatibility decisions are supported by evidence.
WP-UP-04 — Constructive outreach to the yt-dlp community
Priority: P2
Size: S
Repositories: Project documentation
Suggested run group: run:upstream-relations
Suggested queue: Q3–Q4
Execution mode: Owner approval required for communication

Prepare a respectful, technically informed introduction to the relevant yt-dlp community channel.

Prerequisites
Current release is independently usable on the advertised platforms.
Source and licensing documentation are accurate.
The relationship between Winch and yt-dlp is described honestly.
Appropriate support and issue-routing procedures exist.
Upstream integration assumptions are documented.
Public project pages contain no unsupported suggestion of endorsement.
Research requirements
Review the upstream project's current official documentation, contribution guidance, discussion channels, frontend listing policy if any, and stated expectations for downstream projects.

Do not use a bug report as a substitute for a promotional announcement.

Proposed initial communication
Hello. I maintain Winch, an independent open-source desktop frontend built around yt-dlp for Windows, macOS and Linux. The project includes a bundled engine, a persistent queue and English and Russian interfaces. We are working to keep our integration compatible with publicly supported yt-dlp behaviour and to ensure application-specific support requests remain with us.

I would appreciate guidance on any preferred practices for maintaining a graphical frontend, reporting genuine upstream regressions and documenting the relationship with yt-dlp. If there is an existing community-maintained directory of graphical frontends, I would also be interested in understanding its inclusion requirements.

Thank you for maintaining yt-dlp.

The final message should be adapted to the actual communication channel and its current rules.

Acceptance criteria
 Current relevant upstream guidance is referenced.
 The proposed communication is concise and respectful.
 The message seeks technical guidance or an appropriate listing, not an entitlement to endorsement.
 The owner approves the final communication and identity used.
 Any response or lack of response is recorded accurately.
 No partnership claim is published without explicit, recorded permission.
The issue may reach Done when the approved communication has been performed and the outcome recorded. An upstream response is not a required result under Winch's control.

WP-UP-05 — Small, useful upstream contribution opportunities
Priority: P3
Size: S–M
Repositories: Project documentation and approved external contributions
Suggested run group: run:upstream-contribution
Suggested queue: Q4–Q5

Identify opportunities for Winch maintainers to contribute back to dependencies in a way that creates independent value for upstream users.

Appropriate candidates
Corrections to inaccurate documentation encountered during integration.
Small clarifications to documented machine-readable interfaces.
Reproducible compatibility reports.
Focused regression tests for confirmed functional behaviour.
Translation or documentation contributions where explicitly welcomed.
Requirements
Follow each upstream project's contribution rules.
Avoid submitting unrelated Winch promotional material.
Keep contributions small and independently useful.
Do not assume acceptance.
Do not submit generated contributions without maintainer review and validation.
Respect any applicable contribution licence or authorship requirements.
Acceptance criteria
 A contribution opportunity is supported by an observed technical need.
 No existing equivalent contribution is knowingly duplicated.
 The proposed contribution is narrow and reviewable.
 The owner approves external submission.
 The outcome is recorded separately from any marketing objective.
WP-UP-06 — Formal relationship and recognition decision record
Priority: P4
Size: S
Repositories: Project documentation
Suggested run group: run:upstream-relations
Suggested queue: Q6

If a constructive upstream relationship has developed, document whether any more formal recognition is appropriate and available.

Possible outcomes include:

Winch remains an independent downstream frontend.
Winch is included in an appropriate community-maintained frontend directory.
Winch is referenced in an upstream resource under agreed wording.
The projects establish a documented technical contact or integration arrangement.
No change is desired by upstream maintainers.
All are legitimate outcomes.

Acceptance criteria
 Any proposed public wording is supported by explicit permission.
 Name and logo usage follows applicable upstream policies.
 The independence of Winch support and distribution responsibilities is clear.
 The project does not describe itself as official, endorsed, recommended or semi-official without the specific authorisation required for that claim.
This task should remain conditional rather than creating repeated unsolicited requests for recognition.

21. Financial sustainability and ownership decisions
21.1 Programme objective
Understand the cost of maintaining Winch and identify proportionate ways to sustain the project without compromising its open-source character or creating unnecessary commercial infrastructure.

Financial sustainability is a legitimate concern even if the owner never intends to create a commercial company.

WP-BIZ-01 — Annual operating-cost inventory
Priority: P2
Size: S
Repositories: Project documentation
Suggested run group: run:sustainability
Suggested queue: Q3

Document the actual and potential costs of operating the project.

Categories
GitHub Actions and artifact storage.
Website hosting.
Domain registration, if applicable.
macOS build infrastructure.
Windows signing certificates or signing services.
Apple Developer Program membership.
Physical testing devices.
Design and marketing assets.
Development tooling.
AI-assisted development expenditure.
Dependency and release infrastructure.
Owner time and maintenance commitments.
Contingency expenditure for unexpected upstream changes.
Required deliverables
Prepare three operating scenarios:

Scenario	Description
Minimum	Existing free infrastructure, unsigned distribution, existing available hardware
Sustainable	Signing, appropriate testing infrastructure, modest operating expenditure
Growth	Expanded testing infrastructure, additional distribution channels and funded maintenance
Record the following for each cost:

Whether it is recurring or one-time.
Current verified price and currency.
Source and date of pricing information.
Whether the cost is mandatory or optional.
What project outcome the expenditure enables.
What happens if the expenditure is not approved.
Available free or lower-cost alternatives.
Do not invent prices. Where a provider requires a quotation, record Quotation required.

Acceptance criteria
 Current operating costs are distinguished from hypothetical future expenditure.
 Each expenditure has a documented justification.
 A zero-additional-expenditure operating model is documented.
 Certificate renewal costs are included separately from initial costs.
 No subscription is purchased or activated by the planning agent.
 The owner can understand the consequences of each spending decision without researching the entire infrastructure independently.
WP-BIZ-02 — Voluntary financial support feasibility
Priority: P3
Size: S
Repositories: Application documentation and website
Suggested run group: run:sustainability
Suggested queue: Q5
Decision gate: Owner approval

Evaluate whether voluntary donations or sponsorship would be appropriate for Winch.

The project must remain usable without payment, registration, sponsorship or subscription.

Research scope
GitHub Sponsors eligibility and suitability.
Other appropriate donation mechanisms available to the owner.
Geographic and payment-provider restrictions.
Administrative and tax implications requiring professional advice.
Transaction fees.
Public disclosure requirements.
Privacy implications for contributors.
Maintenance effort.
Relationship between funding and project independence.
Product constraints
No paid feature restrictions.
No advertising network integration.
No donation prompts on application startup.
No interference with downloads.
No mandatory user accounts.
No collection of payment data inside Winch.
No automatic navigation to donation pages.
Acceptance criteria
 A recommendation is documented, including the option of doing nothing.
 Eligibility has been checked against current provider requirements.
 A potential funding objective is identified, such as code signing or test hardware.
 Proposed website and README placement is nonintrusive.
 No donation account, financial relationship or payment integration is created without owner approval.
WP-BIZ-03 — Project ownership and continuity documentation
Priority: P2
Size: M
Repositories: Project documentation
Suggested run group: run:continuity
Suggested queue: Q4

Reduce the operational risk associated with a project maintained primarily by one owner and multiple independently operating development agents.

Scope
Document:

Repository ownership.
Website deployment ownership.
Release authority.
Package publication authority, if applicable.
Third-party infrastructure dependencies.
Required account categories.
Account recovery responsibility.
Certificate renewal responsibility.
Dependency-source maintenance responsibility.
Emergency release procedures.
Procedures for temporarily suspending releases.
Procedures for retiring an unsupported platform.
Procedures for returning to maintenance after a prolonged absence.
Public documentation must describe roles and procedures, not private account information.

The owner may maintain a separate private inventory of sensitive administrative details outside the public repositories.

Acceptance criteria
 A future trusted maintainer can identify the systems required to operate Winch.
 Public documentation contains no secrets or private recovery information.
 The procedure for producing an emergency release is documented.
 The procedure for responding to unavailable upstream dependencies is documented.
 The distinction between owner-only operations and agent-authorised operations is explicit.
 The project has a documented maintenance-only operating mode.
WP-BIZ-04 — Define long-term project success criteria
Priority: P2
Size: S
Repositories: Project documentation
Suggested run group: run:product-evidence
Suggested queue: Q3

Establish what would make Winch successful from the owner's perspective, independent of whether the project eventually generates revenue.

Evaluate the following possible objectives:

A trustworthy personal and community utility.
A respected open-source project.
A strong technical portfolio project.
A sustainable donation-supported application.
A recognised independent graphical frontend within the yt-dlp ecosystem.
A project capable of attracting external contributors.
A product with independently demonstrated recurring usage.
The planning agent must not choose a commercial direction on behalf of the owner.

Acceptance criteria
 Technical success and adoption success are defined separately.
 Sustainable maintenance effort is included as a success criterion.
 Financial success is optional rather than assumed.
 Proposed measurable indicators are compatible with the project's privacy commitments.
 Unresolved strategic choices are represented as owner decisions rather than implementation commitments.
22. Annual programme sequencing and development capacity
22.1 Fundamental scheduling rule
The programme is intended to cover approximately twelve months. It is not a contractual promise to deliver every issue during that period.

The project has one primary owner, and each additional feature creates continuing maintenance, testing, translation, documentation and support obligations.

The planning agent must therefore create a backlog that is more comprehensive than the committed release schedule.

The distinction between the two must remain visible on the project board.

Classification	Meaning
Committed	Approved for an upcoming delivery cycle, with dependencies and capacity understood
Planned	Expected to be considered within the indicated development period
Candidate	Potential work subject to product evidence or available capacity
Conditional	Requires funding, owner approval, upstream cooperation or another external event
Research	Produces evidence or a decision, not necessarily implementation
Recurring	Maintenance activity repeated at a defined interval
Excluded	Not permitted under the current project direction
Creating an issue does not automatically make it committed work.

22.2 Queue structure
The project shall maintain ordered execution queues in addition to the ordinary Kanban status.

A queue answers when the work should be considered.

A status answers what is currently happening to the work.

A priority answers how important the work is relative to other work.

A milestone answers which release or programme outcome the work belongs to.

A run group answers which related issues may be executed together by a single development agent.

These concepts must not be collapsed into one field.

Queue	Working name	Primary purpose	Indicative period
Q0	Immediate continuity	Prevent current operational or release-blocking failures	December 2026 – January 2027
Q1	Stabilise the foundation	Runtime reliability, regression coverage and real desktop confidence	January – February 2027
Q2	Architecture and maintainability	Establish durable interfaces, test infrastructure and maintainable pipelines	February – April 2027
Q3	Public readiness	Improve onboarding, documentation, website, support and distribution readiness	April – June 2027
Q4	Product growth	Deliver selected improvements supported by evidence	June – September 2027
Q5	Expansion and optimisation	Evidence-driven product depth, distribution and sustainability	September – November 2027
Q6	Annual hardening	Compatibility review, stabilisation, documentation and next-year planning	November – December 2027
Backlog	Unscheduled	Valid future ideas without a current execution commitment	No date
Conditional	External dependency	Work requiring an approval or external event	No automatic date
The indicated periods overlap intentionally. Documentation, security maintenance, desktop verification and dependency continuity must continue throughout the year.

A Q3 website improvement may legitimately occur during Q1 if needed to resolve an installation problem. A Q1 architectural task may move to Q2 if a smaller prerequisite is discovered.

The planning agent should preserve the reasoning for significant queue changes.

22.3 Q0 — Immediate continuity
Objective
Ensure the project remains capable of producing trustworthy releases and maintaining functioning installations.

Work categories
macOS FFmpeg source continuity.
Intel support decision and fallback policy.
Runtime engine update integrity.
Update failure recovery.
Update timeout and concurrency handling.
Verification that current release infrastructure still operates.
Confirmation of current project state and authoritative documentation.
Existing issue #26 planning supersession.
Identification of any currently broken release gates.
Exit conditions
 No known date-dependent release blocker is left without a documented and accepted continuity strategy.
 The runtime updater cannot activate an improperly verified downloaded candidate under the supported workflow.
 Failed engine updates preserve a working installation in the tested failure scenarios.
 Critical regression coverage exists.
 The release owner understands any remaining platform limitation.
 The next maintenance release has explicit scope and acceptance requirements.
Scheduling constraint
Do not allow architecture beautification, marketing work or large feature development to displace unresolved critical continuity problems.

22.4 Q1 — Stabilise the foundation
Objective
Make the existing product dependable before expanding the product surface.

Work categories
Real Windows desktop verification.
Real macOS desktop verification.
Linux installation and upgrade verification.
Queue persistence and interruption recovery.
Filesystem and output collision behaviour.
Platform-specific path compatibility.
Engine lifecycle and version handling.
Settings migration and invalid-state recovery.
History integrity.
Error classification and recovery behaviour.
Installation documentation.
Regression test inventory.
Initial performance baselines.
Initial dependency and licence inventories.
Exit conditions
 Critical user journeys have an evidence record.
 Desktop testing limitations are accurately classified.
 Known data-loss risks have been investigated and resolved or explicitly accepted.
 Error paths receive meaningful test coverage.
 Existing behaviour is characterised before substantial refactoring begins.
 New regressions have a documented reporting and triage path.
22.5 Q2 — Architecture and maintainability
Objective
Reduce the cost and risk of future development.

Work categories
Executable architecture inventory.
Rust module responsibilities.
Frontend state ownership.
Queue and engine contracts.
Typed frontend/backend communication.
Settings and persistence boundaries.
Error model consistency.
Test fixture organisation.
Shared application and website metadata.
Dependency maintenance procedure.
Pipeline decomposition and readability.
Reusable build and verification scripts.
Reproducible development environment documentation.
Contributor onboarding.
Exit conditions
 Major architectural responsibilities are documented.
 The highest-cost coupling has been addressed through bounded changes.
 New contributors can execute ordinary verification commands from a clean checkout.
 Pipeline responsibilities are understandable without reading one monolithic workflow from beginning to end.
 Architecture changes preserve covered runtime behaviour.
 No large rewrite was undertaken without an explicit decision record.
22.6 Q3 — Public readiness
Objective
Make Winch easy to discover, understand, install, evaluate and report problems with.

Work categories
Application onboarding.
Contextual help.
Diagnostic report export.
Improved installation documentation.
README restructuring.
Updated product screenshots.
Demonstration media.
Website information architecture.
English and Russian marketing copy.
Accessibility and mobile website verification.
Download selection and release information.
Privacy-preserving distribution measurement.
Independent tester recruitment.
Establishment of a feedback process.
Initial upstream community participation preparation.
Exit conditions
 A visitor can quickly identify the product and supported platforms.
 Download links and installer information correspond to the current release.
 Installation requirements and limitations are visible before installation.
 Screenshots correspond to the actual product.
 Users have a practical way to submit useful, deliberately shared feedback.
 The product's independent relationship with upstream software is represented accurately.
 Claims on the website are supported by current evidence.
22.7 Q4 — Product growth
Objective
Develop the most valuable new capabilities without weakening the reliability foundation.

Candidate categories
Subtitle support.
Higher-resolution output where compatible.
Bandwidth controls.
Additional browser compatibility where appropriate.
Improvements to playlist selection.
Improved output organisation.
User-requested format improvements.
Additional accessibility and keyboard refinements.
Distribution-channel experiments.
Appropriate upstream contributions.
Entry conditions for individual features
Every implementation candidate requires:

A clear problem statement.
Evidence or an explicit owner decision.
A bounded first version.
A maintenance-cost assessment.
Compatibility implications.
A testing strategy.
A documentation and localisation strategy.
A decision about the default behaviour.
Exit conditions
 Selected features address explicit user outcomes.
 Existing presets and ordinary workflows remain understandable.
 No newly introduced feature requires unnecessary remote infrastructure.
 New persistent data is migration-tested.
 New engine capabilities are feature-detected where necessary.
 Each feature has a clear fallback when upstream support is absent.
22.8 Q5 — Expansion and optimisation
Objective
Improve measured bottlenecks and investigate sustainable expansion.

Work categories
Performance improvements justified by measurements.
Installer-size investigation.
Startup and memory improvements.
Large-history and large-queue responsiveness.
Package distribution experiments.
Signing feasibility and approved implementation.
Community contribution improvements.
Website distribution experiments.
Additional localisation based on demonstrated demand.
Funding and sustainability decisions.
Upstream integration opportunities.
Exit conditions
 Performance improvements include comparable before-and-after evidence.
 Optimisation did not compromise correctness or accessibility.
 New distribution channels have an identifiable maintenance owner.
 Expensive or complex operating commitments have received explicit approval.
 Speculative features have not displaced high-value maintenance work.
22.9 Q6 — Annual hardening
Objective
Consolidate the year's development and establish an accurate starting point for the following year.

Work categories
Full supported-platform compatibility review.
Dependency continuity review.
Licence and corresponding-source review.
Application and website security maintenance review.
Release rehearsal.
Performance comparison against earlier baselines.
Architecture documentation reconciliation.
Test coverage and reliability review.
Removal of obsolete documentation and dead code where justified.
Website claim and screenshot review.
User feedback synthesis.
Review of outstanding owner decisions.
Evaluation of stable-release readiness.
Preparation of the next annual roadmap.
Exit conditions
 The repository accurately represents implemented behaviour.
 Outstanding important limitations are visible and prioritised.
 Release infrastructure has a documented maintenance path.
 Future dependency deadlines are recorded before becoming emergencies.
 Deferred work has been reconsidered rather than blindly carried forward.
 A next-year programme can be prepared from real evidence.
23. Proposed annual release train
23.1 Release model
The release train is a planning tool. It is not permission for the planning agent to publish releases.

Before creating versioned milestones, inspect current application versions, existing tags, open release work and the current release policy.

If development has advanced beyond the supplied v0.1.4 baseline, preserve the work that has already happened and rebase the following sequence accordingly.

Do not create milestones with versions that have already been released.

Proposed release themes
Indicative release	Theme	Principal outcome	Target period	Commitment
v0.1.5	Reliability and continuity	Preserve working installations and platform build continuity	Dec 2026 – Jan 2027	Near-term candidate
v0.1.6	Desktop confidence	Address compatibility findings and recovery defects	Jan – Feb 2027	Conditional maintenance release
v0.2.0	Stable public foundation	Verified core workflows, installation clarity and supportability	Feb – Apr 2027	Proposed milestone
v0.2.x	Maintenance	Compatibility and regression fixes	As required	Reserved range
v0.3.0	Architecture and usability	Deliver selected maintainability and user-facing improvements	Apr – Jun 2027	Proposed milestone
v0.4.0	Product depth	Deliver the highest-value validated feature group	Jun – Aug 2027	Candidate
v0.5.0	Distribution and maturity	Improve measured distribution, trust and performance constraints	Sep – Oct 2027	Candidate
Hardening release	Stability and compatibility review	Consolidate the year's changes	Nov – Dec 2027	Proposed milestone
v1.0.0	Stable product declaration	Only if the stable-release criteria are met	Not date-bound	Decision gate
The suggested sequence is intentionally conservative relative to the six historical releases produced in twelve days.

Where two release themes can be delivered together safely, combine them rather than manufacture an unnecessary release.

An architecture improvement does not require a standalone application release unless users receive an observable improvement or a maintenance release is otherwise justified.

23.2 Milestone creation rules
Create concrete GitHub milestones only where they provide useful coordination.

Prefer:

One active maintenance release milestone.
One next feature or public-readiness milestone.
One subsequent release candidate milestone where there is sufficient evidence.
Non-versioned programme milestones or planning fields for longer-term work.
Avoid maintaining six speculative version milestones with arbitrary assignments solely to make the roadmap look complete.

GitHub milestones are repository-specific. For work spanning both repositories:

Create matching coordination identifiers where necessary.
Use a shared Project field for the cross-repository release theme.
Link website support work to the application release it accompanies.
Do not imply that the website has the same software version as the desktop application unless that is already an intentional versioning policy.
Each release milestone description must include:

Release objective.
Intended audience benefit.
Required work packages.
Explicit non-goals.
Release blockers.
Required verification level.
Dependencies on external resources.
Expected documentation changes.
Release owner.
Conditions under which scope may be reduced.
23.3 Release scope control
A release must distinguish between required and optional scope.

Required scope
Work necessary to satisfy the release's stated objective.

Optional scope
Independent improvements that may be included only if they are complete and do not delay or destabilise the required scope.

Excluded scope
Work intentionally deferred to keep the release reviewable.

Release-blocker rules
The following normally block a release:

Confirmed data loss or destructive file handling.
Inability to launch on a supported platform.
A broken automatic or manual migration required by the release.
A failure of a required installer pipeline.
Missing integrity verification for a required bundled component.
Unresolved licensing incompatibility.
A release manifest inconsistent with published artifacts.
A confirmed regression in the core download workflow.
A privacy regression involving sensitive user information.
A release process that cannot establish the identity and provenance of its inputs.
The following do not automatically block an otherwise appropriate maintenance release:

A deferred optional feature.
An unapproved certificate purchase.
A postponed community campaign.
An internal cleanup unrelated to the release.
A speculative optimisation without supporting measurements.
Any exception to a release blocker must be explicitly approved by the owner and documented. Do not describe a failing required gate as successful.

23.4 Release preparation issue template
For each approved application release, create a coordination issue containing the following structure.


# Release: <version> — <theme>

## Objective
What user or operational outcome justifies this release?

## Previous release
- Version:
- Tag:
- Release URL:
- Known relevant limitations:

## Required scope
- [ ] #...

## Optional scope
- [ ] #...

## Explicitly excluded scope
- ...

## Release blockers
- [ ] All known release-blocking defects resolved or explicitly dispositioned
- [ ] Dependency and licence requirements satisfied
- [ ] Required verification evidence attached

## Application verification
- [ ] Frontend tests
- [ ] Frontend typecheck and production build
- [ ] Rust tests
- [ ] Clippy
- [ ] Relevant integration and regression tests
- [ ] Application metadata and version consistency
- [ ] Localisation consistency

## Packaging verification
- [ ] Linux AppImage
- [ ] Linux Debian package
- [ ] Windows NSIS installer
- [ ] macOS universal DMG
- [ ] Packaged engine health and compatibility
- [ ] Artifact names, versions, sizes and checksums

## Desktop verification
- [ ] Required Linux scenarios recorded
- [ ] Required Windows scenarios recorded
- [ ] Required macOS scenarios recorded
- [ ] Outstanding verification gaps documented

## Release documentation
- [ ] Changelog
- [ ] Installation and upgrade instructions
- [ ] Known limitations
- [ ] Third-party notices
- [ ] Screenshots updated if necessary
- [ ] Compatibility information updated

## Publication preparation
- [ ] Release rehearsal successful
- [ ] Final merged commit identified
- [ ] Owner release approval recorded
- [ ] Required CI runs successful

## Post-publication verification
- [ ] Release page accessible
- [ ] All four installer assets accessible and non-empty
- [ ] Published checksums verified
- [ ] Update manifest matches release
- [ ] Website references correct version and downloads
- [ ] English and Russian pages checked
- [ ] Previous release status updated where appropriate

## Recovery
- Procedure for suspending a problematic release:
- Procedure for publishing a corrective release:
- Location of last known-good release:

## Evidence
- Pull requests:
- CI runs:
- Verification report:
- Release URL:
- Follow-up issues:
Do not require a website redesign or a complete manual desktop certification exercise for every trivial release. Determine the required verification scope explicitly from the release risk.

23.5 Stable release readiness — criteria for v1.0.0
The project must not declare v1.0.0 solely because a year has elapsed or because a particular number of features exists.

Create a distinct strategic decision issue for stable-release readiness.

Proposed readiness criteria
Product
 Core functionality is understandable without external technical assistance.
 Supported workflows have well-understood limitations.
 Important errors offer meaningful recovery actions.
 Existing independent user feedback has been reviewed and dispositioned.
 Product claims are accurate and supportable.
Reliability
 No unresolved critical data-loss defect is known.
 No recurring critical installation or startup failure is outstanding.
 Settings, queue and history upgrades have a tested compatibility policy.
 Engine update recovery has been validated.
 Core supported-platform workflows have independent runtime evidence.
 Several ordinary maintenance cycles have completed without structural release failures.
Architecture
 Important component interfaces are documented.
 The application can be maintained without relying on undocumented knowledge held by one agent.
 High-risk behaviour is covered by appropriate regression and integration tests.
 Performance characteristics are measured and acceptable for the intended use.
Distribution
 All advertised distribution formats have a sustainable build path.
 Supported operating-system versions are accurately documented.
 Signing status and installation limitations are transparent.
 Release publication and recovery procedures have been exercised.
 Third-party licence and source-distribution obligations have been reviewed.
Community
 Users can report problems through a maintained channel.
 Contributors can understand how to build and test the application.
 Upstream relationships are accurately represented.
 The project has an achievable maintenance model.
A decision to remain on v0.x at the end of the programme is an acceptable outcome if the stable-release criteria are not met.

24. Recurring maintenance programme
24.1 General rules
Not all project work should be represented as a one-time feature milestone.

Create a small set of recurring maintenance definitions with ownership, frequency, evidence requirements and escalation rules.

Do not generate fifty-two nearly identical weekly issues in advance.

Use a reusable issue template, an approved project automation mechanism, or a single maintenance tracker with dated checklists. If automatic issue creation would require workflow changes, create an implementation issue rather than changing workflows during this planning assignment.

Recurrence	Activity	Evidence
Weekly	Review incoming reports and compatibility symptoms	Triage notes and linked issues
Weekly	Review urgent upstream dependency changes	Relevant upstream references and decisions
Every two weeks	Review Ready queue and stale blockers	Updated board fields
Monthly	Review dependency maintenance requirements	Maintenance report or linked PRs
Monthly	Review release infrastructure reliability	CI reliability summary
Monthly	Review application and website content freshness	Exceptions or completed checklist
Monthly	Review feedback and recurring user problems	Product evidence summary
Quarterly	Review architecture and technical debt	Short architecture decisions and issue updates
Quarterly	Review supported desktop platforms	Updated compatibility evidence
Quarterly	Review licences and dependency distribution obligations	Updated inventory or confirmation
Quarterly	Review website accessibility, performance and download paths	Verification results
Quarterly	Review maintenance expenditure and operating commitments	Cost summary
Twice yearly	Review privacy commitments against actual behaviour	Updated privacy inventory
Twice yearly	Review disaster recovery and release continuity	Recorded rehearsal or documented gap
Annually	Reconcile roadmap, product direction and stable-release readiness	Annual review document
These are review frequencies, not instructions to release new versions or change dependencies at every interval.

WP-MAINT-01 — Dependency health and compatibility review
Priority: P1
Size: S recurring
Suggested run group: run:dependency-maintenance
Suggested queue: Q1 onward

Maintain a concise inventory of dependencies that can break Winch independently of application code changes.

Include:

yt-dlp.
FFmpeg and FFprobe.
Deno.
Tauri framework and bundler.
Rust toolchain and supported targets.
Node and frontend package manager.
React and Vite.
Astro.
GitHub Actions runtimes.
GitHub-hosted runner images.
Platform packaging tools.
Website hosting and deployment interfaces.
Acceptance criteria
 Each operationally important dependency has an identified update source.
 Current supported and pinned versions are distinguishable.
 Announced deprecation dates are tracked where available.
 Testing requirements for upgrades are documented.
 Upgrades are grouped by compatibility relationship rather than indiscriminately combined.
 A failed dependency update does not automatically replace a working production release.
WP-MAINT-02 — Monthly release engineering health report
Priority: P2
Size: S recurring
Suggested run group: run:ci-health
Suggested queue: Q2 onward

Record:

Workflow success rate by operating system.
Genuine product failures versus runner or upstream availability failures.
Median and slow-run duration where the evidence permits calculation.
Queue delay versus actual execution time where available.
Number of manual reruns.
Artifact generation failures.
Availability of upstream binary sources.
Cache effectiveness where observable.
Release rehearsal failures.
Maintenance actions taken.
Acceptance criteria
 Metrics are derived from accessible data rather than fabricated estimates.
 Cancelled, skipped and failed jobs are distinguished.
 A failed run followed by a successful rerun remains visible in reliability analysis.
 Persistent infrastructure problems become actionable issues.
 The report does not require paid monitoring infrastructure.
WP-MAINT-03 — Quarterly technical debt review
Priority: P2
Size: S recurring
Suggested run group: run:architecture-review
Suggested queue: Q2 onward

Review outstanding technical debt against:

User impact.
Failure frequency.
Future development cost.
Difficulty of testing.
Difficulty of understanding the implementation.
Number of unrelated changes that repeatedly touch the same code.
Availability of a bounded improvement.
Avoid measuring cleanliness exclusively through file length, function length or subjective preference.

Acceptance criteria
 High-cost debt is associated with a specific observed problem.
 Proposed refactoring has an explicit boundary.
 Lower-value cleanup can be deferred without repeatedly reopening the decision.
 Architectural improvements are scheduled alongside adequate behavioural verification.
WP-MAINT-04 — Quarterly public information reconciliation
Priority: P2
Size: S recurring
Suggested run group: run:public-docs
Suggested queue: Q3 onward

Compare the current shipped product against:

Application README.
Website home pages.
Website feature descriptions.
Installation documentation.
Screenshots and demonstrations.
Frequently asked questions.
System requirements.
Third-party notices.
Legal and privacy information.
Software-directory entries controlled by the owner.
Acceptance criteria
 Outdated claims are identified.
 Screenshots representing retired behaviour are replaced or clearly labelled.
 English and Russian information remains consistent.
 Installation instructions match current platform behaviour.
 Unsupported platform or affiliation claims are not published.
25. Single-agent execution bundles and run-group design
25.1 Purpose
The owner intends to select individual issues or small groups of related issues and provide them to an LLM development agent for implementation.

The project board must support this working model directly.

Every sufficiently specified implementation issue should have one primary Run group identifier.

A run group describes a coherent execution context, not an entitlement to implement every superficially related item in a single pull request.

An agent should be able to read a run group and determine:

Which issues are compatible.
Which issue must be completed first.
Which issues are optional extensions.
Which files or components are shared.
Which verification commands can be reused.
Which operations require separate approval.
Which changes must not be combined.
25.2 Run-group naming rules
Use stable, readable identifiers.

Examples:


run:engine-updater
run:engine-resolution
run:macos-ffmpeg
run:queue-recovery
run:filesystem-integrity
run:settings-migrations
run:frontend-state
run:rust-boundaries
run:ipc-contracts
run:test-fixtures
run:desktop-windows
run:desktop-macos
run:desktop-linux
run:ci-foundation
run:ci-packaging
run:release-rehearsal
run:website-content
run:website-visuals
run:website-accessibility
run:website-release-data
run:public-docs
run:feedback
run:subtitles-discovery
run:subtitles-v1
run:format-discovery
run:performance-baseline
run:dependency-maintenance
run:upstream-contribution
run:sustainability
Reuse the run-group identifiers already introduced in specific work packages. Do not create multiple spellings for the same execution context.

Store the canonical run group in the Project field if available. Add a corresponding repository label where a filtered run-group label materially improves owner or agent usability.

Do not create duplicate labels for every possible combination of queue, priority, component, status and release.

25.3 Recommended execution-bundle catalogue
The following catalogue defines the intended granularity and combination logic for future development agents.

The planning agent must map actual issues and work-package identifiers to these bundles after discovering the repositories' current state.

Bundle	Compatible work	Key prerequisite	Keep separate from
RUN-01 — Engine updater	Timeout, integrity verification, operation guard, recovery and updater regression tests	Current updater behaviour understood	UI redesign and unrelated engine features
RUN-02 — macOS dependency continuity	Source selection, integrity, architecture compatibility and packaging evidence	Upstream requirements verified	Unrelated workflow restructuring
RUN-03 — Queue recovery	Startup recovery, interruption handling, state-machine fixtures	Queue persistence inventory	Frontend redesign
RUN-04 — Filesystem integrity	Filename collisions, missing output handling, path fixtures	Existing naming behaviour characterised	New media format support
RUN-05 — Settings durability	Migration fixtures, defaults, invalid data recovery	Current schema inventory	Unrelated feature preferences
RUN-06 — Desktop Windows	Installation, launch, upgrade, native dialogues, evidence	Verified candidate installer	macOS packaging implementation
RUN-07 — Desktop macOS	Both architectures, DMG installation, application launch, evidence	Verified universal installer	Windows installer changes
RUN-08 — Desktop Linux	AppImage and Debian package verification	Verified candidate artifacts	General architecture refactoring
RUN-09 — Backend boundaries	One bounded Rust responsibility extraction and tests	Characterisation tests	Multiple independent subsystem rewrites
RUN-10 — Typed application contracts	Selected command/event types and contract tests	Existing IPC inventory	Complete frontend state replacement
RUN-11 — Frontend state	One cohesive state-ownership improvement and targeted tests	Existing behaviour characterised	Entire visual redesign
RUN-12 — Test infrastructure	Shared fixtures, determinism, test helpers and guidance	Existing test inventory	New unvalidated product functionality
RUN-13 — CI foundation	Shared setup and consistent verification reports	Existing workflow map	Simultaneous dependency source replacement
RUN-14 — Packaging pipelines	Shared artifact conventions, packaging checks and summaries	CI foundation stable	Release publication permissions overhaul
RUN-15 — Release verification	Rehearsal, manifest consistency and release checks	Artifact contract established	Unrelated feature branches
RUN-16 — Performance baseline	Repeatable startup, queue, history and memory measurements	Stable fixtures	Unmeasured optimisation
RUN-17 — Targeted optimisation	One measured bottleneck, before-and-after report	Performance baseline	Multiple speculative caching systems
RUN-18 — Public documentation	README, contributor guide and architecture overview	Current product behaviour and build commands verified	Architectural implementation changes
RUN-19 — Agent documentation	AGENTS.md, CONTEXT.md, context index and freshness gates	Current documentation inventory	Product roadmap decisions
RUN-20 — Design system	Tokens, common controls, accessibility and visual regression checks	Existing component inventory	Complete application reskin
RUN-21 — Onboarding	First-run experience, empty states and installation guidance	Desktop verification findings	New download formats
RUN-22 — Feedback	Feedback entry points, issue forms and sanitised diagnostics	Data classification approved	Automatic telemetry
RUN-23 — Website foundation	Astro structure, shared components, accessibility and responsive behaviour	Existing site audit	Unrelated application features
RUN-24 — Website content	English and Russian landing copy, accurate feature descriptions and FAQs	Verified capability matrix	Unsupported marketing claims
RUN-25 — Visual assets	Default-size screenshots, approved demo media, site and README integration	Stable application appearance	Major UI changes during capture
RUN-26 — Website distribution	Download selection, release metadata, checksums and fallback links	Release manifest contract	Introduction of a backend or CMS
RUN-27 — Website quality	Link checks, performance, accessibility and deployment validation	Website foundation stable	Application architecture
RUN-28 — Community foundation	Contribution guidance, discussions, templates and maintainer expectations	Governance decisions recorded	Unapproved public outreach
RUN-29 — Upstream preparation	Compatibility evidence, integration documentation and upstream discussion draft	Reliable release and verification record	Claims of upstream endorsement
RUN-30 — Distribution preparation	Directory profiles, launch material, comparison facts and approved screenshots	Landing page and installer verification complete	Unapproved publication campaigns
RUN-31 — Product discovery	Consolidated user feedback, evidence and candidate feature specifications	Feedback channels functioning	Implementation of every suggested feature
RUN-32 — Subtitle vertical slice	Approved subtitle capability, tests, UI, localisation and documentation	Feature approved; contracts established	Live streams or browser integration
RUN-33 — Extended quality selection	Approved higher-resolution formats, compatibility rules and test fixtures	Format-selection design approved	Unrelated media conversions
RUN-34 — Bandwidth management	Approved rate controls, settings persistence, queue integration and tests	Scheduler behaviour characterised	General networking redesign
RUN-35 — Platform compatibility	One platform-specific compatibility correction and regression fixtures	Reproduction and permitted test material	General change to all platform behaviours
RUN-36 — Dependency maintenance	Related dependency updates and full gates	Compatibility review	Major framework migration bundled with product changes
RUN-37 — Release maintenance	Version consistency, release candidate, notes and publication verification	Release scope frozen; owner approval	New feature implementation
RUN-38 — Quarterly review	Evidence review, dependency risks, backlog reconciliation and next-quarter readiness	Actual outcomes available	Automatic expansion of annual scope
These identifiers define suggested execution families, not a requirement to perform exactly 38 agent runs. A family can be executed several times against different bounded work packages.

Use a suffix for subsequent runs within the same family, for example RUN-09-A, RUN-09-B and RUN-09-C.

Rules for assigning a common agent-run group
Two or more issues may share a run group when all of the following are true:

They operate on substantially the same subsystem or contract.
Their acceptance criteria can be independently demonstrated.
Their combined scope remains reviewable by one human maintainer.
One coherent branch can contain the implementation without unrelated changes.
One failure does not force the removal of an unrelated completed capability.
They have compatible release targets and verification environments.
All prerequisite decisions are already documented.
Issues may share a run group without necessarily sharing a pull request. For example, a website update and application screenshot refresh could be completed by one agent session using two repository-specific branches and two linked pull requests.

Do not close an entire group merely because its implementation branch was merged. Every member issue must have its own acceptance evidence.

Recommended execution envelope
Group size	Intended contents	Expected handling
XS	One factual correction, isolated configuration update or small documentation fix	One focused run
S	One independently testable behavioural correction	One focused run and review
M	One cohesive subsystem improvement or vertical slice	One agent session with explicit checkpoints
L	Several related mechanisms with meaningful integration risk	Split into smaller issues or sequential runs before implementation
XL	Platform migration, major distribution change or broad architectural replacement	Parent tracking issue, decision record and separately reviewable delivery issues
An agent must not interpret an unusually large context window or promotional token allowance as permission to turn an L or XL programme into a single uncontrolled patch.

GitHub execution specification for the planning agent
A. Mandate and limits of authority
The agent receiving this document is responsible for materialising the programme in GitHub, not implementing the complete annual programme in one session.

The successful outcome of this assignment is a repository and project board from which the owner can select a well-defined work package, hand it to an implementation agent, and receive a reviewable result without reconstructing the product history.

Authorised during this assignment
Inspect both repositories and the existing GitHub Project.
Read issue history, milestones, release history, project fields, existing labels, documentation and public workflow results.
Create and update planning issues.
Create and reconcile labels, milestones and project fields.
Attach relevant existing issues to the project.
Establish parent issues, sub-issues and dependencies where supported.
Correct factual discrepancies between the board and the repositories.
Configure project views and built-in project automations where permissions and supported interfaces permit.
Prepare planning-documentation changes through ordinary branches and pull requests.
Produce an auditable inventory of all created, updated, retained and deferred work.
Not authorised during this assignment
Implementing product features or architectural changes.
Rewriting the application in a different framework.
Modifying production release workflows merely to perform planning work.
Publishing a new application release or creating release tags.
Changing branch protections or bypassing owner approval.
Enabling signing, purchasing certificates or starting paid infrastructure.
Deleting issues, existing project history or historical release records.
Contacting the yt-dlp maintainers, potential sponsors, journalists or communities on behalf of the owner.
Publishing marketing claims, partnership announcements or product endorsements.
Introducing application analytics, telemetry, accounts or a server.
Placing private information from the local environment into a public GitHub issue.
The agent should create the work required to make future progress possible. It should not silently convert the planning assignment into an implementation or public-relations campaign.

B. Phase 0 — Read-only inventory
Complete the inventory before creating the first issue or changing the project schema.

B.1 — Repository and project discovery checklist

B.2 — Non-destructive initial command examples

C. Phase 1 — Produce a migration manifest and deduplicate the backlog
Create a machine-readable working manifest outside the tracked source tree or on a dedicated planning branch. Do not commit local credentials, full API responses, private communication or unnecessary account metadata.

The manifest is the source of truth for the migration session. It must be sufficient to resume after an interruption without duplicating work.

Required manifest fields

programme: winch-annual-development
schema_version: 1
baseline:
  application_repository: auxfix/winch
  website_repository: auxfix/winch-site
  project_owner: auxfix
  project_number: 3
  captured_at_utc: "<actual UTC timestamp>"
  application_head: "<verified commit>"
  website_head: "<verified commit>"
items:
  - planning_id: "<stable catalogue ID>"
    title: "<human-readable issue title>"
    repository: auxfix/winch
    disposition: create
    existing_issue_number: null
    issue_url: null
    project_item_id: null
    issue_type: task
    parent_planning_id: null
    priority: P1
    queue: "<canonical queue value>"
    status: "<canonical status value>"
    area: "<canonical area value>"
    size: M
    stage: "<canonical programme stage>"
    release_train: "<canonical release target or unassigned>"
    run_group: "RUN-12"
    dependencies: []
    human_gate: false
    evidence_required: []
    decision_reference: null
    migration_state: proposed
    verified_at_utc: null
Use the field names and option values defined by the final reconciled project schema. The example above illustrates the information required; it does not create a second competing taxonomy.

Valid issue dispositions
Disposition	Meaning
create	No equivalent issue exists and the work is actionable or warrants a discovery issue
update	An existing issue represents the same outcome but needs clarification, fields, evidence requirements or dependencies
retain	Existing issue is already sufficiently accurate
link	Work is represented elsewhere and should be connected without duplication
split	An existing broad issue needs independently verifiable child issues
supersede	A previous proposal is no longer appropriate; preserve the history and explain the replacement
defer	Valid idea without current approval or capacity
decision	The subject requires an explicit owner decision before implementation
excluded	Deliberately outside the product boundary
already-complete	The required outcome is supported by existing evidence
needs-evidence	The repository suggests implementation but does not establish completion
Deduplication rules
Match on intended outcome, affected component and expected behaviour, not only on the issue title.

For each proposed work item:

Search open issues in both repositories.
Search relevant closed issues and merged pull requests.
Inspect the appropriate current code or documentation region.
Check whether an existing parent issue already owns the intended outcome.
Determine whether the work is complete, partially complete, deferred or genuinely missing.
Assign one disposition.
Record the result before issuing any GitHub mutation.
Do not create a second engine-updater issue solely because an equivalent issue has a different wording. Do not create another documentation-audit gate if the existing gate already fulfils the proposed criteria. Do not turn a completed historical bug into an open issue merely to make it visible in the annual plan.

If a completed issue demonstrates only partial platform coverage, create a narrowly named verification issue rather than reopening the entire original implementation without evidence of failure.

Existing backlog reconciliation
The following supplied identifiers must be accounted for in the manifest, subject to live inspection:

Existing issue	Required treatment during planning
#11 — SponsorBlock	Preserve historical scope. Record as a demand-dependent discovery candidate, not an approved implementation commitment.
#12 — Subtitles	Retain as the existing capability discussion. Attach discovery criteria and candidate delivery scope where appropriate.
#13 — Live streams	Retain as deferred. Do not promote automatically because of competitor functionality.
#14 — Image-only posts	Retain as deferred pending evidence of an appropriate user workflow.
#15 — DRM exclusion	Preserve as a permanent decision record. Never turn into an implementation opportunity.
#16 — Username/password login	Preserve the existing exclusion from the implementation queue. Do not introduce direct platform password collection.
#17 — Silent application updates	Keep distinct from manual update checks and engine maintenance. Require an explicit distribution and trust decision.
#18 — Signing and notarization	Preserve the existing ticket and document budget, certificate ownership, platform prerequisites and approval gates.
#19 — Cloud sync	Retain as deferred outside the current local-first architecture.
#20 — Mobile clients	Treat as a separate product-direction decision rather than ordinary desktop feature work.
#21 — Browser extension	Preserve as a potential separate distribution surface requiring a demonstrated use case and maintenance owner.
#23 — Bandwidth limits	Retain as a bounded feature candidate. Attach scheduler compatibility and persistence requirements if approved.
#25 — Intel macOS FFmpeg continuity	Inspect urgently against the live dependency state. Reuse as the controlling issue and connect required evidence-producing child tasks.
#26 — PLAN v2	Reuse as the principal planning-documentation issue. Distinguish superseding obsolete rules from changing owner-approved product boundaries.
The board snapshot reports 22 completed items, 14 Todo items, no active implementation and no pending Testing items. Treat these as historical reconciliation data, not a required final distribution.

D. Phase 2 — Configure the existing GitHub Project
Prefer the existing Project #3 as the single operational board for both repositories.

Do not create a replacement project merely because it is easier than migrating the existing one. A replacement requires a documented incompatibility and explicit owner approval.

D.1 Field and label ownership
GitHub labels and GitHub Project fields have different purposes. Avoid making the owner manually maintain the same mutable value in several places.

Information	Authoritative location	Additional representation
Workflow status	Project Status field	Issue state for completed or abandoned work
Execution queue	Project Queue field	Issue routing block at creation for readability
Readiness order	Numeric project field or ordered project list	Dependency relationships
Priority	Project Priority field	Priority label only if required for repository-level filtering
Engineering area	Repository labels	Project Area field for cross-repository views where useful
Work classification	Issue type or type: label	Parent tracking issue relationship
Intended release	Repository milestone for committed release scope	Cross-repository Release Train field
Agent-run family	Project Run Group field	Stable run: label for groups expected to be executed together
Dependencies	Native issue dependency relationships where available	Linked issue checklist in the body
Human approval requirement	Project field or explicit label	Mandatory section in issue body
Completion evidence	Linked PR, issue comment and evidence section	Verification documentation where reusable
Long-term product decision	Decision record in repository documentation	Issue link to the controlling decision
If a value is intentionally mirrored, identify where it originates and define how stale mirrors are detected. Do not introduce a complex synchronisation service merely to maintain additional decorative labels.

D.2 Migration order
Save the pre-migration inventory.
Inspect existing fields and available native options.
Reuse compatible fields and labels.
Add missing fields without deleting existing values.
Add new status options before migrating old statuses.
Assign the appropriate values to existing items.
Verify that every previously completed item remains represented as completed.
Reconcile open historical scope-boundary issues separately from actionable issues.
Populate the new backlog from the approved manifest.
Configure views and built-in automation.
Verify sample items from each status, both repositories and each queue.
Remove redundant options only when the migration has been verified and doing so will not discard meaningful history.
D.3 Recommended saved views
The resulting project should provide a useful owner-facing default without requiring the owner to understand every administrative field.

View	Layout	Filter and grouping intent	Purpose
01 · Workbench	Board	Active, ready, review, verification and blocked work; grouped by workflow status	Daily operating screen
02 · Next Agent Run	Table	Ready work with satisfied dependencies; ordered by queue, priority and sequence; show run group	Select the next bounded assignment
03 · Annual Roadmap	Roadmap	Parent programmes and committed release targets with meaningful date ranges	Long-range planning without hundreds of overlapping bars
04 · First Queue	Table	Highest execution queue; dependencies, priority, size, owner and evidence visible	Immediate stabilisation work
05 · Release Candidates	Table or board	Committed release scope grouped by release train or milestone	Establish release readiness
06 · Dependencies & Blockers	Table	Blocked items and unresolved approvals; blocker and decision fields visible	Owner intervention
07 · Verification Lab	Board	Testing, manual verification and platform-specific evidence requirements	Prevent unverified completion
08 · Architecture & Quality	Table	Architecture, clean code, testing, security engineering and maintenance areas	Track technical health
09 · CI/CD & Distribution	Table	Build, packaging, dependencies, release, signing and platform support	Maintain reliable delivery
10 · Website & Documentation	Table	Website repository work plus linked application documentation and visual assets	Keep both public surfaces consistent
11 · Product Discovery	Table	Research and capability candidates without delivery commitments	Separate ideas from approved implementation
12 · Community & Growth	Table	Adoption, feedback, outreach preparation, upstream work and distribution	Operate public-facing work deliberately
13 · Owner Decisions	Table	Budget, policy, signing, publication and other human gates	Avoid decisions being hidden in engineering tasks
14 · Deferred & Excluded	Table	Historical boundaries, indefinitely deferred requests and decisions	Keep an honest product memory
15 · Completed	Table	Done items ordered by closure or verification date	Historical evidence and release preparation
16 · All Items — Administration	Table	No restrictive filter; show all planning fields	Bulk editing, auditing and reconciliation
If the supported GitHub interfaces available to the agent do not permit creating or configuring every saved view, provide a short step-by-step owner checklist containing the view names, layout, selected fields, grouping, sort order and filter conditions. Complete all independently available board configuration first.

Do not report manually outstanding UI configuration as complete.

D.4 Board usability requirements
The default board should not display all annual ideas as if they were active work.
Completed historical work should remain discoverable without occupying the main operating board.
Blocked items must identify a dependency, missing evidence, owner decision or external event.
A separate test column is meaningful only when its necessary verification is documented.
Status must describe the actual state of work, not how urgently the owner wants it completed.
Priority must describe consequence and urgency, not implementation size.
Queue must describe execution order, not issue creation date.
Release scope must describe a delivery commitment, not merely a possibility.
Parent tracking issues should not inflate counts of independently deliverable work.
The website should be part of the programme without making every website change a desktop release blocker.
The board should be comprehensible when opened without this assignment document.
D.5 Suggested work-in-progress limits
Work state	Suggested limit	Rationale
Ready for immediate execution	5–8 small or medium packages	Keep alternatives available without creating a false commitment to the entire backlog
Active engineering run	1 primary package	Protect the single maintainer from review overload
Independent parallel documentation or website run	1 optional package	Permit progress when no shared files or contracts are affected
Owner review	2 pull requests	Avoid a growing queue of unreviewed work
Manual verification	3 bounded packages	Keep test evidence close to implementation
Active release candidate	1	Prevent incompatible release branches from competing for limited verification resources
A blocked item remains visible but should not indefinitely consume the only permitted engineering slot. An agent taking another task must leave the blocker, evidence and next action explicit.

D.6 Automation behaviour
Use native GitHub Project automation where available and suitable.

Event	Desired behaviour
Relevant issue added	Place in intake or untriaged status unless a planning disposition already supplies a more accurate starting state
Issue reopened	Return to triage for impact assessment rather than silently restoring Done
Pull request opened	Surface review activity without changing the readiness of unrelated parent work
Pull request merged	Surface verification requirements; do not treat merge as proof of a human desktop test
Issue closed as completed	Reflect Done and preserve evidence
Issue closed as not planned	Preserve exclusion/deferred decision context instead of counting it as delivered functionality
Item blocked	Require the blocker and owner of the next action to be visible
Milestone completed	Preserve historical data; do not automatically move incomplete tasks into the next release
Avoid configuring GitHub's generic closed-issue automation in a way that marks permanent product exclusions as delivered functionality.

Where built-in automation cannot distinguish a subtle condition, prefer a small documented manual procedure over a new privileged automation workflow during this planning assignment.

Issue-writing contract
Every new issue must be understandable to three audiences:

A human user or contributor who needs to understand why the issue matters.
The project owner who needs to estimate risk, approve scope and review results.
An implementation agent that must work independently while respecting the product boundaries.
Do not create an issue containing only a one-sentence title and a copied roadmap paragraph.

E.1 Canonical issue body
Use the following template for ordinary delivery issues. Adapt headings appropriately for discovery, documentation, community or decision work.


## Outcome

Describe the observable improvement in one or two paragraphs. Explain what
will be different for the user, maintainer or release process when complete.

## Why this matters

- Current observed problem or missing capability.
- Consequence of leaving it unresolved.
- User journey, maintenance responsibility or release risk affected.
- Evidence supporting the priority.

## Current verified state

Verified against: <repository, commit and date>.

- Existing relevant behaviour.
- Existing implementation or test coverage.
- Confirmed gap, including the distinction between inference and observation.
- Links to related issues, reports, documentation and code regions.

## Scope

- [ ] Deliverable 1.
- [ ] Deliverable 2.
- [ ] Deliverable 3.

## Explicit non-goals

- Changes outside this issue's intended responsibility.
- Decisions that remain owned by the maintainer.
- Adjacent capabilities tracked separately.

## User-facing behaviour or engineering contract

Describe normal operation, failure behaviour, compatibility expectations,
persistence requirements, migration behaviour and user-facing messages as
relevant. Include applicable English and Russian UI requirements.

## Implementation context for an agent

Read first:

- <current controlling documentation>
- <relevant module or workflow>
- <existing regression tests>

Likely affected areas:

- <verified file or module path>
- <verified integration boundary>

Constraints:

- Preserve existing public contracts unless the issue authorises a change.
- Use existing project conventions and tooling.
- Avoid unrelated refactoring.
- Never include private user data in fixtures or issue evidence.
- Record discrepancies between this issue and the live repository.

## Dependencies and coordination

- Parent: <issue link or none>.
- Requires: <issue links or none>.
- Unblocks: <issue links or none>.
- Related: <issue links or none>.
- Suggested run family: <RUN-ID>.
- May be combined with: <specific issues>.
- Must remain separate from: <specific work or risk class>.

## Acceptance criteria

- [ ] Observable and independently verifiable condition 1.
- [ ] Observable and independently verifiable condition 2.
- [ ] Relevant failure and recovery behaviour demonstrated.
- [ ] Supported-platform implications addressed.
- [ ] Existing behaviour outside scope preserved.
- [ ] Documentation and localisation updated where affected.
- [ ] Required automated quality gates pass.

## Verification matrix

| Scenario | Environment | Expected result | Evidence required |
|---|---|---|---|
| Normal operation | <environment> | <result> | <test/report> |
| Relevant failure | <environment> | <result> | <test/report> |
| Compatibility | <environment> | <result> | <test/report> |

## Release and recovery considerations

- User-visible change: <yes/no/conditional>.
- Release-note entry: <required/not required>.
- Persistent-data migration: <none or description>.
- Recovery or rollback expectations: <description>.
- Owner approval or external prerequisite: <none or specific decision>.

## Definition of done

- [ ] Implementation or requested evidence is linked.
- [ ] Each applicable acceptance criterion has evidence.
- [ ] Outstanding unverified claims are explicitly recorded.
- [ ] Required owner review is complete.
- [ ] Reusable documentation is current.
- [ ] Project status and related dependencies are reconciled.

## Routing

Planning ID: <stable ID>
Area: <area>
Priority: <priority at triage>
Execution queue: <queue at triage>
Size: <size>
Suggested run group: <RUN-ID>
Target: <committed milestone, candidate window or unassigned>
Do not leave empty placeholders in real GitHub issues. If a section is genuinely irrelevant, remove it or state the brief reason it does not apply.

E.2 Additional requirements by issue class
Bug and stability issues

Architecture and clean-code issues

Testing and coverage issues

Security engineering and privacy issues

CI/CD, release and packaging issues

Product feature and UX issues

Website, design and marketing issues

Security, privacy and dependency-integrity issues

Developer experience, documentation and agent-maintenance issues

Marketing, community and upstream-cooperation issues

Part X — Agent execution protocol
40. Instructions for the planning agent executing this assignment
This section defines the work that must actually be performed during this planning assignment.

The preceding programme describes the proposed future engineering, product, website and business work. The present assignment is to turn that programme into a verified, structured and operational GitHub project.

Do not begin implementing the future engineering backlog during this assignment.

The owner intends to execute the resulting issues individually or in explicitly defined compatible bundles during subsequent agent sessions.

The planning agent is responsible for making those future sessions productive, bounded and independently understandable.

40.1 Required end state
At the end of the assignment:

The current application and website state has been verified against their repositories.
Existing GitHub issues have been reconciled with the actual implementation.
The project board has a coherent workflow and usable views.
Every approved current engineering responsibility has a corresponding issue or existing authoritative tracking location.
Every future proposal has an appropriate discovery, deferred or decision classification.
The first execution queue is immediately actionable.
Dependencies and related work bundles are recorded.
Release milestones describe outcomes and acceptance gates.
Documentation explains how to operate the project.
The owner can open a single issue, give it to an LLM agent and receive a focused implementation without reconstructing the entire annual plan.
No application feature has been silently implemented or released as part of this planning exercise.
40.2 Authority matrix
Operation	Authority during this assignment
Read public and authorised repository information	Permitted
Read application and website source files	Permitted
Inspect existing workflows and documented CI results	Permitted
Read existing project and issue metadata	Permitted
Create labels and project fields	Permitted
Create GitHub issues	Permitted
Improve existing issue descriptions	Permitted, preserving existing context
Create milestones	Permitted
Configure project views and filters	Permitted where supported
Set issue priorities, queues, estimates and relationships	Permitted
Reconcile demonstrably incorrect project status	Permitted, with evidence
Create planning documentation	Permitted
Create a documentation-only pull request	Permitted
Create application implementation branches	Not permitted
Change application behaviour	Not permitted
Change website production behaviour	Not permitted
Modify production CI behaviour	Not permitted
Merge protected branches	Owner approval required
Publish releases or tags	Not permitted
Delete existing issues, milestones or project history	Not permitted
Delete branches or rewrite Git history	Not permitted
Change repository access permissions	Not permitted
Purchase certificates, services or infrastructure	Not permitted
Send external marketing or upstream communications	Owner approval required
Claim formal upstream affiliation	Not permitted without explicit upstream authorisation
Change application licensing or permanent product boundaries	Owner approval required
Collect user analytics or enable telemetry	Not permitted
If the agent has broader technical permissions than this table grants, the table takes precedence.

41. Phase 0 — Access, environment and capability verification
Before modifying any GitHub resource, establish the actual operating environment.

41.1 Record execution metadata
Record the following in the planning execution report:

UTC start date and time.
Repository owner.
Application repository URL.
Website repository URL.
Current application default branch.
Current website default branch.
Current application HEAD.
Current website HEAD.
Latest published application release.
Current GitHub Project identifier and URL.
Available GitHub integration capabilities.
Whether the local working repositories are clean.
Whether the agent is operating from a fork or the canonical repository.
Whether the GitHub integration can create issues, update issue metadata, manage project items and manage milestones.
Whether project view configuration is available through the authorised integration or requires the GitHub interface.
Do not record tokens, credential values, cookies or secret-containing environment variables.

41.2 Verify capability boundaries
Capability	Required outcome
Application repository read	Required
Website repository read	Required
Project board read	Required
Existing issue read	Required
Application issue creation	Required for complete execution
Website issue creation	Required for complete execution unless an approved shared issue repository is used
Project item management	Required for complete execution
Label management	Required for complete execution
Milestone management	Required for complete execution
Documentation branch creation	Required for documentation pull requests
Protected-branch merge	Not required
Release publication	Not required
External communication	Not required
If an integration can create issues but cannot edit project views, the agent must not claim that view configuration has succeeded.

If the available integration cannot perform one of the required actions, complete the permitted independent parts and generate a precise outstanding-action checklist.

41.3 Repository safety rules
Do not discard an existing working-tree change.
Do not reset a locally modified branch to obtain a clean checkout.
Use an isolated worktree or approved clean checkout for planning documentation where necessary.
Do not edit historical tags.
Do not assume the previously reported commit remains current.
Treat the supplied December 2026 project report as a starting hypothesis, not as a substitute for repository evidence.
Honour current repository-specific agent instructions unless they conflict with explicit restrictions in this assignment.
Apply the documented environment workaround for the ARGV0 shim when it is still necessary.
41.4 Hard-stop conditions for GitHub mutations
Pause the mutation portion of the assignment if:

The canonical project cannot be identified reliably.
The authenticated GitHub identity is connected to an unintended owner or organisation.
The application or website repository has been replaced or transferred and the new ownership is ambiguous.
The project contains unrelated repositories or unrelated work that would be affected by restructuring.
The available project permissions do not allow a safe preservation of existing information.
The owner has introduced a more recent authoritative planning instruction that materially conflicts with this assignment.
Read-only analysis and generation of a local planning package may continue where appropriate.

42. Phase 1 — Repository-first context acquisition
42.1 Application context
Read the smallest relevant portions of the following sources:

Source	Information to establish
README.md	Current public product description, installation, support promises and contributor entry points
AGENTS.md	Agent operating rules, mandatory gates and repository-specific constraints
CONTEXT.md	Current state, latest iteration and known unresolved concerns
PLAN.md	Existing planning locks, obsolete assumptions and current product boundaries
docs/verification.md	Evidence of completed verification and documented gaps
Relevant files in docs/context/	Historical rationale for decisions that remain material
THIRD-PARTY-LICENSES.md	Distributed components and documented licences
LEGAL.md	Current legal positioning
LEGAL_CHANGELOG.md	Legal-document maintenance conventions
brand/brand.json	Authoritative product identity
package.json	Current version, package manager, scripts and major frontend dependencies
Rust manifests	Backend version, relevant features and major dependencies
Tauri configuration	Packaging, versioning, permissions and platform configuration
Workflow definitions	Actual quality, packaging and release flow
Release scripts	Manifest structure, artifact naming, verification and publication behaviour
Engine preparation scripts	Sources, architecture handling and integrity checks
Existing tests	Coverage boundaries and available test harnesses
Application modules	Current component responsibilities and known problem areas
Do not read all historical iteration files indiscriminately. Read the current summaries first and retrieve historical evidence only when it affects a current decision or proposed task.

42.2 Website context
Establish:

Repository structure and framework version.
Current languages and localisation mechanism.
Content source of truth.
Shared versus duplicated application metadata.
Current deployment mechanism.
Current release-manifest integration.
Current download-link generation.
Responsive layout and accessibility test coverage.
Existing image-generation and screenshot workflow.
Current legal page handling.
Current metadata and search-engine indexing behaviour.
Current analytics and privacy posture.
Any existing contributor or agent instructions.
Current website release or deployment process.
42.3 Architecture context
The planning agent must understand the existing application sufficiently to create implementation issues that identify the correct code boundaries.

This is not an instruction to conduct a speculative redesign.

Record, where supported by the repository:

Frontend application shell and navigation.
Download interaction flow.
Queue rendering and state ownership.
History persistence and presentation.
Settings and migration flow.
Application localisation.
Tauri command boundary.
Backend job scheduler.
Process lifecycle management.
Engine resolution and update responsibilities.
Metadata extraction.
File naming and output collision handling.
Error translation and classification.
External image loading.
Application update-manifest consumption.
Platform-specific packaging and installation.
Existing dependency direction between modules.
For every proposed architecture issue, distinguish an observed maintainability problem from a general preference for another implementation style.

42.4 Release and operational context
Read the latest successful release evidence and representative recent failed or cancelled workflows to establish operational reality.

Record:

Which release steps are automated.
Which steps require the owner.
Which steps are blocked by runner availability.
Which steps are optional.
Which outputs are checked automatically.
Which outputs are manually checked.
Whether the release manifesto and website are synchronised automatically.
What public release assets actually exist.
Which distribution or packaging claims are supported by actual evidence.
Do not re-run expensive workflows merely to acquire planning context.

42.5 Context confidence classification
Use the following classification for material project facts:

Classification	Meaning
verified-current	Confirmed using current repository or GitHub evidence
verified-historical	Confirmed for a previous version but not necessarily the current version
reported	Supplied in existing documentation or owner context, not independently confirmed
inferred	Reasonable conclusion from existing evidence
unknown	Insufficient evidence
proposal	Suggested future behaviour, not an existing requirement
owner-decision	Decision requiring explicit owner approval
These classifications should appear where relevant in the planning report and issue bodies. They do not all need to become separate GitHub labels.

43. Phase 2 — Inventory and reconciliation of existing GitHub work
43.1 Inventory all existing work
Retrieve:

All open application issues.
Relevant closed application issues.
All open website issues.
Relevant closed website issues.
Current application and website pull requests.
Existing project draft items.
Existing milestones, both open and closed.
Existing project fields and field options.
Existing project views.
Existing labels in both repositories.
Existing project automations that are observable through available authorised interfaces.
Existing issue relationships, sub-issues and dependencies.
Use pagination. Do not assume the first page contains the complete inventory.

43.2 Preserve original issue identities
The existing issue numbers have historical value.

An existing issue that correctly represents a proposed responsibility must be extended rather than replaced merely to achieve uniform formatting.

For each existing issue:

Read the complete relevant discussion.
Determine whether it is a defect, proposal, decision, historical record or active commitment.
Identify any linked implementation or release evidence.
Compare its current body with the planning programme.
Preserve the original issue intent.
Add missing scope, acceptance criteria, evidence and metadata where appropriate.
Preserve contributor attribution and existing conversation.
Correct its project classification if the current status is clearly inconsistent.
Record the disposition in the reconciliation report.
Do not rewrite an external contributor's report as though it were authored by the planning agent. Append a clearly identified maintainer planning section where necessary.

43.3 Required reconciliation table
At minimum, reconcile the following existing responsibilities against the current repository:

Existing issue	Starting interpretation	Required reconciliation
#11	SponsorBlock	Confirm actual status and preserve as a demand-dependent proposal
#12	Subtitles	Confirm current capability and determine whether discovery is still required
#13	Live streams	Preserve as deferred unless existing work changes its status
#14	Image-only posts	Confirm intended scope and avoid merging it into unrelated media work
#15	Permanent DRM exclusion	Preserve the permanent policy decision and remove from actionable implementation queues
#16	Username/password login	Preserve current exclusion and discourage expansion into platform credential handling
#17	Silent application updates	Distinguish from the existing manual update check and engine updater
#18	Signing and notarization	Separate existing workflow capabilities from certificate and budget decisions
#19	Cloud sync	Preserve as a strategic exclusion or distant proposal unless explicitly changed
#20	Mobile clients	Preserve as a separate strategic expansion decision
#21	Browser extension	Preserve as a substantial independent integration proposal
#23	Bandwidth limits	Evaluate as a bounded product discovery and possible implementation candidate
#25	Intel macOS FFmpeg continuity	Verify current supplier status, replacement progress and actual deadline
#26	PLAN v2	Use the existing issue as the planning-documentation anchor where appropriate
The numbers above come from the supplied project context. Resolve them against the current canonical repository before editing anything.

43.4 Reconcile completed work
Pay particular attention to previously completed work involving:

Preview thumbnails.
History thumbnails.
Download queue ordering.
Instagram Reels responsiveness.
Filename derivation.
Collision-free output paths.
Compact-window screenshots.
Documentation freshness gates.
Legal documentation.
Application localisation.
Update checks.
UI polish.
Clipboard watcher.
Do not recreate these issues as new feature work simply because the annual programme discusses their surrounding areas.

New issues concerning them must address a distinct remaining problem, additional test coverage, an observed regression or a clearly separated improvement.

43.5 Duplicate handling
When apparently duplicate issues exist:

Identify the authoritative issue with the most useful history.
Preserve unique evidence from supporting issues.
Link the issues.
Avoid opening a third duplicate.
Do not close an ambiguous issue merely because its title resembles another title.
Record any proposed duplicate closure that requires owner review.
43.6 Existing completed items
The latest supplied board snapshot reports 22 Done items, zero Testing and zero In Progress.

Confirm the current values rather than assuming these remain accurate.

Keep the existing completion history. Restructuring the project must not make the project appear newly created or erase evidence of earlier delivery.

44. Phase 3 — Canonical planning inventory and dry run
Before creating a large number of GitHub issues, build a machine-readable inventory of the intended changes.

The dry run is mandatory because the project spans multiple repositories, existing issue identities and a large number of future tasks.

44.1 Required inventory structure
Use a planning inventory with fields equivalent to the following example.


planning_key: WINCH-ENG-UPD-001
repository: auxfix/winch
existing_issue: null
title: "Preserve the active engine when an engine update fails"
type: reliability
area: engine
priority: P0
execution_queue: Q1
stage: Stabilisation
status: Ready
size: M
risk: high
platforms:
  - linux
  - windows
  - macos
bundle: B-ENGINE-01
release_target: maintenance-01
approval: none
parent_key: WINCH-INIT-ENGINE-001
depends_on: []
related_to:
  - WINCH-ENG-UPD-002
source_evidence:
  - src-tauri/src/updater.rs
  - docs/verification.md
implementation_authorised: true
planning_action: create
This is a data-structure example, not an assertion that the referenced work remains outstanding.

Adapt the values to the current repository and the canonical field names defined elsewhere in this assignment.

44.2 Planning-key rules
Each logical task must have a stable planning key.

The planning key is independent of GitHub issue number.
A key must not change merely because the issue title changes.
The same key must not represent two different tasks.
Re-running the assignment must resolve existing keys before creating new issues.
Existing issues may be assigned a key without changing their number.
The key must be searchable in the issue body or another durable authoritative field.
GitHub issue numbers remain the public issue references after creation.
A planning key is not a replacement for a human-readable title.

44.3 Dry-run checks
Before mutation, confirm that:

Every proposed issue has one owning repository.
No proposed issue duplicates another proposed issue.
No proposed issue recreates already completed functionality.
Every dependency resolves to an existing issue or another planning key.
There are no circular blocking dependencies.
All immediate work has concrete acceptance criteria.
All owner-dependent work has an explicit decision point.
Deferred work is not presented as an approved commitment.
Every scheduled implementation issue has a plausible release target or ongoing-maintenance designation.
No issue contains an external endorsement claim without evidence.
No issue includes sensitive data.
No issue title is so broad that an independent future agent cannot determine the expected outcome.
No proposed implementation requires a paid service without an approval dependency.
No release milestone is already in the past unless it represents historical mapping.
Existing historical milestones are preserved.
44.4 Issue-count policy
The annual programme must not be converted into an arbitrary target number of GitHub issues.

The expected output is a complete but usable backlog.

Create a separate issue when the responsibility:

Has an independently verifiable outcome.
Can reasonably be implemented, reviewed or decided separately.
Has a separate owner or approval dependency.
Has a different priority or release target.
Requires a different verification environment.
Can be blocked without preventing unrelated work.
Do not create a separate issue for every small checkbox within a coherent change.

Equally, do not hide several months of independent work inside one issue titled Improve architecture, Improve security, Improve CI or Improve website.

As a general planning guide, a normal implementation issue should be understandable as a single focused pull request or a small explicitly defined series of pull requests.

45. Phase 4 — Project configuration and safe migration
45.1 Preserve a baseline snapshot
Before changing project configuration, generate an inventory containing:

Current project fields.
Current field options.
Current item-to-status mapping.
Current project item identifiers.
Existing labels and colours.
Existing milestones and due dates.
Existing view names and accessible configuration.
Existing issue numbers, titles and state.
Existing assignees.
Existing project descriptions and linked repositories.
Store this as a planning audit artifact or local execution artifact as appropriate.

Do not include confidential data or authentication material.

45.2 Field creation order
Configure the project in the following order:

Preserve the existing project identity and existing issues.
Create or reconcile the canonical status options.
Create or reconcile priority options.
Create or reconcile execution queues.
Create or reconcile programme stages.
Create or reconcile work-type and area classifications where project fields are used.
Create or reconcile size and risk fields.
Create or reconcile ownership and decision fields.
Create or reconcile agent-bundle tracking.
Create or reconcile target dates and release-tracking metadata.
Create repository labels.
Create release milestones.
Migrate existing item metadata.
Create future issues and populate their project fields.
Configure project views and supported automations.
Verify the resulting project through a fresh read.
When project features or integrations cannot represent a proposed field exactly, favour the simplest supported equivalent and record the deviation.

45.3 Avoid excessive custom fields
Use native GitHub issue and project capabilities wherever they already represent the required information.

Recommended ownership of metadata:

Information	Primary location	Avoid duplicating unnecessarily in
Issue title	GitHub issue	Project custom text field
Description and acceptance criteria	Issue body	Separate planning database
Lifecycle status	Project Status	Multiple status labels
Execution queue	Project single-select	Issue title prefix
Priority	Project priority field and portable label if required	Repeated prose
Work area	Repository label	Multiple conflicting area fields
Work type	Repository label or supported native type	Title prefix
Execution bundle	Searchable bundle label and/or project text field	Hard-coded milestone name
Release target	GitHub milestone	Issue title
Responsibility	GitHub assignee	Agent identity field pretending to be a GitHub account
Dependency	Native dependency or linked issue	Unmaintained external spreadsheet
Parent initiative	Parent issue or sub-issue relationship	Duplicated text hierarchy
Approval requirement	Project decision field and issue body	Ambiguous priority adjustment
Completion evidence	Issue, linked PR and relevant verification document	Generic Done status alone
The resulting project must be pleasant for the owner to use, not merely comprehensive for the planning agent to generate.

45.4 Preserve project identity
Use the existing Winch project as the primary project unless the owner has already replaced it.

Do not create a second annual project merely because configuring the existing project requires additional work.

The board should remain useful beyond the initial twelve-month planning horizon.

45.5 Safe status migration
Migrate existing items according to evidence:

Existing state	New state principle
Done and demonstrably completed	Done
Completed decision or permanent exclusion	Closed decision or Done with decision classification
Todo and intentionally out of scope	Deferred or Discovery
Todo and sufficiently specified immediate work	Ready
Todo and insufficiently specified	Backlog or Discovery
Waiting for funding or an owner decision	Blocked with explicit reason
Currently implemented but awaiting validation	Verification
Active work with linked open PR	Review or In Progress, as supported by evidence
Do not move all historical Todo items into Ready.

45.6 Existing board history
Retain historical completed items in Done or an appropriate archive view.

If supported by the available GitHub integration, configure a historical view that keeps current operational views concise without deleting previous work.

Do not archive items that remain important for an active dependency, current release or unresolved verification obligation.

46. Phase 5 — Issue creation and enrichment
46.1 Creation sequence
Create or update issues in dependency-aware batches.

Recommended sequence:

Existing issue reconciliation.
Programme initiatives and parent issues.
Time-sensitive infrastructure and reliability work.
Test infrastructure and evidence gaps.
Architecture and code-quality foundations.
CI/CD and release engineering.
Defensive maintenance, privacy and dependency governance.
Application usability and accessibility.
Website and documentation improvements.
Product discovery and future feature proposals.
Community, upstream and marketing work.
Ongoing maintenance and annual review responsibilities.
Dependency wiring and final project-field verification.
46.2 Batch handling
Use modest batches compatible with GitHub's supported API limits and automation policies.

After each batch:

Record created and updated issue URLs.
Confirm project membership.
Read back representative issue bodies and field values.
Verify the intended repository and milestone.
Confirm that metadata options were resolved correctly.
Check that existing items were not duplicated.
Record any partial failures before continuing.
Do not repeatedly create the same issue after an uncertain network response. Search for the stable planning key first.

46.3 Idempotency requirements
Running the planning assignment a second time against the same project must not:

Duplicate issues.
Duplicate labels under minor spelling variations.
Duplicate milestones.
Reset manually improved issue descriptions.
Replace owner decisions with earlier recommendations.
Move completed items back into the backlog.
Delete manually added dependencies.
Override active implementation assignments.
Create a second copy of an existing project view.
Treat changes made by the owner after the initial execution as authoritative unless they clearly contradict a more recent explicit instruction.

46.4 Issue authoring quality gate
Before publishing each issue, answer the following questions:

Can a human understand the problem from the title and first paragraph?
Is the existing behaviour stated accurately?
Is there evidence that the problem or opportunity exists?
Does the issue explain why it matters?
Is the requested outcome distinct from the implementation suggestion?
Does the issue identify which behaviour must remain unchanged?
Are the relevant code or documentation boundaries identified?
Are the risks and dependencies explicit?
Can the issue be verified objectively?
Does the issue specify appropriate tests or review evidence?
Is the intended platform scope explicit?
Does it preserve the project's established privacy and legal boundaries?
Can an independent LLM agent begin with this issue without the annual planning document?
Can the owner decide whether the issue is complete by reading the proposed evidence?
Is this the right repository and the right level of granularity?
An issue that fails several of these questions is not ready for publication as executable work.

47. Phase 6 — Dependency mapping and agent-run bundles
47.1 Dependency categories
Use explicit relationship semantics.

Relationship	Meaning
Blocked by	Work cannot safely or meaningfully proceed before the referenced issue is resolved
Parent	Higher-level outcome containing this responsibility
Related to	Shared context, but no hard sequencing requirement
May share a PR with	Compatible implementation work within a bounded run
May share context with	Efficient to investigate together, but separate implementation or review is preferred
Must be reviewed separately from	Combining the work would make review, rollback or attribution harder
Requires owner decision	Work is technically possible but not authorised until a specified decision is made
Requires external evidence	Work cannot be declared complete using repository-local checks alone
Use native GitHub relationships where available and supported by the authorised integration. Preserve a readable relationship section in the issue body when a native relationship cannot represent the required distinction.

47.2 Agent-run bundle definition
Each executable bundle must have:

Stable identifier.
Human-readable objective.
List of member issues.
Required prerequisite issues.
Expected order of implementation.
Expected number or type of pull requests.
Shared context files.
Shared test environments.
Separate verification requirements.
Risk classification.
Maximum intended scope.
Conditions under which the bundle must be split.
Owner approval requirements.
Explicit exclusions.
A bundle is a scheduling convenience, not permission to close every member issue automatically.

47.3 Bundle identification format
Use canonical, searchable bundle labels such as:


bundle:engine-update-01
bundle:engine-health-01
bundle:queue-regression-01
bundle:settings-migration-01
bundle:desktop-verification-01
bundle:macos-media-01
bundle:ci-foundation-01
bundle:ci-release-01
bundle:frontend-quality-01
bundle:architecture-boundaries-01
bundle:site-release-data-01
bundle:site-visuals-01
bundle:docs-onboarding-01
bundle:community-foundation-01
These are examples of the naming convention. Reconcile them with the complete programme and avoid creating labels for bundles that have no actual issue members.

Do not put an issue into several implementation bundles merely because it is conceptually related to them. Prefer one primary implementation bundle and ordinary relationships for secondary associations.

47.4 Example agent-run bundle record

## Agent run: Engine update reliability

**Bundle:** `bundle:engine-update-01`
**Queue:** Q1
**Purpose:** Preserve a working engine when an update fails.
**Risk:** High
**Expected implementation:** One coherent backend PR, unless platform-specific replacement behaviour requires a separate PR.

### Member issues

- [ ] #<number> — Upstream integrity verification.
- [ ] #<number> — Bounded update operations and backend concurrency control.
- [ ] #<number> — Candidate installation and known-good recovery.
- [ ] #<number> — Failure and restart regression coverage.

### Prerequisites

- Current engine resolver behaviour documented.
- Existing updater tests and supported target environments identified.
- Any relevant existing public distribution policy reviewed.

### Shared context

- Backend updater implementation.
- Engine resolution code.
- Health and version identity checks.
- Existing engine-source integrity helpers.
- Relevant verification documentation.

### Invariants

- A previously working engine remains usable after a failed update.
- The bundled media tools remain independently discoverable.
- No new background update activity is introduced.
- No user interaction with a terminal is required.

### Completion evidence

- Independent regression evidence for each member issue.
- All relevant existing gates still pass.
- Platform limitations recorded explicitly.
- Each member issue linked to the implementing PR and its verification evidence.

### Exclusions

- Application self-update mechanisms.
- Changes to release signing policy.
- Unrelated settings redesign.
- General reorganisation of the Rust backend.
Replace placeholder issue numbers with actual references after issue creation.

47.5 Bundle-splitting rules
A bundle should be split if:

It contains more than one unrelated high-risk change.
A component cannot be reviewed independently of a large unrelated refactor.
It mixes a product decision with implementation before the decision exists.
It requires different external approval authorities.
A failure would require rolling back unrelated functionality.
It contains separate application and website deployments whose compatibility has not been established.
It would require an agent to retain more context than can be managed reliably.
It combines routine code cleanup with a behavioural change that needs independent review.
It is likely to create a long-lived integration branch.
Do not make the agent-run label a substitute for normal software engineering discipline.

48. Phase 7 — Release planning and milestone construction
48.1 Rebase the roadmap on the current version
The supplied initial baseline is v0.1.4.

If the current repository has already advanced, the agent must not recreate historical versions or schedule versions below the latest published release.

Use the intended release outcomes from this annual programme and map them onto the next appropriate semantic versions.

Keep a stable distinction between:

Historical releases.
Immediate maintenance releases.
Planned feature releases.
Tentative future release themes.
Unscheduled or demand-dependent work.
48.2 Milestone scope
Each actionable release milestone must contain:

Proposed version.
Release theme.
User-visible outcome.
Primary engineering outcome.
Required release-blocking issues.
Non-blocking stretch work.
Applicable operating systems.
Verification responsibilities.
Dependency constraints.
Required owner actions.
Explicit release criteria.
Known exclusions.
Tentative target window, where appropriate.
Do not treat an aspirational date as proof that a feature has been promised publicly.

48.3 Release milestone body template

# Release: <version> — <outcome>

## Why this release exists

<Short explanation of the user and maintenance problem being addressed.>

## Required outcomes

- [ ] Required outcome with a measurable acceptance condition>
- [ ] <Required reliability or compatibility outcome>
- [ ] <Required documentation and verification outcome>

## Release-blocking issues

- [ ] #<issue> — <short title>
- [ ] #<issue> — <short title>

## Optional improvements

- #<issue> — <short title>

These are not release blockers. Unfinished optional work moves to a later milestone without delaying this release.

## Dependencies

- <Required upstream dependency or infrastructure condition>
- <Required owner decision>
- <Required external verification>

## Verification matrix

| Scenario | Linux | Windows | macOS | Evidence |
|---|---|---|---|---|
| Clean installation | Pending | Pending | Pending | — |
| Upgrade | Pending | Pending | Pending | — |
| Engine health | Pending | Pending | Pending | — |
| Core workflow | Pending | Pending | Pending | — |
| Regression suite | Pending | Pending | Pending | — |

## Release gates

- [ ] Required issues completed and verified.
- [ ] Required CI checks green on the release candidate.
- [ ] Installer artifacts verified.
- [ ] Engine provenance and checksums verified.
- [ ] Application and bundled component licences reviewed.
- [ ] Release manifest validated.
- [ ] English and Russian user-facing changes reviewed.
- [ ] Website download information checked.
- [ ] Known limitations documented.
- [ ] Owner has approved publication.

## Explicit exclusions

- <Feature or platform condition not included in this release>

## Target window

<Tentative date range. State whether this is a planning estimate or a committed deadline.>

## Release evidence

Populated during delivery:

- Release candidate commit:
- CI run:
- Verification report:
- Release URL:
- Website deployment:
- Post-release validation:
GitHub milestones may have practical description or formatting limitations. Keep the GitHub milestone description concise and link to a version-controlled release planning document when the complete specification would be impractical to maintain directly in the milestone.

48.4 Recommended release sequence
The following sequence establishes release intent. Exact version numbers must be reconciled with the current repository before milestone creation.

Milestone	Theme	Main outcome	Planning confidence
v0.1.5	Reliability and dependency continuity	Remove immediate operational risks	High
v0.2.0	Stable desktop foundation	Independently verified installation and core workflows	High
v0.2.x	Maintenance	Address field reports without expanding scope	High
v0.3.0	Architecture and product maturity	Maintainable internals and selected usability improvements	Medium
v0.4.0	Media workflow improvements	First validated expansion of supported workflows	Medium
v0.5.0	Distribution and ecosystem	Sustainable packaging, documentation and ecosystem integration	Medium-low
v0.6.0	Reliability at scale	Resolve measured performance and compatibility constraints	Low
v1.0.0	Stable product	Demonstrated compatibility and sustainable maintenance	Conditional
Do not manufacture empty maintenance releases. A patch version exists to deliver a correction, not to satisfy a monthly schedule.

Do not create a dozen speculative numbered milestones with fixed due dates. Create actionable milestones for the immediate development horizon, and represent later themes through roadmap fields, planning documents and uncommitted release candidates.

48.5 Initial release allocation
Release A — Immediate reliability and dependency continuity

Release B — Stable desktop foundation

Release C — Architecture and product maturity

Release D — Media workflow improvements

Release E — Distribution and ecosystem maturity

Release F — Reliability at scale

48.6 Criteria for considering v1.0.0
v1.0.0 must not be an automatic end-of-year milestone.

Create a decision record for stable-release readiness containing at least the following questions:

Has the application's core workflow been independently verified across all advertised desktop families?
Are the supported operating-system versions accurately documented?
Can an existing installation upgrade without losing ordinary user data?
Are settings, filenames, history and queue recovery sufficiently robust?
Can runtime engine updates fail safely?
Can a new maintainer understand the architecture and reproduce the important build and verification procedures?
Are bundled dependencies sourced and distributed under a documented maintenance process?
Does the release process remain usable under realistic CI capacity conditions?
Are unresolved known limitations clearly communicated?
Is the support burden sustainable for the current maintainer?
Is there evidence that independent users can successfully use the product repeatedly?
Has the owner explicitly approved the stable-product designation?
A large test count alone is not sufficient. Neither is a long list of supported features.

48.7 Release readiness decision values
Every active release milestone must be assigned one of:

Value	Meaning
Not assessed	Verification has not started
At risk	A known dependency or capacity issue threatens delivery
Blocked	At least one mandatory condition cannot currently be satisfied
Candidate	Required implementation is complete; verification remains
Verified	Required evidence exists and release gates pass
Approved	Owner has authorised publication
Published	Release has been published and validated
If the project does not support milestone-level custom fields directly, maintain this information in the linked release-tracking issue or release planning document. Do not duplicate competing sources of truth.

49. Phase 8 — Construct the annual development calendar
49.1 Calendar principles
The calendar is a capacity and dependency planning tool, not a list of public promises.

The owner has prioritised stabilisation, clean code, test coverage, sound architecture, carefully chosen new features, optimisation where justified and further stabilisation.

The development calendar must reflect that order. Marketing, documentation and upstream relations can progress in parallel when they do not compromise technical quality.

49.2 Rolling twelve-month roadmap
Rebase these windows if the assignment is executed later. Preserve urgent external deadlines as real dates rather than silently moving them with the roadmap.

Window	Primary engineering focus	Parallel product and website work	Exit evidence
Dec 2026, remaining days	macOS dependency continuity and updater risk	Establish current documentation accuracy	Known critical risks have owners, mitigations and executable tasks
Jan 2027	Updater reliability, recovery, pipeline continuity	Independent desktop tester recruitment	Tested updater failure paths and release continuity
Feb 2027	Desktop verification, storage and queue reliability	Onboarding, installation help, refreshed screenshots	Verified core desktop workflow and truthful support matrix
Mar 2027	Test architecture, fixtures and coverage gaps	Feedback templates and initial distribution experiments	Important failure scenarios covered and findings triaged
Apr 2027	Bounded backend and command-boundary improvements	README architecture and contributor guidance	Reduced maintenance friction with unchanged user behaviour
May 2027	Frontend state, accessibility and localisation quality	Bilingual site copy and product demonstration	Verified interface parity and improved first-use understanding
Jun 2027	Mid-year stabilisation and release rehearsal	Review market and feature evidence	Documented mid-year quality and product decision report
Jul 2027	First validated feature implementation	Feature documentation and examples	One coherent, tested feature outcome
Aug 2027	Feature stabilisation and compatibility	User feedback and installation friction review	Regression-free feature maintenance release if needed
Sep 2027	Distribution reliability and ecosystem integration	Upstream engagement and listing review	Sustainable distribution decisions and documented outreach status
Oct 2027	Measured performance and resource improvements	Public technical documentation	Repeatable before/after evidence for adopted optimisations
Nov 2027	Regression prevention, upgrade and recovery testing	Contributor experience and annual feedback review	Release-readiness evidence and resolved critical regressions
Dec 2027	Annual stabilisation and maintenance planning	Public retrospective and next roadmap preparation	Owner-reviewed stable-release decision and updated project context
49.3 Capacity allocation by quarter
These percentages are planning defaults, not timesheet requirements.

Work category	Q1	Q2	Q3	Q4
Correctness, stability and recovery	35%	20%	20%	25%
Testing and architecture	25%	30%	15%	20%
CI, dependency and release infrastructure	20%	15%	10%	15%
Validated user-facing improvements	5%	10%	30%	10%
Website, documentation and adoption	10%	15%	15%	10%
Investigation and unplanned maintenance	5%	10%	10%	20%
A critical compatibility regression, dependency discontinuation or serious data-loss problem overrides these allocations.

49.4 Monthly stabilisation rule
Every month should preserve capacity for:

New defects and support requests.
Dependency compatibility changes.
Operating-system changes.
Release and installer verification.
Updating tests for newly discovered regressions.
Documentation corrections.
Review of accumulated technical debt.
Do not fill the entire year with feature tickets and assume maintenance will fit between them.

49.5 Quarterly review requirements
At the end of each quarter, create or update a review issue addressing:

Which planned outcomes were achieved?
Which remain incomplete and why?
Which user-facing failures occurred?
Which categories of failures repeated?
Where is the test strategy still insufficient?
Which planned architectural changes remain justified?
Which features received independent expressions of interest?
What is the current cost of supporting all advertised platforms?
Which upstream or operating-system changes create future risk?
Which deferred items should remain deferred?
Which assumptions about distribution and adoption proved incorrect?
Which maintenance obligations should be removed or simplified?
What should the next quarter explicitly not attempt?
The review must be evidence-driven and may remove work from the roadmap.

50. Phase 9 — Define release and development workflow policy
50.1 Standard development flow

Issue created or reconciled
         ↓
Problem and scope verified
         ↓
Priority, queue, workstream and dependencies assigned
         ↓
Definition of Ready satisfied
         ↓
Ready column
         ↓
Agent or contributor claims bounded work
         ↓
Implementation branch and focused changes
         ↓
Required local gates
         ↓
Pull request and CI verification
         ↓
Review
         ↓
Required manual or integration verification
         ↓
Owner approval and merge
         ↓
Post-merge verification
         ↓
Issue closed and moved to Done
         ↓
Release notes and context updated where applicable
50.2 Definition of Ready
An ordinary implementation issue may enter Ready only when:

 The problem is understandable without reading the entire annual programme.
 The current behaviour has been verified or the uncertainty is explicitly documented.
 The intended behaviour is stated.
 Scope boundaries are clear.
 Acceptance criteria are testable.
 The affected repository is known.
 Relevant source or documentation locations are referenced where useful.
 Required platform coverage is stated.
 Dependencies are resolved or explicitly satisfiable within the same approved unit.
 Required owner decisions have been recorded.
 The estimated size is appropriate for a bounded execution unit.
 The verification procedure is available.
 The task has no unresolved conflict with an existing product boundary.
An investigation issue has a different readiness standard: the question, evidence to collect, constraints, expected decision record and end condition must be clear. It must not require its conclusion to be known in advance.

50.3 Definition of Done
For implementation work:

 Acceptance criteria satisfied.
 Regression test added or the reason for not adding one documented.
 Required automated gates pass.
 Platform-specific checks completed where applicable.
 User-facing strings localised in English and Russian.
 Accessibility implications reviewed.
 Existing local data remains compatible or migration is tested.
 Privacy and dependency requirements remain satisfied.
 No unrelated cleanup included.
 Relevant documentation accurately reflects the change.
 Pull request merged through the repository's normal protection rules.
 Required post-merge verification completed.
 Remaining limitations have linked follow-up issues.
 Project status and release tracking are consistent with GitHub issue state.
For research and decision work:

 The question has been answered or the remaining uncertainty has been bounded.
 Sources and evidence are recorded.
 Alternatives are compared where applicable.
 Costs and long-term maintenance consequences are documented.
 A recommendation or decision is recorded.
 Necessary follow-up issues are linked.
 No implementation is implied to have happened when only research was completed.
For manual verification work:

 Tester environment is recorded without sensitive information.
 Version and installer origin are known.
 Expected and actual results are recorded.
 Failed scenarios have reproducible follow-up issues where appropriate.
 Evidence does not contain private URLs, account information or personal data.
 The exact scope of verification is stated.
50.4 Pull request requirements
A pull request created by a later implementation agent should contain:


## Summary

<What changed and why.>

## Linked work

- Closes #...
- Related to #...
- Agent unit: <ID, if applicable>

## Scope

<What is included and explicitly excluded.>

## Behaviour before and after

<Describe the observable change.>

## Verification

| Gate or scenario | Result | Evidence |
|---|---|---|
| ... | ... | ... |

## Platform impact

- Linux:
- Windows:
- macOS:
- Website:

## Compatibility and migration

<Existing installations, settings, history and queue implications.>

## Privacy and dependency impact

<Relevant changes or no change, with justification.>

## Documentation

<Files updated or reason no documentation update is required.>

## Known limitations and follow-ups

<Links and explicit remaining uncertainty.>

## Release notes

<User-facing summary, or internal-only designation.>
Repository-specific conventions take precedence if they already provide equivalent information.

50.5 Branch and merge discipline
Preserve existing branch protection.
Do not use direct pushes to protected branches as a substitute for normal review.
Do not approve an agent's own work on behalf of the owner.
Do not treat a green pull request as merged.
Do not close acceptance work merely because a pull request has been opened.
Use the repository's established branch naming conventions.
Keep unrelated work out of the same branch.
Do not recreate old branches, tags or tracking references that no longer serve an active function.
50.6 Emergency maintenance lane
The board must support urgent operational maintenance without reorganising the entire backlog.

An emergency issue qualifies when an existing supported workflow is substantially unusable, user data is at risk, a release path is unavailable when needed or an external dependency introduces an imminent discontinuity.

Required handling:

Record evidence and affected scope.
Assign the highest justified priority.
Explicitly mark the issue as an expedited item.
Identify the narrowest correction that restores expected operation.
Add regression evidence where practical.
Verify the correction against the relevant platforms.
Complete normal review and release gates.
Create separate follow-ups for broader cleanup rather than expanding the emergency change.
Review whether the incident requires a permanent test, alert, dependency policy or architectural improvement.
An emergency lane must not become a routine mechanism for bypassing verification.

51. Phase 10 — Configure maintenance and review tasks
51.1 Recurring work model
Use a small number of reusable maintenance checklists and scheduled review issues rather than creating hundreds of nearly identical tickets for the year.

Activity	Frequency	Expected effort	Output
New issue triage	Weekly when active	Small	Categorised reports and clear next actions
Upstream dependency review	Weekly or on reported breakage	Small	Compatibility notes and necessary follow-ups
CI and release health	Monthly	Small	Failure categories and maintenance priorities
Documentation freshness	Monthly and on relevant changes	Small	Corrected instructions and context
Desktop compatibility review	Quarterly and major OS changes	Medium	Updated support evidence
Test strategy review	Quarterly	Medium	Important uncovered behaviour identified
Architecture review	Quarterly or major boundary changes	Medium	Recorded decisions and bounded improvements
Website content review	Quarterly and on releases	Small	Accurate downloads, screenshots and copy
Privacy and licensing review	Quarterly and on dependency changes	Medium	Verified obligations and documented changes
Product feedback review	Monthly once feedback exists	Small	Evidence-backed prioritisation
Distribution channel review	Quarterly	Small	Continue, change or discontinue decision
Annual maintenance review	Annually	Medium	Next annual context and project direction
51.2 Maintenance issue template

# Maintenance review — <area> — <period>

## Purpose

<Why this review is necessary.>

## Review scope

- [ ] <Current documented condition>
- [ ] <Relevant upstream change>
- [ ] <Relevant operating-system or dependency change>
- [ ] <Relevant CI or release evidence>
- [ ] <User-reported change, if any>

## Findings

| Finding | Evidence | Impact | Follow-up |
|---|---|---|---|
| ... | ... | ... | ... |

## Decisions

- Continue:
- Improve:
- Retire:
- Investigate:

## New work created

- <Issue links or none required>

## Completion condition

This review is complete when all important findings have a recorded disposition. It does not require all resulting implementation work to be completed in the same issue.
51.3 Avoid unnecessary maintenance automation
Do not add workflows simply to create recurring issues if a GitHub project view, a maintenance checklist or a manually created quarterly review ticket is sufficient.

Automated recurring issue creation may be proposed separately when its maintenance cost and benefits are understood. It must avoid duplicate tickets, notification noise and excessive workflow permissions.

52. Phase 11 — Validate the resulting GitHub project
The assignment is not complete merely because many issues have been created.

The resulting project must be usable, navigable and internally consistent.

52.1 Structural validation
Verify:

 The intended existing project has been updated, not an accidental duplicate.
 Existing issue history remains available.
 Existing issue numbers have not been replaced unnecessarily.
 All required repositories are represented.
 Every active planning issue has a valid project status.
 Every actionable issue has a priority and execution queue.
 Every actionable issue has a workstream and task type.
 Applicable platform assignments are present.
 Existing scope-boundary decisions retain an explicit disposition.
 Completed work remains distinguishable from unverified work.
 Release-related issues are associated with the correct repository milestone or release-tracking item.
 Cross-repository links resolve correctly.
 No unnecessary duplicate projects, milestones or labels exist.
 No new unmanaged taxonomy has been introduced.
52.2 Readiness validation
For each item in the first execution queue, confirm:

The issue can be understood by an agent starting with a fresh conversation.
The expected output is concrete.
The task can be completed without rediscovering the entire repository.
The scope can fit within the intended unit of work.
The issue describes the relevant failure or maintenance problem.
The dependencies are recorded with GitHub links.
The acceptance criteria are observable.
The evidence requirements are appropriate.
The required owner actions are known.
No required decision is disguised as a technical implementation detail.
It does not contradict documented privacy or product boundaries.
The issue is not simply an empty placeholder for a broad ambition.
If an issue fails a readiness criterion, improve it or move it to an appropriate non-ready status.

52.3 Dependency validation
The agent must examine the dependency graph and report:

Circular dependencies.
Blocked tasks without identifiable blockers.
Ready tasks depending on unresolved prerequisite decisions.
Conflicting issue scopes.
Two proposed work units modifying the same high-risk code at the same time.
Release blockers incorrectly scheduled after their target release.
Cross-repository prerequisites with no corresponding linked issue.
Discovery work incorrectly classified as approved implementation.
Remove circular scheduling by splitting the relevant problem into a decision, a prerequisite and a subsequent implementation task where necessary. Do not remove genuine technical dependencies simply to make a graph appear clean.

52.4 Label and field validation
Check the resulting taxonomy for:

Duplicate labels with equivalent meanings.
Contradictory priorities.
More than one mutually exclusive execution queue.
More than one mutually exclusive size classification.
Platform labels inconsistent with issue scope.
Missing task types.
Suggested agent-unit groupings that no longer make sense.
Labels containing temporary personal notes or sensitive content.
Stale labels inherited from earlier project phases.
When existing labels cannot safely be removed without affecting historical issues, preserve them and document their legacy status instead of deleting them indiscriminately.

52.5 Issue quality sampling
Perform detailed review of:

Every highest-priority issue.
Every first-queue issue.
Every release-blocking issue.
Every issue requiring an owner decision.
Every issue describing a permanent scope boundary.
At least one representative issue from every remaining engineering and business workstream.
Score sampled issues against this rubric:

Category	Score
Problem and motivation	0–2
Current verified context	0–2
Clear scope and exclusions	0–2
Acceptance criteria	0–2
Verification instructions	0–2
Dependencies and sequencing	0–2
Human readability	0–2
Fresh-agent executability	0–2
Appropriate risk and privacy considerations	0–2
Correct board metadata	0–2
Maximum	20
Scoring:

0: Missing or materially inadequate.
1: Present but incomplete or ambiguous.
2: Clear and sufficient for the intended work.
Required quality:

First queue and release blockers: at least 18/20.
Other implementation-ready work: at least 16/20.
No first-queue issue may score zero for acceptance criteria, verification or scope.
Improve deficient issues before completing the assignment. Record the sampling method and results. Do not claim that every issue received a manual quality review if only a sample was inspected.

52.6 Project usability acceptance scenarios
The final project should allow the owner to answer the following questions without reading the entire annual assignment:

Owner question	Expected way to answer
What should I work on next?	First execution queue, filtered to Ready
What can one agent accomplish in a single run?	Agent-unit grouping or execution view
What is currently blocking a release?	Release blockers view
Which work requires my personal approval?	Owner decisions view
What can be done without touching application code?	Documentation, site, discovery and community views
What can run independently alongside a backend issue?	Dependency and affected-area information
What was completed this quarter?	Completed work filtered by available completion information
Which issues are deliberately deferred?	Deferred or scope-boundary view
What should not be implemented at all?	Permanent exclusion record
Which features are supported by user evidence?	Product discovery items linked to supporting evidence
What work improves reliability rather than adds features?	Reliability, testing and maintenance views
What has not been verified on real hardware?	Desktop verification and evidence tracking
What is needed for the next release?	Release milestone and release-tracking issue
Which items concern the website?	Repository or website workstream filter
What are the long-term architectural concerns?	Architecture roadmap and decision records
If a view cannot be created through the available integration, document the exact intended filter, grouping and sorting instructions for the owner. Do not report an uncreated view as configured.

53. Phase 12 — Produce the owner and agent handoff package
The planning agent must leave behind a concise entry point for daily use.

The annual programme provides depth. The handoff package provides navigation.

53.1 Required handoff documents
Use existing repository conventions where they exist. The following structure is illustrative and must be reconciled with the actual documentation layout.


docs/
└── planning/
    ├── README.md
    ├── annual-programme.md
    ├── roadmap.md
    ├── project-board.md
    ├── execution-queues.md
    ├── agent-work-units.md
    ├── release-policy.md
    ├── decision-register.md
    ├── risk-register.md
    └── verification-summary.md
Not every document needs to be a separate file. Prefer a smaller set of well-maintained documents if the repository already has a strong documentation structure.

Do not introduce ten near-identical documents that repeat the same issue inventory.

53.2 Source-of-truth responsibilities
Information	Authoritative location
Current implementation behaviour	Source code and verified tests
Current issue scope and acceptance criteria	GitHub issue
Current execution status	GitHub Project and linked issue state
Current release commitment	GitHub milestone and release-tracking issue
Long-term direction	Approved planning or roadmap document
Architectural decisions	Architecture decision records or equivalent
Product boundaries	Approved project plan and relevant decisions
Current release information	Published release and validated manifest
Agent operating rules	AGENTS.md
Current technical handoff	CONTEXT.md
Historical decisions and work	Existing iteration records and merged pull requests
Generated snapshots must state their generation date and must not claim to remain current indefinitely.

53.3 Planning index template

# Winch — Development planning index

Last reconciled: <UTC date>
Application baseline: <version and commit>
Website baseline: <commit>
GitHub project: <URL>

## Start here

- Current project board: <URL>
- First execution queue: <URL>
- Active release: <URL>
- Owner decisions: <URL>
- Agent work units: <URL or document>
- Verification gaps: <URL>
- Current roadmap: <URL or document>

## Current engineering priorities

1. <Priority and linked issues>
2. <Priority and linked issues>
3. <Priority and linked issues>

## Important constraints

- <Current permanent product boundaries>
- <Current operational constraints>
- <Current external dependencies>

## How to start an agent run

1. Select one Ready issue or one approved agent work unit.
2. Read the relevant repository instructions and linked issue context.
3. Reconcile the issue against current main.
4. Implement only the authorised scope.
5. Follow normal testing, review and merge policy.
6. Update issue evidence and project status truthfully.

## How to change the roadmap

<Where decisions are recorded and how corresponding issues are updated.>
53.4 Agent work-unit registry
Each suggested work unit must have an accessible record containing:

Field	Requirement
Unit ID	Stable identifier
Title	Human-readable outcome
Included issues	Actual GitHub links
Execution order	Explicit sequence or independent tasks
Repository	Application, website or coordinated work
Required context	Minimal file and document list
Shared change surface	Components expected to be touched
Prerequisites	Actual linked dependencies
Agent suitability	Single run, split runs, human-assisted or owner-only
Expected pull requests	One focused PR or explicitly separated PRs
Verification	Required automated and manual evidence
Owner dependency	Approval, hardware, credentials, funding or none
Stop conditions	Conditions preventing safe completion
Status	Proposed, Ready, Active, Completed or Superseded
The registry may be implemented as tracking issues, project fields, planning documents or a combination. The agent must avoid maintaining two competing lists by hand.

53.5 First ten executable work units
At completion, provide a ranked list of the first ten realistic execution units based on the actual reconciled backlog.

The following is an expected ordering pattern, not an instruction to recreate duplicate work:

Order	Intended outcome	Typical execution mode
1	macOS dependency continuity decision and verified requirements	Investigation and bounded planning
2	Implement the approved macOS dependency continuity solution	Implementation, after decision
3	Engine updater integrity and controlled failure handling	Focused backend implementation
4	Update recovery, concurrency and interruption regression tests	Focused backend implementation or combined with unit 3 if suitably small
5	Package and release-path continuity verification	CI and integration verification
6	Desktop verification protocol and safe test fixtures	Verification infrastructure
7	Windows and macOS independent desktop evidence	Human-assisted verification
8	Queue, storage and migration reliability gaps	Bounded regression-test units
9	Architecture inventory and highest-value maintainability decisions	Engineering investigation
10	README, installation information and website consistency	Coordinated documentation work
The agent must replace these illustrative outcomes with the actual issue numbers and grouping identifiers created or reconciled during execution.

The first ten units do not all need to be Ready at once. Distinguish:

Ready now.
Ready after a named prerequisite.
Ready after an owner decision.
Human-assisted.
External dependency.
Do not imply that a downstream implementation unit can start before its required decision exists.

54. Reusable prompts for subsequent implementation agents
These prompts are part of the handoff package. Replace placeholders with the actual project URLs, issue IDs and repository conventions established during planning.

54.1 Single-issue implementation prompt

# Winch — Execute one approved GitHub issue

Repository: <repository URL>
Issue: <issue URL>
Project: <project URL>

You are implementing one existing, approved issue in the Winch project.
Do not redesign the annual roadmap or expand the issue into unrelated work.

## Before implementation

1. Read the issue, acceptance criteria, dependencies and linked decisions.
2. Read AGENTS.md and the relevant sections of CONTEXT.md.
3. Check the current branch, repository state and protected-branch policy.
4. Confirm the issue is still applicable to current main.
5. Locate the smallest relevant code and test surface.
6. Confirm required tools and verification environments are available.
7. Identify any conflict between the issue and current project behaviour.

## Implementation

- Preserve working behaviour outside the approved scope.
- Add regression evidence for the reported problem where applicable.
- Prefer simple changes to speculative abstractions.
- Keep application text localised in English and Russian.
- Preserve the existing privacy, accessibility and licensing boundaries.
- Follow repository-specific test and formatting conventions.
- Do not modify unrelated dependencies, workflows or application behaviour.
- Do not introduce new external services without approval.
- Do not close related issues merely because they are nearby in the codebase.

## Verification

1. Execute the issue-specific verification procedure.
2. Execute applicable repository gates.
3. Record the actual commands, results and relevant environment information.
4. Distinguish automated tests from manual verification.
5. Record anything that could not be verified.
6. Check for unintended changes before committing.

## Delivery

- Create a focused branch and reviewable commit history.
- Open a pull request referencing the issue.
- Include evidence against every acceptance criterion.
- Respect owner-controlled merging and branch protection.
- Update the project status to reflect the actual delivery stage.
- Leave the repository and handoff documentation consistent.
- Do not publish a release unless this issue explicitly authorises it.

## Completion report

Provide:

- Issue URL.
- Pull request URL.
- Summary of implemented behaviour.
- Acceptance-criteria results.
- Test and CI evidence.
- Remaining limitations.
- Owner actions, if required.
54.2 Combined implementation-unit prompt

# Winch — Execute an approved combined implementation unit

Implementation unit: <unit identifier>
Project: <project URL>
Repositories: <repository URLs>

Included issues:
- <issue URL>
- <issue URL>
- <issue URL>

The listed issues have been identified as suitable for one coordinated
agent run. They remain independently reviewable work items.

Before starting:

1. Read each issue in full.
2. Confirm all dependencies and owner decisions are satisfied.
3. Confirm their combined scope is still coherent on current main.
4. Identify overlapping files, tests and architectural boundaries.
5. Establish an implementation order that preserves working intermediate states.
6. Identify any issue that should no longer be combined.

During implementation:

- Maintain a separate acceptance checklist for every issue.
- Share supporting code only where the shared responsibility is genuine.
- Keep commits logically separable.
- Do not treat the combination label as permission to expand scope.
- Do not combine unrelated dependency upgrades with application changes.
- Use separate repository pull requests for cross-repository work.
- Preserve compatibility during any staged cross-repository rollout.

Verification:

- Run the combined applicable quality gates.
- Map each verification result back to the relevant issue.
- Check interactions between the delivered changes.
- Record independent evidence for platform-specific acceptance requirements.

Delivery:

- Open one coherent PR per repository where appropriate.
- Link every included issue explicitly.
- Explain why these issues were delivered together.
- Do not mark an individual issue complete unless its own acceptance criteria pass.
- Report deferred or blocked components separately.
- Respect owner approval and repository protection.
54.3 Investigation and architecture-decision prompt

# Winch — Execute a bounded investigation

Issue: <issue URL>
Decision required: <decision>

This is a research or architecture-decision task, not an unrestricted
implementation task.

Read the current repository evidence and establish:

1. The concrete problem.
2. The existing behaviour and architecture.
3. The constraints that must remain true.
4. The cost of doing nothing.
5. At least two realistic alternatives, including retaining the current design.
6. The recommended option and its supporting evidence.
7. Expected migration and compatibility implications.
8. Testing and rollback requirements.
9. Maintenance burden and external dependencies.
10. Remaining uncertainties and owner decisions.

Record findings in the location specified by the issue.

Produce follow-up implementation issues only when authorised and when the
investigation provides sufficient information to make them actionable.

Do not introduce a production dependency or perform a large refactor merely
to demonstrate that an alternative is possible.
54.4 Verification-only prompt

# Winch — Verify an existing implementation

Issue: <issue URL>
Build or release: <version / commit / artifact>
Platform: <operating system and architecture>

The objective is to establish truthful verification evidence.

- Confirm the identity of the tested artifact.
- Record the operating system, architecture and relevant application versions.
- Execute the specified acceptance scenarios.
- Use controlled, authorised test material.
- Distinguish clean installation from an upgraded installation.
- Record pass, fail, blocked or not applicable for every scenario.
- Preserve relevant non-sensitive evidence.
- Do not expose personal data, credentials or private media URLs.
- Do not silently repair unrelated defects during verification.
- Create or link reproducible defect reports for failures.
- Identify which observations require human judgement.

An installer that exists is not necessarily a working installation.
A passing engine probe is not necessarily a working graphical application.
Do not claim a verification level that was not actually achieved.
54.5 Release-preparation prompt

# Winch — Prepare an approved release

Milestone: <milestone URL>
Target version: <approved version>
Release candidate: <commit SHA>

Read the current release procedure, repository guidance, milestone issues,
release workflows and verification requirements.

Confirm:

- Required milestone issues are complete or explicitly deferred by the owner.
- The candidate commit is the intended release commit.
- Required CI pipelines and release rehearsals are successful.
- Version metadata agrees across applicable files.
- Required installer formats and architectures are present.
- Dependency provenance, integrity and licence requirements are satisfied.
- The relevant installation, upgrade and recovery scenarios have evidence.
- Documentation and website changes are coordinated.
- Release notes describe actual delivered changes and known limitations.
- The previous supported release and recovery procedure remain available.

Do not create or publish the release until all mandatory gates pass and
required owner authorisation has been received.

After authorised publication, verify asset availability, sizes, checksums,
manifest consistency, release links and the live website. Record the actual
results rather than assuming publication succeeded.
54.6 Website content and design prompt

# Winch — Execute an approved website improvement

Repository: auxfix/winch-site
Issue: <issue URL>
Related application release: <version>

Read the site repository instructions, application brand conventions and
current release metadata.

- Preserve the static, low-maintenance architecture unless the issue explicitly
  authorises an approved architectural change.
- Keep English and Russian content equivalent in meaning.
- Use natural, audience-appropriate language in each locale.
- Confirm all screenshots represent actual application behaviour.
- Do not exaggerate site support, compatibility, privacy or performance.
- Preserve keyboard operation, accessible contrast and reduced-motion support.
- Verify responsive layouts and download links.
- Avoid unnecessary external scripts, fonts, embeds and tracking.
- Preserve legal and privacy documentation.
- Run the website build, tests and applicable accessibility checks.
- Include before-and-after evidence at the relevant viewport sizes.

Do not add an administration backend merely to simplify an isolated content edit.
55. Mandatory planning-agent execution sequence
The agent receiving this annual assignment must execute the planning work as a controlled operation. The following sequence determines how the proposals in this document become a real GitHub backlog.

Stage 1 — Establish current reality
 Confirm authenticated GitHub identity and available permissions.
 Confirm access to both repositories and the existing project.
 Read repository-specific agent instructions.
 Confirm current branches, release versions and default branches.
 Inventory open and closed issues relevant to the proposed work.
 Inventory existing labels, milestones, project fields and views.
 Record existing project item identities and field values.
 Identify active automations and protected-branch requirements.
 Identify factual discrepancies between this assignment and current repository state.
 Establish a timestamped baseline before making planning changes.
The December 2026 report is a starting point, not an instruction to overwrite newer repository facts.

Stage 2 — Build the reconciliation inventory
For every proposed work item, classify it as one of:

Classification	Required handling
Existing and sufficient	Retain and attach the appropriate planning metadata
Existing but underspecified	Enrich the existing issue without losing original context
Existing but obsolete	Document why it no longer applies; preserve its history
Already implemented	Link existing implementation and verification evidence
Partially implemented	Define only the remaining gap
New and actionable	Create a detailed implementation or verification issue
New but requires discovery	Create a bounded investigation issue
Owner decision required	Record an explicit decision item
External dependency	Record the external dependency and readiness conditions
Deferred by policy	Preserve the scope boundary and avoid active scheduling
Permanently excluded	Preserve the documented exclusion
Do not create one new issue for every heading in this assignment without performing this reconciliation.

Stage 3 — Produce a proposed mutation manifest
Before changing the project, prepare an internal or repository planning manifest containing:

Existing issue references.
Proposed new issues and stable planning identifiers.
Proposed changes to existing issue descriptions.
Existing and required label names.
Existing and required custom fields.
Milestone mappings.
Queue and priority mappings.
Parent-child relationships.
Dependency relationships.
Suggested implementation units.
Project view requirements.
Items requiring an owner decision.
Operations that cannot be performed with the available API or permissions.
Use the manifest to identify contradictory classifications, duplicate issues, reference errors and unnecessary work before writing to GitHub.

Stage 4 — Establish the planning infrastructure
Apply the agreed non-destructive label, field, milestone and project configuration changes before bulk issue creation.

Preserve useful existing configuration. Rename a field only when the rename is clearly compatible with current usage and existing automation. Prefer an additive change when the consequence of a destructive operation is uncertain.

Verify each configuration operation through a subsequent read.

Stage 5 — Reconcile existing issues
Process existing issues before creating replacements.

In particular:

Reconcile the existing macOS FFmpeg continuity issue.
Reconcile the obsolete planning-lock issue.
Preserve explicit product exclusions.
Correct genuinely misleading planning classifications.
Preserve issue numbers and useful historical comments.
Link existing implementation evidence where available.
Do not reopen historically completed work merely because it appears in this annual assignment.
Stage 6 — Create new issues in controlled batches
Use small, logically grouped batches. A recommended order is:

Immediate continuity and correctness risks.
Integrity, recovery and reliability.
Desktop verification and test infrastructure.
Architecture analysis and code-quality work.
CI/CD and release engineering.
Documentation and contributor experience.
Website quality, accessibility and content.
Product validation and organic feature discovery.
Community, upstream collaboration and public communication.
Evidence-dependent optimisation and longer-term decisions.
After each batch, retrieve the created issues, verify required metadata and resolve references before proceeding.

Avoid triggering excessive notifications through redundant comments, repeated edits or artificial mentions. Respect GitHub's rate limits and use resumable operations.

Stage 7 — Construct relationships and scheduling
After all referenced issue identifiers exist:

 Link parent and child issues where supported.
 Add explicit blocker and prerequisite relationships where supported.
 Add readable dependency references to issue bodies when native relationships are unavailable.
 Assign the appropriate execution queue.
 Assign the applicable milestone or discovery horizon.
 Populate approved implementation-unit identifiers.
 Identify the independently runnable work.
 Identify the owner-dependent work.
 Identify the human-verification work.
 Validate that the dependencies contain no circular blocking chains.
The existence of a GitHub issue is not sufficient evidence that it is ready for implementation.

Stage 8 — Validate project views and work selection
Confirm that a maintainer can use the configured project to answer the following questions without reading this entire annual assignment:

What should I work on next?
Which immediate risks are unresolved?
Which items can one agent execute independently?
Which items should be combined into one agent run?
Which tasks need my personal decision?
Which tasks require a Windows or macOS desktop?
Which release is currently being prepared?
What is preventing that release?
Which work belongs to the website rather than the application?
What is deliberately deferred?
What has actually been delivered and verified?
What has changed since the last planning review?
Where GitHub does not expose a required view-editing capability through the available interface, provide exact manual configuration instructions, including view name, layout, filters, grouping, sorting and visible fields. Do not report such a view as created.

Stage 9 — Deliver the planning documentation
Prepare the agreed planning documentation through reviewable changes in the appropriate repositories.

Cross-reference live GitHub issue URLs rather than inventing issue numbers or copying an entire backlog into several competing documents.

Repository documentation should explain the programme, operating model, dependencies and decision boundaries. GitHub issues should contain the executable work.

Stage 10 — Perform a final inventory and deliver the handoff
Read the resulting project and issue metadata from GitHub after all mutations.

Compare actual results with the planning manifest. Resolve omissions that are within the authorised planning scope. Document remaining limitations and provide a complete owner handoff.

56. Planning operation safety, resumability and data preservation
The planning agent is authorised to organise the project, not to damage its existing institutional memory.

56.1 Non-destructive operating rules
Never delete the existing GitHub project to obtain a cleaner layout.
Never recreate an existing issue merely to obtain a preferred title format.
Never delete meaningful issue descriptions, comments or historical evidence.
Never remove an existing label before determining which issues and automation depend on it.
Never delete or transfer repository ownership, branches, tags, releases or project history as part of this assignment.
Never rewrite repository history during planning.
Never weaken branch protection or required checks to facilitate planning-document changes.
Never create production credentials, purchase services or modify billing arrangements.
Never publish upstream messages, marketing posts or partnership announcements without explicit owner approval.
Never silently convert a permanent product exclusion into a roadmap commitment.
56.2 Idempotent creation and update policy
Every newly introduced work item must have a stable, unique planning identifier independent of its eventual GitHub issue number.

Use a consistent machine-readable marker in the issue body or an agreed project field, for example:


<!-- winch-work-id: <stable-work-id> -->
Before creating an item:

Search both relevant repositories for its stable identifier.
Check existing issues with substantially equivalent titles and scope.
Check relevant closed issues and accepted decisions.
Confirm that an existing broader issue cannot be refined instead.
Check that a corresponding draft project item does not already exist.
Create only if no appropriate existing record is found.
On a subsequent run, update only fields owned by the planning process. Preserve substantive human edits made since the previous inventory.

If an operation returns an ambiguous result, read the resource again before attempting another creation.

56.3 Recovery procedure
Maintain a resumable operation ledger with the following minimum fields:

Field	Description
Stable work ID	Annual planning identifier
Operation	Create, enrich, link, classify or configure
Target	Repository, issue, milestone or project resource
Previous state	Relevant pre-change values
Intended state	Planned values
Result	Pending, successful, failed, skipped or owner-required
Resource URL	Actual resulting GitHub resource
Timestamp	UTC operation time
Follow-up	Required remediation or manual action
The ledger must not contain authentication tokens, personal credentials or unnecessary private environment information.

If a batch fails, preserve successful operations. Reconcile the current state and resume from the first incomplete operation. Do not recreate the entire project or repeat successful mutations blindly.

57. Final audit — Definition of Done for the planning assignment
This section defines completion of the current assignment, not completion of the year's engineering programme.

57.1 Repository and evidence audit
 Current application and site repository states were inspected.
 Current release and default branch information was verified.
 Existing project metadata was inventoried before modification.
 All relevant existing issues were reconciled.
 Existing product exclusions were preserved.
 Historical completion claims were distinguished from newly verified evidence.
 Known technical and operational risks were represented in the resulting backlog or explicitly reconciled.
 No outdated assumption from the original v0.0.2 assignment was treated as current authority.
57.2 Issue-quality audit
Every active implementation issue must have:

 A stable identifier and descriptive title.
 A clear user, maintainer or operational problem.
 Evidence or justification for its existence.
 A defined scope and explicit exclusions.
 A required outcome rather than only a suggested implementation.
 Relevant repository and technical context.
 Acceptance criteria that can actually be verified.
 A proportionate test or verification procedure.
 Relevant failure and recovery considerations.
 Explicit prerequisite relationships.
 Priority and execution queue.
 Appropriate area and work-type classification.
 Size or complexity estimate.
 Milestone or documented reason for being unscheduled.
 A delivery or implementation-unit classification.
 Human or owner requirements where applicable.
 A clear completion condition.
A discovery issue must instead have a bounded question, evidence requirements, decision criteria and a defined output. It must not masquerade as an approved implementation.

57.3 Project organisation audit
 The original project remains accessible with its meaningful history intact.
 Both repositories' relevant work is discoverable.
 The workflow supports intake, readiness, implementation, review, verification, blocking, completion and deferral.
 The maintainer can distinguish priority from execution sequence.
 Milestones reflect coherent delivery outcomes.
 Deferred features are not mixed into the immediate implementation queue.
 Owner-dependent work is discoverable separately.
 Combined-agent implementation units are identifiable.
 Human-testing requirements are visible.
 Existing completed issues retain accurate status.
 No active task depends on an unresolved circular prerequisite.
 Required project views exist or unsupported view operations are explicitly documented.
57.4 Release and development planning audit
 A rolling development horizon is documented.
 Stabilisation precedes substantial product expansion.
 Immediate dependency risks have explicit treatment.
 Architecture and clean-code work is connected to actual maintenance problems.
 Test coverage prioritises important behaviour and failure paths.
 Optimisation work requires baseline evidence.
 Features are differentiated from feature-discovery tasks.
 Website work is coordinated with application releases.
 Upstream relationship work respects independent-project status and owner approval.
 Public communication tasks contain truthful evidence requirements.
 Release gates and verification levels are defined.
 Dates are distinguished from unconditional release promises.
 Recurrent maintenance is represented without pre-creating excessive repetitive issues.
57.5 Machine-checkable consistency targets
The planning agent must calculate and report these values from the final inventory:

Metric	Acceptance condition
Duplicate stable work identifiers	Zero
Newly created duplicate issues	Zero
Active work items without an area	Zero
Active work items without priority	Zero
Active work items without queue classification	Zero
Implementation issues without acceptance criteria	Zero
Ready issues with unresolved mandatory dependencies	Zero
Circular blocking relationships	Zero
Permanently excluded features scheduled for implementation	Zero
Release-blocking work without a named outcome	Zero
Broken planning references introduced by this run	Zero
Unexplained destructive mutations	Zero
Public endorsement claims without official approval	Zero
Use a narrow, maintainable validation mechanism where one is justified. Do not introduce a large custom project-management application merely to validate GitHub's existing metadata.

58. Required handoff package
The owner must receive an actionable handoff that makes it possible to select tomorrow's work without another annual planning exercise.

58.1 Project configuration handoff
Include:

Direct project URL.
Links to configured project views where available.
Field definitions and their intended use.
Label dictionary.
Status-transition rules.
Priority interpretation.
Execution-queue interpretation.
Milestone interpretation.
Implementation-unit naming convention.
Any remaining manual GitHub interface configuration.
58.2 Issue inventory handoff
Provide a generated inventory of the resulting issues with:

Column	Content
Work ID	Stable planning identifier
GitHub issue	Actual clickable issue link
Title	Current GitHub title
Repository	Application or website
Work type	Bug, maintenance, research, decision, verification, etc.
Area	Primary affected subsystem
Priority	Urgency and consequence
Queue	Recommended execution sequence
Status	Current real workflow position
Milestone	Delivery horizon, where applicable
Size	Relative implementation complexity
Unit	Suggested combined-agent run
Dependencies	Actual prerequisite issue links
Owner action	Required decision or access
Produce an appropriate machine-readable export as well as a human-readable summary when supported by the available environment.

58.3 First executable work handoff
Provide a ranked list of the first independently executable implementation units.

For each unit, include:

Unit identifier.
Actual issue URLs.
Why this unit appears at this point in the queue.
Required repository access.
Required operating systems or other infrastructure.
Named prerequisites.
Likely files or architectural boundaries involved.
Expected artefact or pull request.
Mandatory verification.
Whether explicit owner involvement is required.
A ready-to-use implementation prompt using the templates in Section 54.
Do not place ten nominally high-priority tasks into the first runnable list if only two are genuinely ready.

58.4 Owner-decision register
Collect outstanding owner decisions in one location.

For each decision, provide:

The precise decision required.
Why it cannot be made automatically.
Whether it is a product, funding, legal, operational or public-communication decision.
Available alternatives.
Recommended default.
Consequence of remaining undecided.
Relevant issue URL.
A realistic point by which the decision matters.
Do not ask the owner to decide ordinary implementation details that can be handled safely within existing repository conventions.

58.5 Remaining manual operations
List every operation the planning agent could not perform, including the exact reason and instructions for completion.

Examples include unsupported project-view configuration, missing organisation permissions, owner-only protected-branch merges, financial commitments and public correspondence requiring personal approval.

An incomplete operation must be labelled incomplete. A detailed instruction for completing it is not equivalent to completion.

59. Required final notification from the planning agent
Send one consolidated final report after the actual planning operations and validation have completed, or an early-stop report if the available permissions or environment prevent safe continuation.

Use the following structure and populate every value from real evidence.


# Winch — Annual Programme Planning Completed

## 1. Result

Overall status: COMPLETE / PARTIAL / BLOCKED
Planning timestamp: <UTC timestamp>
Application repository: <URL and inspected commit>
Website repository: <URL and inspected commit>
Project: <URL>

## 2. Baseline and resulting inventory

| Metric | Before | After |
|---|---:|---:|
| Open application issues | | |
| Open website issues | | |
| Project items | | |
| Completed items | | |
| Active implementation issues | | |
| Discovery issues | | |
| Deferred items | | |
| Owner decision items | | |
| Milestones | | |
| Labels | | |
| Project fields | | |

## 3. GitHub planning changes

- Existing issues enriched:
- New issues created:
- Existing issues retained without changes:
- Duplicate proposals avoided:
- Existing scope exclusions preserved:
- Milestones created or updated:
- Project views created or verified:
- Documentation PRs opened:

## 4. Execution queues

Provide counts and direct issue or project links for each queue.
Explain the readiness of the first queue.

## 5. Release outline

| Milestone | Intended outcome | Current blockers | Exit conditions |
|---|---|---|---|

## 6. First recommended agent runs

| Rank | Unit ID | Issues | Expected result | Prerequisites |
|---:|---|---|---|---|

Include immediately reusable prompts for the genuinely ready units.

## 7. Immediate risks

List dated dependencies, unresolved reliability problems and important
verification gaps, with actual issue links.

## 8. Owner decisions

List only decisions that require the owner's authority or judgement.

## 9. Validation results

Report all consistency checks, remaining omissions and manual configuration.

## 10. Deliverables

- Planning-document PRs:
- Project views:
- Issue inventory:
- Implementation-unit inventory:
- Decision register:
- Remaining manual operations:

## 11. Recommended first action

Identify one concrete, genuinely ready action and provide its direct URL.
A partial report must distinguish successful mutations, unattempted work, failed operations and remaining recovery steps. Do not claim that the project is ready for autonomous implementation if the actual issue descriptions or project configuration remain insufficient.

60. Final authority statement
The objective of this assignment is to transform Winch's existing technical achievements and accumulated project knowledge into a usable, maintainable and prioritised programme of work for approximately the next year.

The planning agent has authority to investigate the current repositories, reconcile the backlog, improve issue descriptions, create justified GitHub issues, organise labels and milestones, configure the existing project within available permissions, establish issue relationships and prepare reviewable planning documentation.

The planning agent does not have blanket authority to implement the annual programme during this planning run.

In particular, it must not:

Start an unapproved application refactor.
Rewrite production architecture.
Implement speculative features.
Change release binaries or publish a release.
Start a new external service or administration backend.
Purchase signing certificates or other services.
Introduce telemetry or monetisation.
Contact external maintainers on the owner's behalf.
Represent Winch as an official or endorsed yt-dlp interface.
Override branch protection or owner-controlled decisions.
These actions belong to the individual future assignments created through this process.

The resulting backlog should support deliberate execution, not merely demonstrate that a large number of issues were created.

A smaller set of well-researched, correctly sequenced, independently verifiable issues is preferable to a larger collection of speculative tickets with unclear outcomes.

The programme must remain adaptable. If user evidence, dependency availability, upstream changes or maintenance costs invalidate an assumption, future work should change accordingly without losing the permanent product boundaries or the project's history.

The governing priorities are:

Protect existing users and working behaviour.
Stabilise critical dependencies and recovery paths.
Keep the code understandable, testable and maintainable.
Improve architecture where demonstrated complexity justifies it.
Make the application and website trustworthy and approachable.
Develop useful features that fit the product naturally.
Optimise measured bottlenecks rather than imagined ones.
Build constructive relationships with users and upstream projects.
Grow without compromising privacy, independence or maintainability.
Stabilise again after every meaningful expansion.
The final product of this planning assignment is a working GitHub project from which the owner can select one issue or one coherent implementation unit, hand it to an LLM agent, review the result, merge it safely and proceed to the next item with minimal rediscovery.

End of assignment — Winch Annual Engineering, Product & Growth Programme.