# 14 — The release job: manifest, mirror, notification

| | |
| --- | --- |
| Assignment | PR 11 of `ASSIGNMENT-v0.1.0.md` — C-5…C-7, S3-1…S3-6, §4 R-5/R-6 |
| Branch | `ci/release` (worktree, one commit on top of `main`) |
| New code | `scripts/release-manifest.mjs`, `scripts/mirror-upload.sh`, `scripts/mirror-purge.sh`, `scripts/test-mirror.sh`, `tests/release-manifest.test.ts` |
| Changed | `scripts/ci-release.sh`, `.github/workflows/ci.yml`, `README.md`, `AGENTS.md`, `CONTEXT.md`, `docs/context/README.md` |
| Verification | vitest 70 → 86, stub `gh` dry run + publish + edit-in-place, `bash -n`, `node --check`, workflow YAML parsed |
| Not verifiable without secrets/tag | the real S3 upload, the real CDN purge, the real `repository_dispatch`, a real tag run — all stub- or rehearsal-verified only |

## The request

After the three pipelines build the bundles, the release job must do more
than publish a GitHub Release: build a **versioned release manifest**
(R-5/R-6), publish it at stable URLs on a `releases` branch so the landing
repo can read it at build time, optionally copy the artifacts to an
S3-compatible mirror (Selectel or any AWS-CLI-compatible endpoint), and
optionally ping the landing when the manifest is live. All of it idempotent,
all of it skip-clean without secrets, and everything exercised long before
the first real tag — the release script already runs as a dry run on every
branch push.

Separately: the commit log in the release notes was derived from the newest
**tag**. `v0.0.2` is a tag whose release never published (the run failed;
see context 05), so a v0.1.0 run would have diffed the notes against a tag
whose commits are already in v0.0.1's history — nearly empty "What's
changed".

## What was built

### `scripts/release-manifest.mjs` (plain node 22, no dependencies)

- `parseFrontMatter` — a deliberately small YAML-ish subset (maps, scalar
  lists, one-level map lists, one nested map): the front-matter block
  between `---` lines at the top of `.github/release-notes/<tag>.md` may
  carry `title`, `highlights`, `requirements` (`windows`/`macos`/`linux`)
  and `screenshots` (`asset` + `alt`). The `front` subcommand writes the
  parsed block as JSON **and** the stripped body, so `ci-release.sh` never
  publishes the block to GitHub.
- `collectArtifacts` — reads the four installers from `dist/`; `bytes` from
  `stat`, `sha256` computed from the file, cross-checked against
  `SHA256SUMS` (mismatch = hard failure). Nothing is typed by hand.
- `classifyArtifact` — file name → `os`/`kind`/`arch`. The universal macOS
  DMG counts as both architectures; the landing schema types `arch` as a
  free string, so it is recorded as `x86_64` plus `archNote: "universal
  binary: x86_64 + arm64"` (the landing's validator ignores unknown keys —
  verified against `winch-site/src/lib/releases.ts`).
- `mergeReleases` / `buildManifest` / `truncateReleases` / `validateManifest`
  — idempotent merge by tag (a re-run replaces only its own entry),
  newest-first ordering, schema-1 validation with the same rules the landing
  enforces (`winch-site/src/lib/releases.ts` was read as the consumer
  contract), `releases.json` = the last 20.
- `build` subcommand — reads `--prev` (the previous `latest.json` from the
  `releases` branch) and `--mirrors-tsv` (the `name<TAB>url<TAB>ok` table of
  the mirror script), writes `latest.json`, `releases.json` and the
  per-release fragment `releases/<tag>/release.json`, prints a summary.

### The previous-release rule

`ci-release.sh` now derives the previous release from `gh release list`
(newest published release by `sort -V`, excluding the current tag), not from
`git tag`. The stub run proves `generate-notes` is called with
`previous_tag_name=v0.0.1` even when the childless `v0.0.2` tag exists.

### `ci-release.sh`, after the publish (the order matters)

1. **mirror upload** (optional): `scripts/mirror-upload.sh artifacts` copies
   every artifact + `SHA256SUMS` to `s3://<bucket>/releases/<tag>/` with
   `Cache-Control: immutable`, then HEAD/GET-checks each public URL and
   prints the `name<TAB>url<TAB>ok` table. S3-4: only `ok` rows become
   mirror links, so this MUST run before the manifest is built.
2. **manifest build** with the checked mirrors + the real `publishedAt` /
   `isPrerelease` read from the published release.
3. **manifest publish**: `latest.json` + `releases.json` +
   `releases/<tag>/release.json` are pushed to the `releases` branch with
   the throwaway-index technique (`GIT_INDEX_FILE` + `hash-object` +
   `update-index --cacheinfo`, the ci-report pattern — the working tree is
   never touched), then `latest.json` is attached to the release as an asset
   (C-11). Fragments of earlier releases survive the force push.
4. **mirror manifests** (optional): `latest.json`/`releases.json` to the
   bucket root, `max-age=300` (they change).
5. **CDN purge** (optional): `scripts/mirror-purge.sh` posts the release
   paths to the Selectel `cdn/v3/cache/tasks` endpoint — the shape the
   landing's stub-verified script documented; the auth header could not be
   re-confirmed from the provider docs in this iteration, so it defaults to
   `Authorization: Bearer <token>` and is overridable via `authHeader`.
   That is the generic shape, stated as such.
