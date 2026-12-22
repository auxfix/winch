# Annual programme — December 2026 to December 2027

Planning baseline: Winch v0.1.4. Horizons: **A** committed preparation
(about 6–8 weeks, deeply specified), **B** scheduled direction (3–6 months,
outcomes and dependencies defined), **C** strategic direction (discovery and
decision records, no irreversible commitment). Source assignment:
[`ASSIGNMENT-v0.2.0.md`](../../ASSIGNMENT-v0.2.0.md). Live status is on the
[project board](https://github.com/users/auxfix/projects/3/); the tables below
are a generated snapshot (rendered 2026-12-22).

## Where the project stands

Winch is a technically solid product with almost no adoption evidence: six
releases in twelve days, 506 tests, checksummed binaries and a rehearsed
release path, but 0 stars, 0 forks, no analytics, and Windows and macOS
installers that no human has launched. The programme therefore spends its
first half on **continuity, evidence and maintainability** and only then on
features and growth.

## Priority order

1. Stabilisation and correctness · 2. data integrity and safe recovery ·
3. understandable, maintainable code · 4. meaningful automated coverage ·
5. sustainable architecture · 6. approachable CI/CD · 7. real desktop
verification · 8. defensive security · 9. documentation and contributor
experience · 10. selected user-facing improvements · 11. website and
communication · 12. community and responsible promotion · 13. measured
performance · 14. ecosystem relationships · 15. another stabilisation cycle.

## Execution queues

A queue answers *when* work should be considered; status answers *what is
happening*; priority answers *how important*; a milestone answers *which
release*. They are different fields on purpose. Periods overlap; a Q3 website
fix may happen in Q1 when it resolves an installation problem.

### Q0 — Immediate continuity (Dec 2026 – Jan 2027) · Horizon A

Outcome: the project can still cut trustworthy releases and every installed
copy keeps a working engine. Exit: no dated release blocker is left without an
accepted strategy; the updater cannot activate an unverified candidate; failed
updates preserve a working installation; the next release has explicit scope.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#72](https://github.com/auxfix/winch/issues/72) `INIT-A` | Initiative: Engine and release continuity (Q0) | P0 | Backlog | L | `RUN-02` | — |
| [#78](https://github.com/auxfix/winch/issues/78) `ENG-FFM-01` | macOS FFmpeg: verify the Intel supply deadline and record the current dependency facts | P0 | Ready | S | `bundle:macos-media-01` | child of #25 |
| [#80](https://github.com/auxfix/winch/issues/80) `ENG-UPD-01` | Engine updater: verify nightly downloads against the published SHA2-256SUMS | P0 | Ready | S | `bundle:engine-updater-01` | — |
| [#25](https://github.com/auxfix/winch/issues/25) `WINCH-25` | macOS FFmpeg source: Intel release builds stop in January 2027 | P0 | Ready | L | `bundle:macos-media-01` | — |
| [#79](https://github.com/auxfix/winch/issues/79) `ENG-FFM-02` | macOS FFmpeg: decide and implement the post-January-2027 supply for Intel and Apple Silicon | P0 | Discovery | L | `bundle:macos-media-01` | #78, child of #25 |
| [#81](https://github.com/auxfix/winch/issues/81) `ENG-UPD-02` | Engine updater: bound network operations with timeouts and a stalled-transfer abort | P0 | Ready | S | `bundle:engine-updater-01` | — |
| [#82](https://github.com/auxfix/winch/issues/82) `ENG-UPD-03` | Engine updater: single-flight guard and interrupted-update recovery | P1 | Ready | S | `bundle:engine-updater-01` | — |
| [#83](https://github.com/auxfix/winch/issues/83) `ENG-UPD-04` | Engine updater: support macOS (yt-dlp_macos) or document it as unsupported | P1 | Ready | S | `bundle:engine-updater-01` | — |
| [#85](https://github.com/auxfix/winch/issues/85) `CI-MAC-01` | CI: re-queue macOS capacity cancels on tag runs and document release recovery | P1 | Ready | S | `bundle:ci-release-01` | — |
| [winch-site#27](https://github.com/auxfix/winch-site/issues/27) `SITE-VERSIONS-01` | Website: previous versions archive so a regression always has a way back | P1 | Ready | M | `RUN-26` | — |
| [#84](https://github.com/auxfix/winch/issues/84) `ENG-UPD-05` | Engine management regression matrix: deterministic updater and engine-resolution tests | P1 | Backlog | M | `bundle:engine-updater-01` | #80, #81, #82 |
| [#26](https://github.com/auxfix/winch/issues/26) `WINCH-26` | PLAN v2 — supersede the v1 locks for v0.1.0 | P1 | Ready | M | `RUN-19` | — |
| [#139](https://github.com/auxfix/winch/issues/139) `OS-DOWNGRADE-01` | Downgrade safety: the previous release keeps working on files a newer release wrote | P1 | Ready | M | `RUN-05` | — |
| [#138](https://github.com/auxfix/winch/issues/138) `REL-CADENCE-01` | Release cadence: roll out per-unit patch releases, queue-exit minors and automatic tags | P0 | Ready | M | `RUN-37` | — |
| [#86](https://github.com/auxfix/winch/issues/86) `REL-015` | Release: v0.2.0 — Reliability and continuity (Q0 complete) | P0 | Backlog | M | `RUN-37` | — |

### Q1 — Stabilise the foundation (Jan – Feb 2027) · Horizon A

Outcome: dependable before expansive. Real desktop evidence, upgrade and
recovery fixtures, owned media fixtures, a coverage baseline, a privacy
reference and a security reporting policy.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#73](https://github.com/auxfix/winch/issues/73) `INIT-B` | Initiative: Desktop confidence and verification (Q1) | P1 | Backlog | L | `RUN-06` | — |
| [#87](https://github.com/auxfix/winch/issues/87) `OS-WIN-01` | Windows 10/11: installation and desktop acceptance on real hardware | P1 | Blocked | M | `bundle:desktop-verification-01` | — |
| [#88](https://github.com/auxfix/winch/issues/88) `OS-MAC-01` | macOS 12+: installation and desktop acceptance on Apple Silicon and Intel | P1 | Blocked | M | `bundle:desktop-verification-01` | — |
| [#89](https://github.com/auxfix/winch/issues/89) `OS-LNX-01` | Linux desktop compatibility: Debian/Ubuntu package, AppImage, GNOME Wayland and KDE | P1 | Blocked | M | `bundle:desktop-verification-01` | — |
| [#91](https://github.com/auxfix/winch/issues/91) `TST-DSK-01` | Desktop verification framework: compare mechanisms and define the minimum test strategy | P1 | Ready | M | `RUN-12` | — |
| [#90](https://github.com/auxfix/winch/issues/90) `OS-UPG-01` | Cross-platform upgrade compatibility: real fixtures for settings, history and queue from earlier releases | P1 | Ready | M | `RUN-05` | — |
| [#92](https://github.com/auxfix/winch/issues/92) `TST-FIX-01` | Authorised end-to-end media fixtures with documented provenance | P1 | Ready | M | `RUN-12` | — |
| [#95](https://github.com/auxfix/winch/issues/95) `SEC-POL-01` | SECURITY.md: supported versions and private vulnerability reporting policy | P1 | Ready | XS | `RUN-15` | — |
| [#93](https://github.com/auxfix/winch/issues/93) `TST-PER-01` | Persistence and queue recovery: interrupted writes, malformed data, restart and a transition table | P1 | Ready | L | `RUN-03` | — |
| [#96](https://github.com/auxfix/winch/issues/96) `SEC-PRV-01` | Privacy engineering reference: local data, network requests and sensitive inputs | P1 | Ready | M | `RUN-15` | — |
| [#94](https://github.com/auxfix/winch/issues/94) `TST-COV-01` | Coverage baseline for Rust, frontend and site, with a non-arbitrary quality policy | P1 | Ready | S | `RUN-12` | — |
| [#131](https://github.com/auxfix/winch/issues/131) `MAINT-01` | Maintenance programme: recurring review checklists (weekly, monthly, quarterly, twice-yearly) | P2 | Ready | S | `RUN-36` | — |
| [#132](https://github.com/auxfix/winch/issues/132) `REL-020` | Release: v0.3.0 — Stable desktop foundation (Q1 complete) | P1 | Backlog | M | `RUN-37` | — |

### Q2 — Architecture and maintainability (Feb – Apr 2027) · Horizon A/B

Outcome: lower the cost and risk of future change. Inventory first, then
bounded, behaviour-preserving follow-ups; a CI a maintainer can diagnose; a
performance baseline before any optimisation.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#74](https://github.com/auxfix/winch/issues/74) `INIT-C` | Initiative: Architecture, security and maintainability (Q1–Q2) | P1 | Backlog | XL | `RUN-09` | — |
| [#97](https://github.com/auxfix/winch/issues/97) `ARC-INV-01` | Architecture: inventory and dependency map of the current application | P1 | Ready | M | `RUN-09` | — |
| [#107](https://github.com/auxfix/winch/issues/107) `CI-REF-01` | CI: workflow inventory, pipeline architecture reference and standard failure summaries | P1 | Ready | M | `RUN-13` | — |
| [#98](https://github.com/auxfix/winch/issues/98) `ARC-CMD-01` | Architecture: separate Tauri command handlers from application operations (first slice: engine commands) | P1 | Discovery | L | `RUN-09` | #97 |
| [#99](https://github.com/auxfix/winch/issues/99) `ARC-IPC-01` | Architecture: typed frontend/backend contracts with drift detection | P1 | Discovery | L | `RUN-10` | #97 |
| [#103](https://github.com/auxfix/winch/issues/103) `ARC-ENG-01` | Engine and yt-dlp integration contract: public interfaces, observed behaviour and triage procedure | P1 | Ready | M | `RUN-29` | — |
| [#105](https://github.com/auxfix/winch/issues/105) `SEC-CAP-01` | Security: document and test the Tauri capability set, CSP and external-link allowlist | P1 | Ready | M | `RUN-15` | — |
| [#108](https://github.com/auxfix/winch/issues/108) `CI-SHR-01` | CI: shared build and verification scripts | P1 | Backlog | L | `RUN-14` | #107 |
| [#109](https://github.com/auxfix/winch/issues/109) `CI-RUN-01` | CI: GitHub Actions runtime lifecycle (Node 20 → Node 24 majors) | P1 | Ready | S | `RUN-13` | — |
| [#101](https://github.com/auxfix/winch/issues/101) `ARC-PER-01` | Architecture: common persistence rules for settings, history and queue | P1 | Backlog | M | `RUN-03` | #93 |
| [#102](https://github.com/auxfix/winch/issues/102) `ARC-ERR-01` | Errors: taxonomy and localisation boundaries for every user-facing failure | P1 | Ready | M | `RUN-09` | — |
| [#106](https://github.com/auxfix/winch/issues/106) `SEC-SUP-01` | Supply chain: dependency provenance, SBOM evaluation and licence release gates | P1 | Discovery | M | `RUN-15` | — |
| [#110](https://github.com/auxfix/winch/issues/110) `CI-REL-01` | Release: machine-readable release contract, rehearsal failure drills and correction procedure | P1 | Ready | M | `bundle:ci-release-01` | — |
| [#100](https://github.com/auxfix/winch/issues/100) `ARC-FE-01` | Architecture: frontend state ownership for settings, language, engine health and dialogs | P2 | Backlog | L | `RUN-11` | #97 |
| [#111](https://github.com/auxfix/winch/issues/111) `TST-STR-01` | Tests: suite structure, shared fixtures, determinism and flaky-test policy | P2 | Ready | M | `RUN-12` | — |
| [#104](https://github.com/auxfix/winch/issues/104) `SEC-DIA-01` | Diagnostics: a redacted report the user can inspect and copy | P1 | Backlog | M | `RUN-22` | #96 |
| [#113](https://github.com/auxfix/winch/issues/113) `PERF-BASE-01` | Performance: reproducible baseline for startup, queue, history and memory | P1 | Ready | M | `RUN-16` | — |
| [#112](https://github.com/auxfix/winch/issues/112) `TST-UI-01` | Frontend: user-journey regression coverage | P2 | Ready | L | `RUN-11` | — |
| [#114](https://github.com/auxfix/winch/issues/114) `OPS-HYG-01` | Repository hygiene: stale branches and the 354 MB filter-branch backup ref | P2 | Blocked | S | `RUN-19` | — |

### Q3 — Public readiness (Apr – Jun 2027) · Horizon B

Outcome: easy to discover, understand, install, evaluate and report problems
with, in English and Russian, without telemetry or unsupported claims.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#75](https://github.com/auxfix/winch/issues/75) `INIT-D` | Initiative: Public readiness — UX, website, documentation and growth (Q3) | P1 | Backlog | XL | `RUN-21` | — |
| [#115](https://github.com/auxfix/winch/issues/115) `UX-FIRST-01` | First-run experience: study materials and a dismissible contextual hint | P1 | Ready | M | `RUN-21` | — |
| [#120](https://github.com/auxfix/winch/issues/120) `DOC-README-01` | README and contributor onboarding: restructure around the user journey and verified claims | P1 | Ready | M | `bundle:docs-onboarding-01` | — |
| [winch-site#13](https://github.com/auxfix/winch-site/issues/13) `SITE-IA-01` | Website: content inventory, information architecture and search metadata | P1 | Ready | M | `RUN-23` | — |
| [#121](https://github.com/auxfix/winch/issues/121) `GROW-POS-01` | Product positioning and messaging brief (EN/RU) | P1 | Ready | S | `RUN-24` | — |
| [#116](https://github.com/auxfix/winch/issues/116) `UX-LAY-01` | Compact-window layout, scaling and accessibility beyond token checks | P1 | Ready | L | `RUN-20` | — |
| [#117](https://github.com/auxfix/winch/issues/117) `UX-ERR-01` | Error recovery, completion and interruption visibility across queue and history | P1 | Backlog | M | `RUN-09` | #102 |
| [winch-site#14](https://github.com/auxfix/winch-site/issues/14) `SITE-HOME-01` | Website: homepage value proposition and bilingual copy | P1 | Backlog | M | `RUN-24` | winch-site#13, #121 |
| [winch-site#15](https://github.com/auxfix/winch-site/issues/15) `SITE-SHOT-01` | Screenshots: repeatable production pipeline for README and site captures | P1 | Ready | M | `RUN-25` | — |
| [winch-site#16](https://github.com/auxfix/winch-site/issues/16) `SITE-DL-01` | Website: download experience, release metadata validation and tested fallback | P1 | Ready | M | `bundle:site-release-data-01` | — |
| [winch-site#19](https://github.com/auxfix/winch-site/issues/19) `SITE-SEC-01` | Website: defensive security and deployment integrity | P1 | Ready | M | `RUN-27` | — |
| [#122](https://github.com/auxfix/winch/issues/122) `GROW-VAL-01` | Independent early-user validation programme (target about 20 participants) | P1 | Ready | M | `RUN-22` | — |
| [winch-site#17](https://github.com/auxfix/winch-site/issues/17) `SITE-GUIDE-01` | Website: platform-specific installation and troubleshooting guides (Windows, macOS, Linux) | P1 | Ready | M | `bundle:docs-onboarding-01` | — |
| [winch-site#18](https://github.com/auxfix/winch-site/issues/18) `SITE-QUAL-01` | Website: accessibility, responsive and performance-budget assurance | P1 | Ready | M | `RUN-27` | — |
| [#118](https://github.com/auxfix/winch/issues/118) `UX-I18N-01` | Localisation quality and translation contribution workflow (EN/RU) | P2 | Ready | M | `RUN-20` | — |
| [#123](https://github.com/auxfix/winch/issues/123) `GROW-SCR-01` | Privacy-preserving adoption scorecard with the current baseline | P2 | Ready | S | `RUN-24` | — |
| [#119](https://github.com/auxfix/winch/issues/119) `UX-HELP-01` | Help & Feedback entry point in the About area | P1 | Backlog | M | `RUN-22` | #104, winch-site#17 |
| [winch-site#20](https://github.com/auxfix/winch-site/issues/20) `SITE-DEMO-01` | Website: 15–30 second product demonstration with a static fallback | P2 | Discovery | M | `RUN-25` | winch-site#15 |
| [#126](https://github.com/auxfix/winch/issues/126) `PROD-EVD-01` | Product discovery: consolidate user evidence before selecting Q4 features (subtitles, bandwidth, SponsorBlock) | P2 | Discovery | S | `RUN-31` | — |

### Q4 — Product growth (Jun – Sep 2027) · Horizon B/C

Outcome: only evidence-backed expansion. Features enter through
[#126](https://github.com/auxfix/winch/issues/126); growth work is owner-assisted.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#76](https://github.com/auxfix/winch/issues/76) `INIT-E` | Initiative: Ecosystem, sustainability and future product (Q4–Q5) | P2 | Backlog | L | `—` | — |
| [winch-site#21](https://github.com/auxfix/winch-site/issues/21) `SITE-DEP-01` | Website: release previews and deployment recovery | P2 | Backlog | M | `bundle:site-release-data-01` | — |
| [#124](https://github.com/auxfix/winch/issues/124) `GROW-LCH-01` | Launch kit and community distribution experiments | P2 | Backlog | M | `RUN-30` | winch-site#14, #121 |
| [#127](https://github.com/auxfix/winch/issues/127) `BIZ-COST-01` | Annual operating-cost inventory (minimum / sustainable / growth) | P2 | Ready | S | `RUN-24` | — |
| [#12](https://github.com/auxfix/winch/issues/12) `WINCH-12` | Out of scope: subtitle download | P3 | Discovery | M | `RUN-32` | — |
| [#128](https://github.com/auxfix/winch/issues/128) `BIZ-OWN-01` | Project ownership and continuity documentation | P2 | Ready | M | `RUN-19` | — |
| [#130](https://github.com/auxfix/winch/issues/130) `UP-OUT-01` | Upstream: approved introduction to the yt-dlp community, contribution opportunities and recognition record | P2 | Blocked | S | `RUN-29` | #103, #95, #120 |
| [#23](https://github.com/auxfix/winch/issues/23) `WINCH-23` | Out of scope: bandwidth limits | P3 | Discovery | M | `RUN-34` | — |
| [#129](https://github.com/auxfix/winch/issues/129) `BIZ-DEC-01` | Owner decision: long-term success criteria and voluntary funding | P3 | Discovery | S | `RUN-24` | — |

### Q5 — Expansion and optimisation (Sep – Nov 2027) · Horizon C

Outcome: measured optimisation, signing if funded, distribution decisions,
funding and continuity decisions.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#18](https://github.com/auxfix/winch/issues/18) `WINCH-18` | Out of scope: code signing and notarization | P2 | Blocked | M | `—` | — |
| [#125](https://github.com/auxfix/winch/issues/125) `GROW-DIR-01` | Software directory and distribution listing readiness | P3 | Discovery | M | `RUN-30` | — |
| [winch-site#22](https://github.com/auxfix/winch-site/issues/22) `SITE-CMS-01` | Owner decision: website content management and administration approach | P3 | Discovery | S | `RUN-23` | — |

### Q6 — Annual hardening (Nov – Dec 2027) · Horizon C

Outcome: an accurate starting point for the next year and an evidence-based
v1.0.0 decision.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#77](https://github.com/auxfix/winch/issues/77) `INIT-F` | Initiative: Maintenance programme and stable-release readiness (recurring, Q6) | P2 | Backlog | M | `RUN-38` | — |
| [#133](https://github.com/auxfix/winch/issues/133) `REL-100` | Decision: v1.0.0 stable-release readiness (not date-bound) | P3 | Backlog | S | `RUN-38` | — |

### Unscheduled and conditional

Valid ideas without a commitment, and work that needs an external event.

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#44](https://github.com/auxfix/winch/issues/44) `WINCH-44` | [P1] [windows] Empty console windows flash open while the engine runs | P1 | Done | S | `—` | — |
| [#47](https://github.com/auxfix/winch/issues/47) `WINCH-47` | [P1] [windows] History: the "show more" details control | P1 | Done | S | `—` | — |
| [#51](https://github.com/auxfix/winch/issues/51) `WINCH-51` | [P1] [windows] Default download folder should be the user's Videos folder | P1 | Done | S | `—` | — |
| [#52](https://github.com/auxfix/winch/issues/52) `WINCH-52` | [P1] [windows] First download fails with "Could not copy" | P1 | Done | S | `—` | — |
| [#11](https://github.com/auxfix/winch/issues/11) `WINCH-11` | Out of scope: SponsorBlock integration | P4 | Deferred | M | `—` | — |
| [#13](https://github.com/auxfix/winch/issues/13) `WINCH-13` | Out of scope: live streams | P4 | Deferred | XL | `—` | — |
| [#14](https://github.com/auxfix/winch/issues/14) `WINCH-14` | Out of scope: image-only posts | P4 | Deferred | M | `—` | — |
| [#19](https://github.com/auxfix/winch/issues/19) `WINCH-19` | Out of scope: cloud sync | P4 | Deferred | XL | `—` | — |
| [#20](https://github.com/auxfix/winch/issues/20) `WINCH-20` | Out of scope: mobile clients | P4 | Deferred | XL | `—` | — |
| [#21](https://github.com/auxfix/winch/issues/21) `WINCH-21` | Out of scope: browser extension | P4 | Deferred | L | `—` | — |
| [#15](https://github.com/auxfix/winch/issues/15) `WINCH-15` | Never: anything around DRM | P4 | Excluded | XS | `—` | — |
| [#16](https://github.com/auxfix/winch/issues/16) `WINCH-16` | Out of scope: username/password login | P4 | Excluded | XS | `—` | — |

| Issue | Title | Pri | Status | Size | Unit | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| [#17](https://github.com/auxfix/winch/issues/17) `WINCH-17` | Out of scope: silent self-updates of the app | P4 | Deferred | L | `—` | — |

## Rolling calendar

| Window | Engineering focus | Parallel product and website work | Exit evidence |
| --- | --- | --- | --- |
| Dec 2026 | macOS dependency facts; updater integrity | Documentation accuracy | Risks have owners and executable tasks |
| Jan 2027 | Updater reliability; release continuity | Tester recruitment preparation | Tested updater failure paths; v0.2.0 candidate (Q0 exit) |
| Feb 2027 | Desktop verification; storage and queue reliability | Onboarding, installation help, screenshots | Verified core desktop workflow |
| Mar 2027 | Test architecture, fixtures, coverage gaps | Feedback templates | Important failure scenarios covered |
| Apr 2027 | Bounded backend and command-boundary work | README and contributor guidance | Reduced maintenance friction, unchanged behaviour |
| May 2027 | Frontend state, accessibility, localisation quality | Bilingual site copy; demo | Interface parity; better first use |
| Jun 2027 | Mid-year stabilisation and release rehearsal | Market and feature evidence review | Quality and product decision report |
| Jul 2027 | First validated feature, if any | Feature documentation | One coherent, tested outcome |
| Aug 2027 | Feature stabilisation | Installation friction review | Regression-free maintenance release if needed |
| Sep 2027 | Distribution reliability; ecosystem | Upstream engagement; listings | Sustainable distribution decisions |
| Oct 2027 | Measured performance work | Public technical documentation | Before/after evidence |
| Nov 2027 | Regression, upgrade and recovery testing | Contributor experience; annual feedback | Release-readiness evidence |
| Dec 2027 | Annual stabilisation and planning | Retrospective; next roadmap | Owner-reviewed v1.0.0 decision |

## Capacity allocation (planning defaults, not timesheets)

| Category | Q1 | Q2 | Q3 | Q4 |
| --- | ---: | ---: | ---: | ---: |
| Correctness, stability, recovery | 35% | 20% | 20% | 25% |
| Testing and architecture | 25% | 30% | 15% | 20% |
| CI, dependencies, release infrastructure | 20% | 15% | 10% | 15% |
| Validated user-facing improvements | 5% | 10% | 30% | 10% |
| Website, documentation, adoption | 10% | 15% | 15% | 10% |
| Investigation and unplanned maintenance | 5% | 10% | 10% | 20% |

A critical regression, dependency discontinuation or data-loss problem
overrides these numbers. Every month keeps room for new defects, dependency
changes, OS changes, installer verification, test updates and documentation
corrections.

## Maintenance cadence

Weekly triage and upstream review; monthly dependency, CI-health, content and
feedback review; quarterly architecture/debt, desktop matrix, licence, website
and expenditure review; twice-yearly privacy and disaster-recovery review;
annual roadmap and stable-readiness review. All of it is defined once in
[#131](https://github.com/auxfix/winch/issues/131) as reusable checklists.

## Quarterly review questions

What was achieved and what was not; which user-facing failures occurred and
repeated; where the test strategy is still insufficient; which planned
architectural changes remain justified; which features drew independent
interest; what supporting all platforms costs; which upstream or OS changes
create risk; which deferred items stay deferred; which assumptions were wrong;
what to remove; what the next quarter must not attempt.

## v1.0.0 is a decision, not a date

See [#133](https://github.com/auxfix/winch/issues/133) and [release-policy.md](release-policy.md). Staying on
v0.x at the end of the year is an acceptable outcome.
