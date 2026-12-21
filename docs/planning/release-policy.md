# Release policy

Winch follows a stability-first release strategy. A feature is complete when
its failure behaviour, upgrade path, documentation and supported-platform
behaviour are understood — not when its happy path works. A release is
successful when the published product is usable and recoverable under ordinary
conditions, not when GitHub Actions produced installers.

## Release kinds

| Kind | When | Examples |
| --- | --- | --- |
| Maintenance / reliability | Validated corrections and continuity work | v0.1.5 |
| Product capability | A validated feature group | later v0.4+ |
| Architectural (internal) | Behaviour-preserving improvements; published only with something users notice | — |
| Website-only | Site changes; no app release needed | any time |
| Emergency correction | Supported workflow unusable, data at risk, release path broken, upstream discontinuity | as needed |

## Release train (planning tool, not a promise)

| Milestone | Theme | Outcome | Commitment | Tracking issue |
| --- | --- | --- | --- | --- |
| v0.1.5 | Reliability and continuity | macOS FFmpeg supply secured; engine updates integrity-verified, time-bounded, single-flight, recoverable | Near-term candidate (Dec 2026 – Jan 2027) | [#86](https://github.com/auxfix/winch/issues/86) |
| v0.2.0 | Stable desktop foundation | Independently verified installation and core workflows; persistence and recovery fixtures; support readiness | Proposed (Feb – Apr 2027) | [#132](https://github.com/auxfix/winch/issues/132) |
| v0.3.0 | Architecture and product maturity | Bounded architecture improvements with unchanged behaviour; CI clarity; selected usability work | Tentative (Apr – Jun 2027) | none yet — created when v0.2.0 evidence exists |
| v1.0.0 | Stable product declaration | Only if every readiness criterion is met | Decision gate, not date-bound | [#133](https://github.com/auxfix/winch/issues/133) |

Later themes from the programme (media workflow, distribution, long-term
stability) are **not** milestones yet. They become milestones when the
preceding release's evidence exists; a dozen speculative version milestones
would make the roadmap look complete without being real.

## Scope classes

- **Required** — necessary for the release's stated outcome; a blocker if incomplete.
- **Optional** — included only if complete and stable; otherwise moves on without delaying the release.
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

## Gates for every release

1. Required issues Done with evidence; release notes in
   `.github/release-notes/vX.Y.Z.md` with the `<!-- pipelines -->` marker.
2. Version identical in `package.json`, `package-lock.json`,
   `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`.
3. Green main CI on the exact release commit, **including Release rehearsal**.
4. Owner approves the tag; an annotated tag is pushed on that commit.
5. Tag run green on all three pipelines and the Release job.
6. Post-release checks, recorded on the release issue:
   **C-12** — download the four installers, `sha256sum -c SHA256SUMS`, all
   asset URLs 200, release and `releases`-branch `latest.json` byte-identical,
   `release.json` consistent; **C-13** — previous release notes marked
   superseded; **C-14** — site deploy loads the new manifest, live EN/RU pages
   show the version, screenshots match, legal pages 200.
7. A context file `docs/context/NN_vX.Y.Z_release.context.md` and index row.

Known operational facts: macOS runners are capacity-cancelled around 17:00 UTC
and tag runs are not auto-re-queued yet ([#85](https://github.com/auxfix/winch/issues/85)); re-pushing a tag
is safe because the release is edited in place; a fresh site deploy can fail
its `check:live` while Pages propagates — re-run it.

## Required and optional scope of the tracked releases

See the tracking issues [#86](https://github.com/auxfix/winch/issues/86) and [#132](https://github.com/auxfix/winch/issues/132); they carry the
verification matrix, release gates, exclusions and the owner approval step.

## Recovery

- A failed prerequisite must prevent the release from appearing successful.
- Never replace a distributed binary silently; a corrected binary gets a new version.
- Website publication failure never invalidates an application release.
- Emergency lane: record evidence and scope, assign the highest justified
  priority, make the narrowest correction, add regression evidence, run the
  normal gates, and file broader cleanup separately.
