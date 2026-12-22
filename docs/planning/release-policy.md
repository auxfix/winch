# Release policy

Winch follows a stability-first release strategy. A feature is complete when
its failure behaviour, upgrade path, documentation and supported-platform
behaviour are understood — not when its happy path works. A release is
successful when the published product is usable and recoverable under ordinary
conditions, not when GitHub Actions produced installers.

Since 2026-12-22 (owner decision D-14, see
[decision-register.md](decision-register.md)) releases also serve as test
points: every unit that changes the application ships, the owner installs it
and checks it, and the previous version stays downloadable as the way back.

## Release cadence

- **A patch release for every app unit.** A unit that changes `src/` or
  `src-tauri/` bumps the patch version and is published. Units that share one
  pull request share one release.
- **A minor release at each queue's exit.** When a queue's required issues are
  Done with evidence, its last release is the queue's minor version.
- **No release without an application change.** Research, documentation,
  planning and CI-only units publish nothing and use no version number.
- **The tag is pushed automatically** once main CI is green on the merge
  commit. There is no separate tag approval.

| Queue | Patch releases inside the queue | Queue-exit release |
| --- | --- | --- |
| Q0 — Immediate continuity | v0.1.5, v0.1.6, … | **v0.2.0** |
| Q1 — Stabilise the foundation | v0.2.1, v0.2.2, … | **v0.3.0** |
| Q2 — Architecture and maintainability | v0.3.1, v0.3.2, … | **v0.4.0** |
| Q3 — Public readiness | v0.4.x | **v0.5.0** |
| Q4 — Product growth | v0.5.x | **v0.6.0** |
| Q5 — Expansion and optimisation | v0.6.x | **v0.7.0** |
| Q6 — Annual hardening | v0.7.x | **v0.8.0** |

A queue with no app unit has no patch releases; its exit release is then the
first release that carries its changes. **v1.0.0** stays a decision gate, not
a date: it is declared only when every readiness criterion is met.

## Release kinds

| Kind | When | Examples |
| --- | --- | --- |
| Unit patch | An app unit merged to main | v0.1.5, v0.1.6 |
| Queue minor | A queue's required issues Done with evidence | v0.2.0, v0.3.0 |
| Emergency correction | Supported workflow unusable, data at risk, release path broken, upstream discontinuity | as needed |
| Website-only | Site changes; no app release needed | any time |

An emergency correction follows the unit-patch gates and is labelled as an
emergency in its notes.

## Release train (planning tool, not a promise)

| Milestone | Theme | Outcome | Tracking issue |
| --- | --- | --- | --- |
| v0.2.0 | Q0 complete — reliability and continuity | macOS FFmpeg supply secured; engine updates integrity-verified, time-bounded, single-flight, recoverable | [#86](https://github.com/auxfix/winch/issues/86) |
| v0.3.0 | Q1 complete — stable desktop foundation | Independently verified installation and core workflows; persistence and recovery fixtures; support readiness | [#132](https://github.com/auxfix/winch/issues/132) |
| v0.4.0 | Q2 complete — architecture and product maturity | Bounded architecture improvements with unchanged behaviour; CI clarity; selected usability work | none yet — created when v0.3.0 evidence exists |
| v1.0.0 | Stable product declaration | Only if every readiness criterion is met | [#133](https://github.com/auxfix/winch/issues/133) |

Later themes from the programme (media workflow, distribution, long-term
stability) are **not** milestones yet. They become milestones when the
preceding release's evidence exists; a dozen speculative version milestones
would make the roadmap look complete without being real.

### Transition

The scheme above is the target. Until [#138](https://github.com/auxfix/winch/issues/138) lands, the
board's milestones and the two release trackers still carry the names of the
previous one-release-per-queue model. The mapping being applied:

| On the board today | Becomes |
| --- | --- |
| `v0.1.5 — Reliability and continuity` (Q0 items) | `v0.2.0 — Reliability and continuity (Q0 complete)` |
| `v0.2.0 — Stable desktop foundation` (Q1 items) | `v0.3.0 — Stable desktop foundation (Q1 complete)` |
| `v0.3.0 — Architecture and product maturity` (Q2 items) | `v0.4.0 — Architecture and product maturity (Q2 complete)` |

Until the automatic tag exists, the agent pushes the tag when main CI is
green, which produces the same result by hand.

## Scope classes

- **Required** — necessary for the queue-exit release's stated outcome; a
  blocker if incomplete.
- **Optional** — included only if complete and stable; otherwise moves on
  without delaying the release.
- **Excluded** — deliberately deferred to keep the release reviewable.

## Release blockers

Confirmed data loss or destructive file handling · inability to launch on a
supported platform · a broken required migration · a failed required installer
pipeline · missing integrity verification for a required bundled component ·
unresolved licensing incompatibility · a manifest inconsistent with the
artifacts · a confirmed regression in the core download workflow · a privacy
regression · a release process that cannot establish input provenance.

Not automatic blockers: a deferred optional feature, an unapproved certificate
purchase, a postponed campaign, internal cleanup, speculative optimisation.
Any exception needs explicit owner approval, recorded on the release issue.

## Gates for a unit patch

1. The unit's pull request carries the version bump (identical in
   `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`,
   `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`) and the notes in
   `.github/release-notes/vX.Y.Z.md` with the `<!-- pipelines -->` marker.
2. Green main CI on the merge commit, **including Release rehearsal**.
3. An annotated tag `vX.Y.Z` on that commit, pushed automatically.
4. Tag run green on all three pipelines and the Release job.
5. Post-release checks, recorded on the unit's issue: **C-12** — the four
   installers and `SHA256SUMS` match, all asset URLs answer 200, release and
   `releases`-branch `latest.json` are byte-identical; **C-13** — the previous
   release's notes are marked superseded; **C-14** — the site deploy loads the
   new manifest and the live EN/RU pages show the version.
6. The owner installs the release and checks the unit's acceptance scenarios.
   A regression is filed against the release; the previous version stays
   available (see below).
7. The unit's context file covers the release; a patch needs no separate
   release record.

## Gates for a queue-exit release

Every unit-patch gate, plus:

1. The queue's required issues are Done with evidence.
2. The owner has run the queue's acceptance scenarios on the release build.
3. Notes carry the queue's highlights; screenshots are refreshed when the
   interface changed.
4. A context file `docs/context/NN_vX.Y.Z_release.context.md` and index row.

## Regression and downgrade

- Every published release stays downloadable from the site's previous-versions
  page ([winch-site#27](https://github.com/auxfix/winch-site/issues/27)); the home page names the latest and the
  previous version.
- A user who reinstalls the previous release must keep their data. The
  settings loader accepts a file with a newer schema version and reads the keys
  it knows; the history and queue stores are checked by
  [#139](https://github.com/auxfix/winch/issues/139), whose result is recorded here.
- Never replace a distributed binary silently; a corrected binary gets a new
  version.

## Recovery

- A failed prerequisite must prevent the release from appearing successful.
- Website publication failure never invalidates an application release.
- Emergency lane: record evidence and scope, assign the highest justified
  priority, make the narrowest correction, add regression evidence, run the
  normal gates, and file broader cleanup separately.

## Known operational facts

macOS runners are capacity-cancelled around 17:00 UTC and tag runs are not
auto-requeued yet ([#85](https://github.com/auxfix/winch/issues/85)); re-pushing a tag is safe because the
release is edited in place; a fresh site deploy can fail its `check:live`
while Pages propagates — start a fresh deploy run.
