# 07 — Brand: Winch — name, assets, the check-brand gate, data migration, PLAN v2

| | |
| --- | --- |
| Iteration | 07 — pull request 2 of the v0.1.0 assignment ([`ASSIGNMENT-v0.1.0.md`](../../ASSIGNMENT-v0.1.0.md), §9 row 2) |
| Branch | `chore/brand`, stacked on `ci/hygiene` |
| Rules | B-1…B-16 (§5 entire), PLAN v2 (§10); not in it: the repository rename itself (coordinator, after CI is green), platform badges (B-13 → PR 3) |
| Files | `brand/brand.json`, `brand/logo.svg`, `brand/brand.css`, `docs/brand.md`, `scripts/check-brand.sh`, `scripts/ci-smoke.sh`, `scripts/ci-release.sh`, `scripts/fetch-engine.sh`, `.github/workflows/ci.yml`, `src-tauri/src/migrate.rs` (new), `src/strings.ts` (new), `src/App.tsx`, `src/App.css`, `index.html`, manifests, `src-tauri/app-icon.svg` + `icons/*`, `src-tauri/installer/*`, README/PLAN/AGENTS/CONTEXT/THIRD-PARTY-LICENSES |
| Evidence | gates: vitest **36/36**, `tsc`+vite build green, cargo **87/87**, clippy `-D warnings` clean, `check-brand` OK; RED seen on a deliberately broken window title; logo rendered and eyeballed at 256/32/16 px |
| Not in this PR | the repository rename (`gh repo rename` — coordinator, after CI), version bump (stays 0.0.2), B-13 badges |

## The request

"§5 entirely: B-1…B-16, `scripts/check-brand.sh` running in CI, PLAN v2
(§10), `docs/brand.md`; plus the documentation every PR carries. Done when
merged; a local run of the gate is pasted in the PR — failing on a
deliberate mismatch, passing on the real tree; migration tested."

## What was built

**The name.** `Winch`, slug `winch`, identifier `com.auxfix.winch`, app repo
`auxfix/winch` (rename pending), landing repo `auxfix/winch-site` — decided
on the owner's behalf, evidence in [`docs/brand.md`](../brand.md): GitHub
`Winch in:name` → 1 563 repos, none a media downloader (top five listed
there); `winch downloader|youtube|audio in:name` → 0; web searches found
only unrelated products. `brand/brand.json` holds name, slug, identifier,
productName, tagline, oneLiner, website, issues, releases, author,
copyright, attribution ("Powered by yt-dlp") and the disclaimer verbatim.

**The assets.** `brand/logo.svg`: gradient tile (`#ff3d6e → #ff7a45 →
#a855f7`), white lowercase "w" as one continuous four-diagonal zigzag
stroke with round caps/joins, stroke-width 104 of 1024 — still legible at
16 px (rendered and eyeballed at 256/32/16). `src-tauri/app-icon.svg` is a
**byte-identical copy** (gate-checked with `cmp`); the full icon set was
regenerated with `npx tauri icon src-tauri/app-icon.svg` and the generated
`icons/android/`, `icons/ios/`, `icons/64x64.png` deleted; `public/favicon.svg`
is the tile without the desktop icon-grid inset; the NSIS `header.svg` /
`sidebar.svg` were redrawn with the new name and mark and rebuilt to BMP3
via `rsvg-convert` + `magick` (same 24-bit formats as before).

**The palette/type scale (B-10).** `brand/brand.css` declares `--brand-1/2/3`
(+ light variants), `--font-sans` (the system stack already in use) and
`--text-*` tokens; `src/App.css` imports it as its first line and maps
`--accent*` onto the tokens — the rendered app is pixel-identical.

**The gate (B-12, B-14).** `scripts/check-brand.sh` (new step in the
`frontend` job: `bash scripts/ci-step.sh check-brand bash
scripts/check-brand.sh`) compares package.json name, Cargo.toml package
name, `tauri.conf.json` productName/identifier/window title/mainBinaryName,
`index.html` `<title>` (`"<name> — <tagline>"`), the shell strings in
`src/strings.ts` (rendered by `src/App.tsx`), the release script's title
source (`--title "$app_name $tag"` twice, name from brand.json via node),
the README's first heading, and byte-equality of app icon and master logo —
all against `brand.json`. B-14: `git grep -i -E` over the old-brand patterns
may match only in `CONTEXT.md`, `docs/context/`, `ASSIGNMENT-v0.1.0.md`,
`.github/release-notes/v0.0.1.md` plus **exactly one line** in
`src-tauri/src/migrate.rs` (the legacy identifier constant) and one in
`src/strings.ts` (the banner). The script assembles its pattern from
fragments (`'yt''-ui|…'`) so it never matches itself.

