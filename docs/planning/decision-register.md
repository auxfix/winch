# Decision register

Decisions with lasting consequences live here. Engineering decisions may also
become lightweight ADRs under `docs/architecture/decisions/` once
[#97](https://github.com/auxfix/winch/issues/97) establishes that location. Status values: **proposed**
(recommended default, waiting for the owner), **decided**, **revisit**.

## Owner decisions (open)

| # | Decision | Type | Alternatives | Recommended default | If left undecided | Issue | Needed by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-01 | macOS FFmpeg supply after January 2027 (source and Intel support statement) | operational / compatibility | pin and mirror the last Intel release build; use upstream snapshots if they continue; build from source in CI; another redistributable source | decide from the fact table; do not drop Intel silently | the macOS pipeline fails when the channel ends and no release can be cut | [#79](https://github.com/auxfix/winch/issues/79) | **January 2027** |
| D-02 | PLAN v2: which v1 locks are superseded | product / governance | keep v1 text; rewrite as v2; replace with this planning set | rewrite as v2 keeping permanent boundaries (DRM, no password collection, no telemetry, local-first, bundled engine, 1080p cap as a *current* limit) | documentation keeps contradicting the shipped product | [#26](https://github.com/auxfix/winch/issues/26) | v0.1.5 |
| D-03 | Code signing and notarization budget | funding | stay unsigned; sign Windows only; sign both | cost it in [#127](https://github.com/auxfix/winch/issues/127) first; sign when the cost is approved | SmartScreen and Gatekeeper warnings stay | [#18](https://github.com/auxfix/winch/issues/18) | Q5 |
| D-04 | Reporting channel for security issues | policy | GitHub private vulnerability reporting; a dedicated e-mail; none | enable GitHub private vulnerability reporting | [#95](https://github.com/auxfix/winch/issues/95) cannot be finalised | [#95](https://github.com/auxfix/winch/issues/95) | Q1 |
| D-06 | Repository history cleanup (354 MB backup ref) | operational | leave as is; drop the ref and gc | approve the cleanup outside a release window | clone size stays large | [#114](https://github.com/auxfix/winch/issues/114) | Q2 |
| D-07 | Primary audience and positioning | product | global English-speaking desktop users; Russian-speaking users; both equally | decide after [#121](https://github.com/auxfix/winch/issues/121) and the first validation results | website copy and launch material cannot be finalised | [#121](https://github.com/auxfix/winch/issues/121) | Q3 |
| D-08 | Voluntary funding / sponsorship | funding | nothing; GitHub Sponsors; other | nothing until a funding objective (signing, hardware) is agreed | — | [#129](https://github.com/auxfix/winch/issues/129) | Q4 |
| D-09 | Long-term success criteria | product | utility; respected project; portfolio; sustainable donations; recognised frontend | owner's choice; technical and adoption success are defined separately | growth work has no target | [#129](https://github.com/auxfix/winch/issues/129) | Q4 |
| D-10 | Website administration approach | architecture | edit source; validated content schema; Git-backed editorial UI; hosted CMS | keep the static site until editing pain is demonstrated | — | [winch-site#22](https://github.com/auxfix/winch-site/issues/22) | Q5 |
| D-11 | Contact with the yt-dlp community | public communication | no contact; post the prepared introduction; seek a listing only | owner reviews and decides; no endorsement claim | — | [#130](https://github.com/auxfix/winch/issues/130) | Q4 |
| D-12 | Feature candidates for Q4 (subtitles #12, bandwidth #23, SponsorBlock #11) | product | none; one; several | none until user evidence exists ([#126](https://github.com/auxfix/winch/issues/126)) | no feature work in Q4 | [#126](https://github.com/auxfix/winch/issues/126) | Q4 |
| D-13 | v1.0.0 stable declaration | product | declare; stay on v0.x | stay on v0.x unless every readiness criterion is met | — | [#133](https://github.com/auxfix/winch/issues/133) | Q6 |

## Owner decisions (recorded earlier, preserved)

| Decision | Outcome | Record |
| --- | --- | --- |
| DRM | Never; permanent boundary | #15 |
| Platform passwords | Excluded; cookies stay opt-in | #16, PLAN.md decision log |
| Telemetry / accounts / Winch server | None; local-first | README, LEGAL.md |
| Branch protection | Owner merge click only, one review, linear history | `docs/context/20_branch_protection.context.md` |
| Cookies default | Off by default since schema v3 | `docs/context/21_p1_fixes_v0.1.1.context.md` |
| Bundled engine | Bundled baseline, nightly override in app data, separate sibling tools | PLAN.md |
| D-14 · Release cadence | Decided 2026-12-22: every app unit ships as a patch release; each queue ends with a minor release; the tag is pushed automatically once main is green; the site keeps every published version downloadable; a downgrade must not lose user data | [#138](https://github.com/auxfix/winch/issues/138), `docs/planning/release-policy.md`, PLAN.md decision log |
| D-05 · Scope of v0.1.5 | Superseded by D-14: there is no single v0.1.5 scope decision — the first Q0 app unit ships as v0.1.5 | [#138](https://github.com/auxfix/winch/issues/138) |

## Engineering decisions to record as ADRs (proposed by the programme)

| Topic | Where decided | Status |
| --- | --- | --- |
| Typed frontend/backend contracts: explicit types vs generation | [#99](https://github.com/auxfix/winch/issues/99) | proposed |
| Command-layer extraction order | [#98](https://github.com/auxfix/winch/issues/98) after [#97](https://github.com/auxfix/winch/issues/97) | proposed |
| Desktop verification mechanism per OS | [#91](https://github.com/auxfix/winch/issues/91) | proposed |
| Performance optimisation candidates (only after a baseline) | [#113](https://github.com/auxfix/winch/issues/113) | proposed |
| SBOM and provenance tooling | [#106](https://github.com/auxfix/winch/issues/106) | proposed |
| Diagnostic report contents | [#104](https://github.com/auxfix/winch/issues/104) after [#96](https://github.com/auxfix/winch/issues/96) | proposed |

## Deviations from the source assignment (reconciliation record)

- One status workflow and one queue taxonomy (Q0–Q6 + Backlog + Conditional)
  were adopted instead of the two overlapping variants in the assignment.
- The assignment's 13-field list was reduced to 9 custom fields plus native
  fields; stage, confidence and target period are labels, queue and milestone.
- Duplicate work packages in the catalogue were merged (two CI-01 definitions,
  two SEC groups, PERF optimisation folded into one follow-up to the baseline,
  UP-01/02 folded into the engine integration contract, ARCH-04 into
  [#93](https://github.com/auxfix/winch/issues/93), ARCH-07 into [#103](https://github.com/auxfix/winch/issues/103), ARCH-09 into
  [#26](https://github.com/auxfix/winch/issues/26)).
- Recurring maintenance is one tracker with checklists ([#131](https://github.com/auxfix/winch/issues/131)),
  not dozens of pre-created tickets.
- The website content-management question was kept as its own owner decision.
- The automatic macOS re-queue defect and the unsupported macOS engine update
  were found during inspection and added as issues; they were not in the catalogue.
