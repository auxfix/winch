# 01 — "Update engine" keeps using the bundled ffmpeg / ffprobe / deno

| | |
| --- | --- |
| Iteration | 01 |
| Branch | `pr/1-update-engine-siblings` |
| Pull request | none was ever opened for it — it was merged before the first pull request existed on the repository |
| Commit | `17532e9` — `fix(engine): an updated or overridden yt-dlp keeps using the bundled ffmpeg/ffprobe/deno` |
| Merged | fast-forward to `main`, 2026-12-11 ~15:35 UTC |
| CI | green on the head: [run 48812657414](https://github.com/auxfix/yt-dlp-ui/actions/runs/48812657414); `main`: [run 48815255332](https://github.com/auxfix/yt-dlp-ui/actions/runs/48815255332) |
| Tests | cargo 71 → **77** (6 new), clippy `-D warnings` clean, vitest 34/34, `npm run build` ok |
| Requirement | US-1.4 — an "Update engine" must not break downloads |

## Why this iteration existed

The session opened with a short brief from the user:

> pipelines. windows pipeline. mac os pipeline. find a way to create best out
> of box and plug and play experience so users could just download artefact
> full packed and run it. check licensing update if needed. make MRs. merge
> them when they green … you are gate keeper … dont ask me anything you have
> full access just ping me when you done. also log you work in context and
> agents mds.

Reading the code before touching CI showed that "plug and play" was already
broken on the one platform that shipped: after pressing **Update engine**, the
next launch showed "Missing components" and downloads ran without the bundled
tools. That was fixed first, on its own branch, before any pipeline work.

## The bug

`src-tauri/src/lib.rs` has `resolved_engine`, which decides *which yt-dlp runs*:

1. a manual override path from Settings (if the file exists),
2. the nightly that **Update engine** downloaded into app-data,
3. the bundled yt-dlp,
4. bare `yt-dlp` on PATH (dev).

It then returned `(engine_path, engine_path.parent())` — the engine's **parent
directory** as the home of ffmpeg, ffprobe and deno — for *every* origin.

That is only right for the bundled engine, whose resources are laid out as

```
<bundle>/engine/yt-dlp
<bundle>/engine/ffmpeg
<bundle>/engine/ffprobe
<bundle>/engine/deno
```

**Update engine** (`src-tauri/src/updater.rs`) writes *only* `yt-dlp` into the
app-data directory. So after an update:

- the preflight (`src-tauri/src/health.rs`) looked for ffmpeg/ffprobe/deno in
  app-data, did not find them, and showed the **"Missing components"** banner
  with Download disabled — on every launch, until the user deleted the update;
- `src-tauri/src/downloader.rs` started yt-dlp with
  `--ffmpeg-location <app-data>` and without the bundled deno on PATH, so
  yt-dlp reported `exe versions: none` / `JS runtimes: none` and could not
  solve YouTube's JS challenges.

A manual override path had the same effect.

## The fix

New module `src-tauri/src/engine.rs` with one public function:

```rust
pub fn sibling_dir(bundled_engine: Option<&Path>, engine: Option<&Path>) -> Option<PathBuf>
```

Rules, in order:

1. A bundle only counts when its yt-dlp is really there
   (`bundled_engine.filter(|p| p.is_file())`). A dev build has no resources
   and must keep resolving tools from PATH.
2. Candidate directories: the bundle's directory, then the running engine's
   directory (de-duplicated).
3. The first candidate that **holds the tools itself** (an executable
   `ffmpeg`, named `ffmpeg.exe` on Windows via `health::binary_name`) wins.
4. If none holds the tools: name the bundle anyway, so a *broken bundle* is
   reported as such instead of silently falling back to PATH; else the
   engine's directory (self-contained override / dev checkout); else `None`
   (PATH lookup).

`lib.rs` got `bundled_engine_path(app)` (the resource path of the bundled
yt-dlp) and `resolved_engine` now calls
`engine::sibling_dir(bundled_engine_path(app), engine)`.

Invariants after the fix (also the test names in `engine::layout_tests`):

| Situation | Tools come from |
| --- | --- |
| updated engine in app-data + intact bundle | the bundle (`updated_engine_keeps_the_bundled_siblings`) |
| bundled engine | the bundle (`bundled_engine_keeps_its_own_directory`) |
| override, no bundle, override dir has the tools | the override's directory (`override_without_a_bundle_uses_its_own_tools`) |
| lone override + bundle | the bundle (`lone_override_falls_back_to_the_bundle`) |
| no bundle, no engine | PATH lookup (`path_engine_without_a_bundle_uses_path_lookup`) |
| bundle that lost its tools | the bundle — so the error names the missing file (`broken_bundle_is_named_as_the_missing_location`) |

## Proof (RED → GREEN)

`cargo test layout_tests` run against the old behaviour failed **3 of 6**:
`updated_engine_keeps_the_bundled_siblings`,
`lone_override_falls_back_to_the_bundle`,
`broken_bundle_is_named_as_the_missing_location` — each with
`left: Some(<engine dir>)`, `right: Some(<bundle>)`. After the fix: 6 of 6.

The fixtures write stub files into `std::env::temp_dir()` sub-directories and
mark them executable (`PermissionsExt` under `#[cfg(unix)]`).

> Found later, on the Windows runner (iteration 02): the fixtures wrote plain
> `ffmpeg`, while `sibling_dir` looks for `ffmpeg.exe` on Windows — four of
> the six tests failed there. Fixed in `323a976` by naming fixtures through
> `health::binary_name`. Rule 12 in `AGENTS.md` now covers it.

## What else landed with it

- `.github/workflows/ci.yml` triggers on **every branch** (`branches: ["**"]`)
  so that each PR head gets its own run before its fast-forward merge.
- `CONTEXT.md`: the **Pre-flight** log of the assignment (10 checks with UTC
  timestamps) and the start of the **Work log — v0.0.2**.

## Pre-flight (run before the pipeline work, logged in `CONTEXT.md`)

Nine of ten checks passed outright. Two needed judgement, both recorded:

- *Check 5* asked for a `pnpm` command; the repository has no `pnpm-lock.yaml`
  and no `test` script, so the npm equivalents were used (`npm ci`,
  `npx vitest run`, `npm run build`, `cargo test`, `cargo clippy`).
- *Check 7* (plan usage window) was answered "PASS, by the clock".

## How to work with it

- Touch engine resolution only through `engine::sibling_dir` /
  `engine::resolve_engine`; never derive the tools' directory from the
  engine's parent again (`AGENTS.md` rule 11).
- Add a case to `layout_tests` for every new origin or layout.
- Run the whole gate locally: `cd src-tauri && cargo test && cargo clippy
  --all-targets -- -D warnings` (prefix `unset ARGV0;` in ZCode's shell).

## Left open

- Nothing functional. The fixtures' Windows naming was the only fallout
  (fixed in iteration 02).

Next: [02 — Windows pipeline and a readable CI report](02_windows_pipeline_and_ci_report.context.md).