**The rename (§5.5).** package.json + package-lock name; Cargo.toml
(package `winch`, lib `winch_lib`, real description, author `auxfix`,
Cargo.lock entry); `tauri.conf.json` (`productName "Winch"`,
`mainBinaryName "winch"`, identifier, window title); `index.html` (title,
`winch-theme` pre-paint key); App.tsx (strings module, `w` brand mark,
`winch-theme`); README (heading, links, artifact names, engine-layout
table, licensing); THIRD-PARTY-LICENSES; AGENTS (title, bundle table,
API paths, a new hard rule 15 and a fifth gate line); PLAN (see below);
`ci-smoke.sh`, `ci-release.sh`, `fetch-engine.sh` comment; Rust/frontend
test fixture names; `.gitignore` (stale `yt-dlp-ui/` line removed).
`.github/release-notes/v0.0.2.md` and `v0.0.2/` **deleted** — v0.0.2 was
tagged but never released (its `Release` job failed) and the assignment
retires it (C-8).

**PLAN v2 (§10).** `PLAN.md` gained "PLAN v2 — v0.1.0 scope (supersedes the
v1 locks)" — §10's ten-row table verbatim plus the unchanged list — a
pointer under "Definition of done (v1)", and a Decision log entry dated
2026-12-11 citing issue #26.

**ci-smoke without hard-coded paths.** The productName now carries a
capital and the binary is `winch`/`winch.exe`, so the smoke script reads
`productName`/`slug` from brand.json with node (preinstalled on all three
runners) and discovers each layout: Linux finds the engine directory under
`usr/lib` in the extracted AppImage (`find … -name engine -print -quit`)
and gets the `.deb` package name via `dpkg-deb -f … Package` and its files
via `dpkg -L`; Windows expects `%LOCALAPPDATA%/<productName>/<slug>.exe`
with `<install>/engine`; macOS `<productName>.app/Contents/MacOS/<slug>`.

**Data migration (B-16).** `src-tauri/src/migrate.rs` (new):
`migrate::run(legacy_config, legacy_data, new_config, new_data, marker)` —
pure, temp-dir tested, called from `setup()` **before** any store reads.
Copies `settings.json` (legacy config root), `history.json` and the
app-data engine download `yt-dlp`/`yt-dlp.exe` (legacy data root, name via
`health::binary_name`); never overwrites; never touches the legacy side;
marker `imported-from-0.0.x` prevents a second run; does nothing when the
new roots already hold data (all-or-nothing) or the legacy roots are
absent/file-less. The `{imported, downloads}` report sits in app state;
the new `migration_status` Tauri command hands it to the UI, which shows
the one-time dismissible banner — the exact string lives on the sanctioned
`src/strings.ts` line, rendered by `migrationBanner(n)`. The Windows/macOS
config and data directories coincide, so callers pass the same directory
twice; Linux splits them (see "Decisions" in `docs/brand.md`).

## Why it is built that way

- **brand.json + a gate, not discipline:** ten files carry brand strings;
  without a gate they drift within a PR. The gate is plain bash + node so
  it runs everywhere `ci-step.sh` does.
- **Byte-identical app icon:** a hand-edited "small improvement" of
  `app-icon.svg` is how master and shipped icons diverge; `cmp` makes that
  impossible to miss.
- **`mainBinaryName: "winch"`** pins the payload binary name instead of
  trusting each bundler's derivation from "Winch".
- **A command (`migration_status`), not an event, for the banner:** setup
  emits before the webview listens; an invoke on mount cannot miss and is
  an instant in-memory read.