6. **landing notification** (optional): one `repository_dispatch`
   (`winch-release`, payload with the tag) to `auxfix/winch-site` with
   `LANDING_DISPATCH_TOKEN`; without it one log line and the landing's
   hourly schedule does the same job.

The rehearsal (`RELEASE_DRY_RUN=1`) builds and validates the manifest from
the real artifacts of the run and prints its summary, then stops — the whole
manifest path runs on every branch push.

Secrets never appear in `if:` (they cannot): the workflow maps them into the
release job's `env`, and each script tests `[ -z "${VAR:-}" ]` and skips
with exactly one log line. `MIRROR_S3_ENDPOINT`/`MIRROR_S3_BUCKET`/
`MIRROR_S3_ACCESS_KEY_ID`/`MIRROR_S3_SECRET_ACCESS_KEY`/
`MIRROR_PUBLIC_BASE_URL`/`MIRROR_CDN_AUTH_JSON`/`LANDING_DISPATCH_TOKEN`.

### `scripts/test-mirror.sh` — stub-verified

Creates stub `aws` and `curl` binaries that record every call, then checks:
both scripts skip with one line and zero recorded calls without secrets;
artifact uploads go under `releases/<tag>/` with immutable cache-control and
the endpoint flag; the table is `name<TAB>url<TAB>ok`; a URL answered 404
yields a `fail` row (and would contribute no mirror link); manifests upload
to the bucket root with `max-age=300`; the purge POSTs to
`{endpoint}/cdn/v3/cache/tasks` with the domain, the release paths and the
configured auth header. Wired into the `frontend` job as
`bash scripts/ci-step.sh test-mirror bash scripts/test-mirror.sh`. No cloud
resources were created; the report says stub-verified, not works.

## Why it is built this way

The manifest is assembled from verified artifacts and the notes' front matter
instead of typed values, so a byte count or URL cannot be wrong by hand. The
mirror runs before the manifest build because a mirror link enters only when
its public URL answered. Merge is keyed by tag and reads the previous
`latest.json` from the `releases` branch so a re-run edits in place. The commit
log comes from `gh release list` rather than `git tag`, because a tag can
exist without a published release (v0.0.2 did).

## What went wrong


- The stub `curl` in `test-mirror.sh` first took the last bare argument as
  the URL — but `curl -w '%{http_code}'`'s format string and `-H`'s value
  look exactly like bare arguments, so the 404 test hit the wrong string.
  The stub now skips option values (`-o`, `-w`, `--max-time`, `-H`, `-d`)
  while scanning, and detects the purge call via `-X POST`.
- The `check` helper's conditions were written as bare `$(…) -eq 5`; bash
  evaluated that as "run the command `5`". Wrapping each in `[ … ]` fixed
  it (12 failures that were all the harness's fault, not the scripts').
- The first ESM main-detection in `release-manifest.mjs` was string
  matching on `process.argv[1]`; replaced with the standard
  `resolve(argv[1]) === fileURLToPath(import.meta.url)`.

## Evidence

- vitest: 70 → **86** tests (+16 in `tests/release-manifest.test.ts`,
  fixtures in a temp dir: front matter, real bytes/sha256, SHA256SUMS
  mismatch, merge idempotence, 25 → 20 truncation, validation, mirrors only
  for `ok` rows).
- `scripts/test-mirror.sh`: 15 checks, all green.
- The release script against a scratch copy with four ≥ 50 MB sparse
  artifacts, a stub `gh`, a local bare origin:
  - `RELEASE_DRY_RUN=1` builds + validates the manifest and publishes
    nothing;
  - first real run publishes once and pushes the `releases` branch;
  - second run edits in place (`release edit` + `upload --clobber`, no
    second `release create`) and the manifest still lists exactly the
    merged releases;
  - `generate-notes` is called with `previous_tag_name=v0.0.1`, never
    `v0.0.2`.
- `bash -n` on all touched scripts; `node --check`; the workflow YAML parses
  (`python3 -I -c "import yaml; …"`).
- The CI run on this head is linked in the pull request.

## How to work with it

- Re-verify the mirror logic any time: `bash scripts/test-mirror.sh`
  (no network, no secrets, no cloud).
- Manifest locally: create tiny fixture files in a temp `dist/`, then
  `node scripts/release-manifest.mjs build --dist … --repo auxfix/winch
  --tag v0.1.0 --front front.json --notes-url … --published-at … --title …
  --out-dir out`.
- To switch the mirror on: add the secrets from README's "optional download
  mirror" section; nothing else to change.
- The `releases` branch is owned by the release job — never commit to it by
  hand; its root is `latest.json`, `releases.json` and
  `releases/<tag>/release.json` fragments.

## Left open

- The real S3 upload, CDN purge and dispatch are stub-verified only — no
  account was available. First real tag run with secrets must be watched.
- The Selectel purge auth header is the generic Bearer shape; re-read the
  provider docs when the mirror goes live (`authHeader` overrides it).
- `releases.json`'s 20-release truncation is tested on the builder, not
  against a branch that actually holds 20 releases.
- Nothing in the app changed; `ci-smoke.sh` untouched.
