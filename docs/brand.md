# Brand — Winch

Everything user-facing is named from one file: [`brand/brand.json`](../brand/brand.json).
`scripts/check-brand.sh` fails CI when any mirror below disagrees with it, so
change brand strings through `brand.json` and its mirrors together (see
[the gate](#the-gate-b-12b-14)). Set up by PR 2 of
[`ASSIGNMENT-v0.1.0.md`](../ASSIGNMENT-v0.1.0.md) (§5, B-1…B-16).

## brand.json

| Key | Value |
| --- | --- |
| `name` | `Winch` |
| `slug` | `winch` |
| `identifier` | `com.auxfix.winch` |
| `productName` | `Winch` |
| `tagline` | `Pull videos in. Keep them.` |
| `oneLiner` | `A desktop downloader for YouTube, Instagram, VK and Rutube — and every other site yt-dlp supports. One link in, a file on your disk.` |
| `website` | `https://auxfix.github.io/winch-site/` |
| `issues` | `https://github.com/auxfix/winch/issues` |
| `releases` | `https://github.com/auxfix/winch/releases` |
| `author` | `auxfix` |
| `copyright` | `© 2026 auxfix` |
| `attribution` | `Powered by yt-dlp` |
| `disclaimer` | `Not affiliated with or endorsed by YouTube, Instagram, Meta, VK or Rutube.` |

## Decisions made on the owner's behalf (2026-12-11)

- **Name `Winch`, slug `winch`, identifier `com.auxfix.winch`;** app
  repository `auxfix/winch` (rename happens after this PR is green, done by
  the coordinator, not in this PR), landing repository `auxfix/winch-site`.
  The name passed §5.1 (hard rules) and §5.2 (evidence below). A formal
  trademark search stays the owner's decision and has not been done.
- **Migrated history entries get `platform = youtube`** — when the platform
  field arrives with the history schema (a later PR; H-10 infers it from the
  link). This PR copies history files **unchanged**.
- **The migration module takes four directory roots, not two.** The
  assignment sketched "a pure function over two directories"; that fits
  Windows and macOS, where config and data share one directory, but Linux
  splits them (`~/.config/<id>` vs `~/.local/share/<id>`). `migrate::run`
  therefore carries both roots for both sides; the Windows/macOS callers pass
  the same directory twice. Correctness beat the literal signature; the
  deviation is recorded here and in `docs/context/07_brand.context.md`.
- **The binary is pinned with `mainBinaryName: "winch"`** in
  `tauri.conf.json` so bundler output (`winch.exe`, `Winch.app/Contents/
  MacOS/winch`, `.deb` payload) does not depend on how each bundler derives
  binary names from `productName` ("Winch").

## Naming evidence (§5.2, verified 2026-12-11)

- GitHub search, `Winch in:name` → 1 563 repositories, none a media
  downloader. Top five by stars: `trailofbits/winchecksec` (★621),
  `macchrome/winchrome` (★511), `pure100kim/WinchRack_Type2` (★132),
  `mozilla/winchan` (★53), `v6cl/WinchRack` (★43).
- `winch downloader in:name`, `winch youtube in:name`, `winch audio in:name`
  → 0 results. `winch video in:name` → 1 unrelated repository.
- Web searches (`"Winch" app`, `"Winch" downloader`, `"Winch" video`) found
  only unrelated uses: winch-gadget Android apps, a "Winch" ASO tool on
  Setapp, "Pixel Winch" (a Mac screen ruler), an unofficial Arch WSL distro,
  off-road training apps. Nothing in the video/audio downloader category.
- §5.1 hard rules check: 5 letters, Latin only, no digits/hyphens; contains
  none of the forbidden fragments; reads fine in English and Russian; the
  design does not depend on owning a domain (B-6) — all web links are
  github.io / github.com.

## Logo and icons (B-8, B-9)

- Master: [`brand/logo.svg`](../brand/logo.svg) — a rounded-square tile in
  the brand gradient with a white lowercase **w** drawn as one continuous
  cable-like zigzag stroke (four diagonals, round caps and joins). The tile
  is its own background, so the mark reads on light and dark; it stays
  legible at 16 px. No platform logos, no download-arrow-in-a-circle.
- `src-tauri/app-icon.svg` **must be a byte-identical copy** of the master —
  the gate compares bytes. Icon set is generated:
  `npx tauri icon src-tauri/app-icon.svg`, then delete the generated
  `icons/android/`, `icons/ios/` and `icons/64x64.png` (this app ships
  desktop only).
- `public/favicon.svg` — the same tile without the desktop icon-grid inset.
- Windows installer artwork: `src-tauri/installer/{header,sidebar}.svg` are
  hand-written sources with the new name and mark; regenerate the BMPs with
  `rsvg-convert -o x.png x.svg && magick x.png -type TrueColor BMP3:x.bmp`.

## Palette and type scale (B-10)

[`brand/brand.css`](../brand/brand.css) declares the tokens; `src/App.css`
imports it as its first line and maps its theme variables onto the brand
colors, so the app renders pixel-identical to before the rebrand:

- `--brand-1/2/3`: `#ff3d6e`, `#ff7a45`, `#a855f7` (the gradient, dark
  theme); `--brand-*-light`: `#e5185a`, `#ff5f3c`, `#8b49ff` (light theme).
- `--font-sans`: the system font stack the app already used (no webfont,
  nothing downloaded at runtime).
- Type scale `--text-2xs … --text-xl` mirrors the sizes `src/App.css`
  renders today; new UI should use the tokens. Existing one-off sizes stay
  as they are until the design-system PR touches them.

## Strings (B-11)

Tagline, one-liner, disclaimer and attribution live in `brand.json`. The
shell's user-visible strings start the strings module (S-5):
[`src/strings.ts`](../src/strings.ts) holds `BRAND_NAME`, `TAGLINE`, `FOOTER`
(`Winch · Powered by yt-dlp`) and `migrationBanner()`. The About box, README
and release notes reuse the disclaimer/attribution verbatim.

## The rename map (§5.5) — where the old brand lived

| Place | Now |
| --- | --- |
| `package.json` `name` | `winch` (+ the same in `package-lock.json`, both entries) |
| `src-tauri/Cargo.toml` | package `winch`, lib `winch_lib`, real description, author `auxfix` (+ `Cargo.lock` entry) |
| `src-tauri/tauri.conf.json` | `productName` "Winch", `identifier` `com.auxfix.winch`, window title "Winch", `mainBinaryName` "winch" |
| `index.html` | `<title>Winch — Pull videos in. Keep them.</title>`, pre-paint theme key `winch-theme` |
| `src/App.tsx` | brand name, tagline and footer from `src/strings.ts`; theme key `winch-theme`; brand mark is a "w" |
| `public/favicon.svg`, `src-tauri/app-icon.svg`, `src-tauri/icons/*` | regenerated from `brand/logo.svg` |
| `src-tauri/installer/*` | new SVG sources + regenerated BMPs |
| `scripts/ci-release.sh` | release title = `$(brand.json name) $tag` |
| `scripts/fetch-engine.sh` | comment no longer names the old app |
| `scripts/ci-smoke.sh` | no hard-coded app paths anywhere: it reads `brand.json` with node and discovers layouts (AppImage engine dir found under `usr/lib`; `.deb` via `dpkg-deb -f … Package` + `dpkg -L`; Windows `%LOCALAPPDATA%\<productName>\<slug>.exe`; macOS `<productName>.app/Contents/MacOS/<slug>`) |
| `README.md`, `PLAN.md`, `CONTEXT.md`, `AGENTS.md`, `THIRD-PARTY-LICENSES.md` | renamed (CONTEXT.md keeps deliberate historical mentions) |
| `.github/release-notes/v0.0.2.md` + `v0.0.2/` | **deleted** — v0.0.2 was never published (its tag run failed; see `docs/context/05_…context.md`) and the assignment retires it |
| Rust test fixtures, frontend test title, `.gitignore` | old fixture-dir names replaced |
| Repository and API paths | `auxfix/winch` in docs (rename is the coordinator's step, after CI is green) |

## The gate (B-12, B-14)

`bash scripts/check-brand.sh` — runs in the `frontend` job of `ci.yml`
(`bash scripts/ci-step.sh check-brand …`) and locally. Run it after
`git add` (it greps **tracked** files, so brand-new files must be staged
first). It fails when any of these disagree with `brand.json`:

`package.json` name · `Cargo.toml` package name · `tauri.conf.json`
`productName` / `identifier` / window `title` / `mainBinaryName` ·
`index.html` `<title>` · the shell strings in `src/strings.ts` (rendered by
`src/App.tsx`) · the release script's title source · the README's first
heading · byte-equality of `src-tauri/app-icon.svg` and `brand/logo.svg`.

It also enforces B-14: `git grep -i -E '<the old brand patterns>'` may match
only in `CONTEXT.md`, `docs/context/*.md`, `ASSIGNMENT-v0.1.0.md` and
`.github/release-notes/v0.0.1.md` (published history), plus **exactly one
line** each in `src-tauri/src/migrate.rs` (the legacy identifier constant)
and `src/strings.ts` (the import banner text). Anything else fails with
`file:line` output. The script builds its own search pattern from string
fragments so it never matches itself.

RED → GREEN evidence from this PR: with the window title deliberately
changed, the gate prints
`check-brand: FAIL — tauri.conf.json window title is 'Old Window Title', brand.json name is 'Winch'`;
on the real tree it prints
`check-brand: OK — everything agrees with brand/brand.json (name: Winch, slug: winch)`.

## Data migration (B-16)

One module: `src-tauri/src/migrate.rs`. `migrate::run` is a pure function
over the two legacy roots, the two new roots and a marker path; unit-tested
with temp dirs (10 tests). Rules:

- runs once in `setup` **before** anything reads settings or history;
- legacy roots = the siblings of the new config/data directories named with
  the legacy 0.0.x identifier (the constant lives on the sanctioned line in
  `migrate.rs`);
- **copies** `settings.json`, `history.json` and the app-data engine
  download (`yt-dlp` / `yt-dlp.exe`, named via `health::binary_name`) —
  never moves, never overwrites, leaves the legacy side untouched;
- does nothing when the new directories already hold data (all-or-nothing),
  when both legacy roots are absent, or when the legacy roots hold none of
  the three files;
- writes `imported-from-0.0.x` into the new data dir so it never runs twice;
- reports `{ imported, downloads }`; `lib.rs` keeps the report in app state
  and the `migration_status` command hands it to the UI (an instant read,
  it never blocks), where `src/App.tsx` shows the one-time dismissible
  banner. Its exact text — including the old app's name — lives only on the
  single sanctioned line of `src/strings.ts`
  (`migrationBanner(n)` renders "Imported your settings and N downloads
  from" + the legacy name).
