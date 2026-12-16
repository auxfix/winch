# 24 — context and docs freshness audit + gate (issue #56)

| | |
| --- | --- |
| Iteration | 24 |
| Branch | `fix/v0.1.1-followups` |
| Pull request | [#62](https://github.com/auxfix/winch/pull/62) on `auxfix/winch` — the owner merges |
| Request | issue #56: audit `CONTEXT.md`, `AGENTS.md`, `PLAN.md`, `README.md`, `docs/context/` and the docs for stale facts; add a fast mechanical gate in the `frontend` CI job |
| Tests | `node scripts/check-context.mjs` OK; self-test 8/8; cargo 286, vitest 160 at branch tip |

## Request and goal

Keep the written context from rotting. The owner asked (issue #56) for an
audit of every project document, fixes for stale facts, and a lightweight
gate that catches mechanical drift automatically: index/file mismatch,
numbering gaps, broken relative links, missing template sections, version
disagreement, missing release notes or marker, and missing scripts/paths in
`AGENTS.md`.

## What was built

- **`scripts/check-context.mjs`** — a pure Node ESM script (no deps, no
  network, cross-platform paths, reads files through `path`/`fs`) that:
  - parses the `docs/context/README.md` table, checks every `NN_*.context.md`
    is listed exactly once, every row points to an existing file with the
    same number, and numbers are contiguous from 00;
  - checks each iteration file's `# NN` title, header table and seven
    required sections (request/goal, what was built, why, what went wrong,
    evidence, how to work, left open) with honest synonym regexes for
    historical heading wording; `00_v0.0.1_baseline.context.md` stays exempt;
  - scans relative markdown links/images in `CONTEXT.md`, `AGENTS.md`,
    `PLAN.md`, `README.md`, `docs/context/README.md`, `docs/verification.md`,
    `docs/brand.md`, `docs/platforms.md`, `THIRD-PARTY-LICENSES.md` and every
    iteration file (code blocks/inline code stripped, external/anchors
    ignored);
  - checks `scripts/*.sh|mjs|js` and inline repo paths named in `AGENTS.md`
    exist;
  - checks the five version manifests agree (`package.json`,
    `package-lock.json` root + `packages[""]`, `src-tauri/tauri.conf.json`,
    `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`) and that
    `.github/release-notes/v<version>.md` exists with the
    `<!-- pipelines -->` marker.
- **`scripts/test-check-context.mjs`** — builds tiny temp fixtures and
  proves a clean fixture passes, then proves eight deliberate failures are
  caught with one-line reasons (broken index row, unlisted file, numbering
  gap, broken link, missing section, missing AGENTS script, version
  disagreement, missing release-notes marker).
- **CI:** both commands are steps in the `frontend` job (`check-context` and
  `test-check-context` through `ci-step.sh`); job name updated.
- **Docs audit fixes:** patched missing template sections in iterations
  03, 04, 05, 09, 14, 17, 18, 19, 20, 21, 22, 23; added the honest
  `11_missing_iteration_11.context.md` placeholder and fixed the malformed
  merged index row 05/06; refreshed `CONTEXT.md` snapshot/architecture/repo
  map/commands/locked decisions/protocol/board/backlog, `AGENTS.md`
  commands/rule 14/`read:project` gotcha, `PLAN.md` status, `README.md`
  test/crate claims and architecture/testing sections, and the
  `docs/context/README.md` gate/human-audit boundary section.

## Why it is built this way

The gate is mechanical only: it checks structure, paths, links, versions and
release-note presence, never prose truth (test counts, "latest release",
session narratives) which would be brittle regexes. Historical headings are
accepted through per-section synonyms rather than rewriting eighteen
historical files; only genuinely missing sections were added. Numbering was
made contiguous with a documented placeholder instead of renumbering twenty
historical files and breaking links. Node was chosen because it is already
on every runner and needs no install; the script runs in milliseconds.

## What went wrong

- The first gate run reported 41 problems across the tree: missing template
  sections in historical files, the numbering gap at 11, the merged 05/06
  index row and false positives from `ITERATION_RE` (it rejected dots in
  filenames like `v0.1.0`) and from the `…` ellipsis in an `AGENTS.md`
  placeholder path; both regexes were fixed.
- Iteration 05 put "What went wrong" at heading level 4, which the section
  checker (levels 2–3) did not see; promoted it to `###` in the existing
  hierarchy.
- The self-test initially expected the "referenced script" message but the
  inline-code path check also catches it first; the assertion now expects
  the actual clear `referenced path does not exist` message.
- The stale-fact audit found old §5 test counts (34/77), old repo map
  (`csp: null`, 200-entry history, `start_download`), old cookies/queue
  "locked decisions", and the old `read:project` board gotcha in `AGENTS.md`
  and `CONTEXT.md`; all were corrected.

## Evidence

- `node scripts/check-context.mjs` — OK: 30 iteration files indexed, linked
  and complete; manifests agree; release notes present (before adding 24–29
  it reported 24 files OK).
- `node scripts/test-check-context.mjs` — 8/8 deliberate failures detected.
- Local gates at branch tip: vitest 160 passed, cargo 286 passed, clippy
  clean, `npm run build` clean, check-brand OK (once staged).
- Deliberate broken index/link cases are covered by the self-test and the CI
  step (run link added on the PR).

## How to work with it

Run `node scripts/check-context.mjs` before every commit that touches docs,
versions or release notes; run `node scripts/test-check-context.mjs` when
changing the checker. Adding an iteration means adding its index row and
seven sections; bumping the manifest version means adding
`.github/release-notes/vX.Y.Z.md` with `<!-- pipelines -->` in the same
change. Prose audit stays manual (see `docs/context/README.md`).

## Left open

The gate does not judge whether prose is true; test counts, release state
and architecture descriptions still need the human/agent audit. The PR/CI
run evidence is recorded on the PR once the branch is pushed.