- **All-or-nothing migration** ("new dir already has data → nothing at
  all"): partial imports would mix old and new state with no way back;
  copy-only keeps the legacy directory as the untouched backup.
- **v0.0.2 notes deleted, v0.0.1 kept:** the release job never published
  0.0.2, and `ci-release.sh` rehearses with the newest `v*.md` — a stale
  v0.0.2 file would silently become the rehearsal notes for v0.1.0.

## What went wrong

- **The gate matched itself:** the B-14 pattern literal sits in
  `check-brand.sh`'s own source, so the grep always flagged it. Fixed by
  building the pattern from fragments (`'yt''-ui|yt''ui|…'`).
- **`docs/brand.md` wanted to quote the banner** — the exact banner text
  contains an old-brand fragment and `docs/brand.md` is *not* on the B-14
  allowlist. The file now describes the string and points at the sanctioned
  line instead of quoting it.
- **AGENTS bundle-table edit duplicated the macOS row** (a python
  replace-without-assert); caught by reading the region back, fixed.
- **`migrate.rs` test typo** (`bool::assert(true)` — a method that does not
  exist): caught by the compiler, replaced with `assert!(…)`.
- **A pre-existing flaky test, not this PR's:** `cargo test` failed
  ~2-3 runs in 10 with
  `health::tests::real_ytdlp_override_passes_verification` — "engine did
  not answer --version" even though the probe timeout is 8 s and the fake
  engine is `#!/bin/sh; echo` (spawn/timeout flake under parallel test
  load; also failed on a bare `cargo test health::` loop, i.e. before any
  of this PR's Rust changes existed). Untouched here; recorded as a known
  issue in `CONTEXT.md` §quirks. The final gate runs below were green.

## Evidence

- `bash scripts/check-brand.sh` RED: `check-brand: FAIL — tauri.conf.json
  window title is 'Old Window Title', brand.json name is 'Winch'` (window
  title deliberately changed); GREEN on the real tree:
  `check-brand: OK — everything agrees with brand/brand.json (name: Winch,
  slug: winch)`.
- vitest **36/36** (34 + 2 banner tests), `npm run build` (tsc + vite)
  green, cargo **87/87** (77 + 10 migration tests), `cargo clippy
  --all-targets -- -D warnings` clean, `bash -n` clean on every touched
  script, `dpkg-deb`/`magick` BMP formats verified with `file`.
- The four bundler/output-name assumptions only a real runner can confirm
  are listed under "Left open".
- CI: the run on this head is linked in the PR description and recorded in
  `CONTEXT.md`'s work log by the next PR's commit.

## How to work with it

- Change a brand string: edit `brand/brand.json` **and** its mirrors
  (`strings.ts`, index.html, …) together, `git add -A`, then
  `bash scripts/check-brand.sh` — it needs the files staged (`git grep`
  sees tracked files only).
- Regenerate icons after touching `brand/logo.svg`: copy it over
  `src-tauri/app-icon.svg` byte-identical, `unset ARGV0; npx tauri icon
  src-tauri/app-icon.svg`, delete `icons/android/`, `icons/ios/`,
  `icons/64x64.png`, then rebuild the installer BMPs from the SVG sources.
- Migration is invisible in tests-by-default: to see the banner locally,
  copy a 0.0.x data directory next to the new one (same parent, legacy
  identifier name) before first launch, or point the temp dirs at a
  fixture — `migrate::run` is pure and directly callable.

## Left open

- **Only a real CI runner can confirm these** (first brand pipeline run):
  the exact AppImage resource directory under `usr/lib/<…>` (case!);
  the `.deb` control-file package name vs its file name (the smoke script
  reads both from the package, so it tolerates either); that the NSIS
  installer really lands in `%LOCALAPPDATA%\Winch` and the DMG app is
  `Winch.app`; and that `tauri icon`'s `.icns`/`.ico` carry the new mark
  inside real bundles. `ci-smoke.sh` discovers all of these paths instead
  of assuming them, so a surprise shows as a precise smoke failure.
- The repository rename itself (B-15) — coordinator, after CI is green;
  `docs/`, README and AGENTS already point at `auxfix/winch`.
- B-13 platform badges — PR 3. The macOS FFmpeg-source issue — filed with
  the PR 1 backlog (§11), untouched here.
- The `health.rs` spawn flake above is **not fixed** — it predates this
  branch; fixing it belongs to its own RED→GREEN pass.
