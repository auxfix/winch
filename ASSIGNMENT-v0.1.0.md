# Final Technical Assignment — **`<NAME>` v0.1.0** (first stable release)

_Written 2026-12-11 (about 21:45 MSK) from the live state of the repo and of GitHub,
not from older notes. Point an autonomous agent at `/home/auxfix/code/mii/yt-ui` and paste
this whole file. The agent should not need anything else._

**Mission.** Turn the live app **yt-ui** (`auxfix/yt-dlp-ui`) into a rebranded, multi-platform
desktop downloader — **YouTube, Instagram, VK and Rutube as first-class platforms, every other
yt-dlp site as a fallback** — with explicit, tested business logic for formats, the queue,
authorization, history and files. Ship the **first stable release v0.1.0** for Linux, Windows and
macOS from three green pipelines. Publish a **separate landing-site repository** with its own
CI/CD that is coupled to the app by exactly one thing: the release manifest.
Work fully autonomously, ask nothing, send one report at the end.

---

## 0. Fill-in slots

The decisions below were made on the owner's behalf. **To override one, edit its row before
launching**; the rest of this document follows from them.

| Slot | Default | Meaning |
| --- | --- | --- |
| `NAME` | **Winch** | Product name. `NAME` in the text below always means this value. |
| `slug` | `winch` | Lowercase form used in repos, identifiers and file names. |
| App repository | `auxfix/winch` | The existing `auxfix/yt-dlp-ui`, renamed. |
| Landing repository | `auxfix/winch-site` | New, public. Its own history, CI and deploy. |
| Bundle identifier | `com.auxfix.winch` | Replaces `com.auxfix.ytui`. Frozen once v0.1.0 ships. |
| Version | `0.1.0` | Replaces the prepared but never released 0.0.2. |
| Download mirror | Any S3-compatible object storage; **Selectel** is the reference provider | Optional, driven only by repository secrets. |
| Landing hosting | GitHub Pages, with the same site optionally mirrored to that storage | No domain is assumed or required. |

Reading of the owner's request "selectel or else integration": a fast download mirror and optional
static hosting in a Russian cloud, because GitHub release downloads are slow for the VK/Rutube
audience. It is implemented provider-agnostically (any S3-compatible endpoint works) and never
creates cloud resources or spends money.

---

## 1. Verified state at the start (final — do not re-derive)

### 1.1 Repository and GitHub

| Item | State on 2026-12-11 |
| --- | --- |
| App repo | `auxfix/yt-dlp-ui`, public, MIT, no description, no homepage, no topics |
| `origin/main` | `b8aa5f8` |
| Local checkout | `/home/auxfix/code/mii/yt-ui`, `main` at `0577858` — **3 commits behind** `origin/main` (the owner merged PRs #3, #4, #7 in the GitHub UI at 18:22 UTC; local `main` was never fast-forwarded) |
| Version fields | `0.0.2` in `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and both lockfiles |
| Tags and releases | Only `v0.0.1` exists (published: Linux AppImage + deb). **`v0.0.2` was never tagged** — its notes and four screenshots sit unused in `.github/release-notes/v0.0.2*` |
| Pull requests | #3, #4, #7 merged; #1, #2, #5, #6 closed throwaways. Branches `pr/1…pr/4` still exist on the remote |
| Branch protection | None. `delete_branch_on_merge` is off |
| Landing | None. GitHub Pages is not enabled anywhere |

Already on `main` from the previous assignment and to be kept as-is unless this document says
otherwise:

- **Three pipelines in one workflow** (`.github/workflows/ci.yml`): jobs `frontend`, `rust`,
  `linux`, `windows`, `macos`, `release` (tag pushes only, needs all five), `report`.
  Triggers: push on every branch, push of `v*` tags, `pull_request`, `workflow_dispatch`.
- **The commit on `main` is proven green**: run `48842786536` on `b8aa5f8` completed Linux,
  Windows and the universal macOS DMG all green (18:01–18:17 UTC). The later push run on `main`
  itself (`48846587387`) has only the macOS job left, stuck `queued` since 18:22 UTC — runner
  scarcity, not a code failure. Fixing that run is not part of this assignment.
- **Licensing corrected**: bundled ffmpeg/ffprobe are GPL-3.0-or-later builds
  (`--enable-gpl --enable-version3`, confirmed by running the binary), `licenses/gpl-3.0.txt`
  shipped, `ci-smoke.sh` fails any `--enable-nonfree` build.
- **Release tooling**: `scripts/ci-release.sh` verifies all four artifacts, writes `SHA256SUMS`,
  assembles the notes (the template must contain a `<!-- pipelines -->` line), publishes
  idempotently. Opt-in code-signing hooks exist for Apple and Windows.
- **New icon and artwork** (`src-tauri/app-icon.svg`, `public/favicon.svg`,
  `src-tauri/installer/*`) — they carry the old brand and will be replaced.
- Baseline gates on `b8aa5f8`: cargo **77/77**, clippy clean, vitest 4 files green, build ok.

### 1.2 What the app does today (the gap to close)

| Area | Today |
| --- | --- |
| Output | Two modes only: mp3 (`-x --audio-format mp3`) or video (`-S res:1080`). No presets, no quality choice |
| Concurrency | One download at a time, button disabled while running. No pause, cancel or retry |
| Platforms | YouTube only in practice; title reads "yt-ui — YouTube downloader" |
| Authorization | One global cookie source for every URL (`chrome`, `none` or a cookies.txt file), plus a one-retry-without-cookies chain |
| Proxy | None |
| Errors | One YouTube-specific cookie detector; everything else is a red line plus the raw engine output |
| History | Passive list (`url`, `title`, `mode`, `ok`, `ts`, `file_path`), capped at 200, no actions, no search |
| Settings | `save_path`, `cookie_file`, `cookie_mode`, `engine_path` — no schema version, no migration |
| Files | No "open" or "show in folder" (the opener plugin was removed as unused). Fixed `{title}` template |
| Security | `csp: null` |

### 1.3 Dev machine

- `gh` is installed and logged in as `auxfix` (keyring; scopes `repo`, `workflow`, `gist`,
  `read:org`). Pushes go over SSH.
- ZCode's shell is zsh and exports `ARGV0`, which breaks the node/npm/cargo shims: start those
  commands with `unset ARGV0;`. Quote refspecs (`"${sha}:refs/heads/x"`).
- GNOME/Wayland desktop with `spectacle`, ImageMagick `convert` and `rsvg-convert` (screenshots
  are feasible; the previous session produced four). The Docker socket is not usable.
- Network position: Instagram and possibly other platforms may be unreachable directly from this
  machine. If a locally running proxy already exists (for example on `127.0.0.1:10808`), it may be
  used **only for verification** of blocked platforms. Never install, reconfigure or pay for one.

Everything else — operating rules, quirks, pipeline details — is in the repo's `AGENTS.md` and
`CONTEXT.md` on `origin/main`. They stay authoritative except where §10 supersedes them.

---

## 2. Working mode and authority

- **Full technical freedom** over design, code structure, test design, CSS, copy, commit
  granularity and PR ordering inside §9. Anything not fixed by this document is the agent's call.
- **No questions to the user, ever** — including in the final report. Every open decision is
  resolved by picking the simplest option that satisfies this document and recording the choice in
  `CONTEXT.md`.
- **Notify-on-done only.** Intermediate communication happens through commit messages, PR
  descriptions and the work log. Silent failure is forbidden: when something cannot be done, the
  final report says so plainly.
- **Explicitly authorized** (all of these are outward-facing; they are in scope):
  push branches; open and merge pull requests; fast-forward `main`; push the `v0.1.0` tag and
  publish the release; edit the `v0.0.1` release notes; **rename `auxfix/yt-dlp-ui`**;
  **create `auxfix/<slug>-site`**; enable GitHub Pages on the landing repo; set repo description,
  homepage and topics; delete merged branches; open issues for the backlog; push to the
  `ci-report` and `releases` branches.
- **Forbidden**: force-pushing or rewriting `main`; deleting a tag or release; dropping a
  pipeline or weakening a test to make CI green; creating or editing repository secrets; creating
  cloud resources; comments or issues on third-party repos; committing anything from
  `src-tauri/engine/`.
- **Pull requests must exist as real GitHub PRs.** Create one per branch as soon as it is pushed
  (`gh pr create --title "<commit subject>" --body-file <commit message>`), and merge by
  fast-forwarding `main` over SSH once every pipeline is green on that PR's own head — the
  convention already written in `AGENTS.md`. A branch without a PR is not a delivered unit.
- **Log as you go.** One `CONTEXT.md` work-log entry per PR (branch, what, why, evidence, CI
  link). New operating rules go into `AGENTS.md` in the same PR they become true.

---

## 3. Pre-flight — run before touching anything

Record every result in `CONTEXT.md` under `## Pre-flight — v0.1.0` with a UTC timestamp.
Run all checks even if an early one fails. **If any hard check fails: stop, send the early-stop
report of §14.2, do no work.**

| # | Check | Command | Pass condition | Hard? |
| --- | --- | --- | --- | --- |
| 1 | `gh` logged in | `gh auth status` | account `auxfix`, scopes include `repo` and `workflow` | hard |
| 2 | SSH push works without a prompt | `ssh -o BatchMode=yes -T git@github.com` and `ssh-add -l` | the `Hi auxfix!` greeting; an identity is listed | hard |
| 3 | Local repo syncs cleanly | `git fetch origin && git merge --ff-only origin/main` | fast-forward succeeds, `HEAD` is `b8aa5f8` (or a descendant of it on `main`), `git status --porcelain` is empty | hard |
| 4 | Baseline gates green on that commit | `unset ARGV0; npm ci && npx vitest run && npm run build` and, in `src-tauri`, `cargo test` and `cargo clippy --all-targets -- -D warnings` | all pass; write down the test counts | hard |
| 5 | Bundled engine runs | `bash scripts/fetch-engine.sh linux`, then a version probe of yt-dlp, ffmpeg, ffprobe and deno | all four answer | hard |
| 6 | Landing repo name is free | `gh repo view auxfix/<slug>-site` | a free name is settled: "could not be resolved" (404), or `<slug>-landing` if that one is taken (record it) | hard |
| 7 | A name passes §5.2 | the §5.2 searches | normally `NAME`; otherwise the next of the shortlist. This fails only if no name passes | hard |
| 8 | Screenshot tooling | `command -v spectacle convert rsvg-convert` | all present | soft |
| 9 | The app builds and launches locally | `unset ARGV0; npm run tauri build -- --bundles appimage` | an AppImage appears | soft |
| 10 | Platform reachability | an HTTP request to each of the four platform hosts | record which answer directly, which need the local proxy, which are unreachable | soft |
| 11 | Mirror secrets | `gh secret list` | record whether any `MIRROR_*` secret exists (none is expected) | soft |

A failed soft check is documented and worked around. Token pool: note the start time and move
on; the owner starts this run knowingly.

---

## 4. Target architecture — two repositories, one contract

```
auxfix/<slug>             the app      builds installers → GitHub Release + SHA256SUMS
      │                                 + release manifest (and, with secrets, a mirror copy)
      │        latest.json — the only coupling; no imports, no shared branches, no API calls
      ▼
auxfix/<slug>-site        the landing  static site; reads the manifest at build time;
                                        deploys to GitHub Pages (and, with secrets, a mirror)
```

- **R-1** No monorepo. The landing is not a folder, a `docs/` site or a `gh-pages` branch of the
  app repo. Neither repo imports code from the other.
- **R-2** The app never contacts the landing on its own. No phone-home, no automatic update
  check. The only exception is a button the user clicks (§11, optional).
- **R-3** The only permitted duplication between the repos is static brand material (logo,
  screenshots). The app repo's `brand/` folder is the source of truth; the landing carries its
  own copy.
- **R-4** The app's workflows never deploy the landing, and the landing's workflows never build
  the app. An optional one-line notification from the release job to the landing is allowed
  (§8.6) but must be skippable.
- **R-5** The manifest is published by the app's release job to the `releases` branch (the same
  pattern the repo already uses for `ci-report`), at stable URLs:
  `https://raw.githubusercontent.com/auxfix/<slug>/releases/latest.json` (newest release first)
  and `…/releases.json` (the last 20).
- **R-6** Manifest schema (version it; landing and app both validate against it):

```json
{
  "schema": 1,
  "repository": "auxfix/<slug>",
  "generatedAt": "2026-12-13T10:00:00Z",
  "latest": "v0.1.0",
  "releases": [{
    "version": "0.1.0", "tag": "v0.1.0", "title": "…",
    "publishedAt": "…", "prerelease": false,
    "notesUrl": "…", "highlights": ["…"],
    "screenshots": [{ "url": "…", "alt": "…" }],
    "requirements": { "windows": "…", "macos": "…", "linux": "…" },
    "assets": [{
      "os": "linux", "arch": "x86_64", "kind": "appimage",
      "name": "…", "bytes": 0, "sha256": "…", "url": "…", "mirrors": []
    }]
  }]
}
```

  `kind` is one of `appimage`, `deb`, `nsis`, `dmg`. `sha256` and `bytes` come from the
  verified artifacts, never typed by hand. `mirrors` is empty unless a mirror upload succeeded.

---

## 5. Branding and naming

### 5.1 Hard naming rules

- **B-1** Platform-neutral: the name contains none of `yt`, `you`, `tube`, `insta`, `gram`, `vk`,
  `rutube`, `4k`, `hd`, `mp3`, `downloader`.
- **B-2** No third-party trademark. Platform names may appear only in descriptive text
  ("works with YouTube, Instagram, VK and Rutube") and in the attribution "Powered by yt-dlp".
- **B-3** At most 10 characters, Latin letters only, no digits or hyphens; comfortable to type and
  to pronounce in English and in Russian; the slug is the lowercase form.
- **B-4** Not the name of a known product in the same category (video or audio downloaders, media
  savers) — measured by GitHub search and a plain web search.
- **B-5** `auxfix/<slug>` can be renamed to and `auxfix/<slug>-site` does not exist yet.
- **B-6** The design must not depend on owning a domain.

### 5.2 Naming procedure (about ten minutes; evidence goes into `docs/brand.md`)

1. GitHub: `gh api search/repositories -f q="<name> in:name" -f sort=stars` — read the top five.
2. Web: search `"<name>" app`, `"<name>" downloader`, `"<name>" video`.
3. A name **passes** if nothing found is a same-category product with notable presence.
4. If the name fails, take the next one from 5.3; if all fail, coin a new one under 5.1 and repeat.

### 5.3 Shortlist (screened on 2026-12-11 — collisions and domains only, not a trademark search)

| Rank | Name | What the screening found |
| --- | --- | --- |
| 1 | **Winch** | No media-downloader collision. Minor unrelated uses: an unofficial Arch WSL distro, a small Mac utility called Pixel Winch, off-road training apps. All obvious domains are registered. |
| 2 | Creel | Nothing notable on GitHub (top result 19 stars). Domains registered. |
| 3 | Jackdaw | Works, but several developer tools already use it (a Clojure library, directory tooling, a game-engine editor). |

A formal trademark search is the owner's decision and is not part of this assignment.

### 5.4 Brand assets (in the app repo, `brand/`)

- **B-7** `brand.json` — the single source of truth: `name`, `slug`, `identifier`, `tagline`,
  `oneLiner`, `website`, `issues`, `releases`, `author`, `copyright`, `disclaimer`.
- **B-8** One master logo (`logo.svg`, square, legible at 16 px, clear on light and dark) and the
  full icon set generated from it (`npm run tauri icon …`): PNG set, `icon.ico`, `icon.icns`,
  favicon, Windows installer artwork.
- **B-9** The app icon contains no platform logo and no download-arrow-in-a-circle cliché.
- **B-10** A short palette and type scale written as CSS variables; system fonts only (nothing is
  downloaded at runtime).
- **B-11** Tagline, one-liner and the disclaimer "Not affiliated with or endorsed by YouTube,
  Instagram, Meta, VK or Rutube." used in the About box, the README, the release notes and the
  landing footer.
- **B-12** `scripts/check-brand.sh` runs in CI on every push and fails if any of these disagree
  with `brand.json`: `package.json` name, `Cargo.toml` package name, `tauri.conf.json`
  `productName`, `identifier` and window title, `index.html` title, the strings shown in the shell,
  the release script's title, the README's first heading.
- **B-13** Platform badges in the UI are small source identifiers. Each uses an icon whose license
  permits it (record icon, source and license in `THIRD-PARTY-LICENSES.md`), or a text monogram if
  no such icon exists.

### 5.5 Rename map (every place the old brand lives — verified today)

`package.json` `name`; `src-tauri/Cargo.toml` name and its placeholder description "A Tauri App";
`src-tauri/tauri.conf.json` `productName`, `identifier`, window `title`; `src/App.tsx`
(`brand-name`, `brand-tagline`, the footer line, the localStorage key `yt-ui-theme`); `index.html`
title and pre-paint script; `public/favicon.svg`; `src-tauri/app-icon.svg` and `src-tauri/icons/*`;
`src-tauri/installer/*`; `scripts/ci-release.sh` (`--title "yt-ui $tag"`); `scripts/fetch-engine.sh`
comment; `README.md`, `PLAN.md`, `CONTEXT.md`, `AGENTS.md` (including the bundle-layout table that
reads `/usr/lib/yt-ui/engine/`) and `THIRD-PARTY-LICENSES.md`; `.github/release-notes/v0.0.2.md`;
tests that assert on the old strings; the old API paths in `AGENTS.md`.

- **B-14** Done means `git grep -n -i -E 'yt-ui|ytui|yt-dlp-ui|youtube downloader'` returns only
  deliberate historical mentions in `CONTEXT.md`.
- **B-15** Repository rename, after the brand PR is green and before it is merged: `gh repo rename`,
  then `git remote set-url origin git@github.com:auxfix/<slug>.git`. Verify that the old release
  URL still resolves (GitHub redirects) and that a new run reports correctly.
- **B-16** Data migration from yt-ui 0.0.1 (identifier `com.auxfix.ytui`), performed once on first
  launch: if the new data directory is empty and the legacy one exists, **copy** settings, history
  and the app-data engine override; write a marker so it never runs twice; leave the legacy
  directory untouched; show a one-time banner "Imported your settings and N downloads from yt-ui".
  If the new directory already has data, do nothing. Migrated history entries get
  `platform = youtube`.

---

## 6. Business logic — the contract for the app

Rules are numbered per area. **Any rule that can be exercised without the network needs an
automated test** (Rust unit tests for logic, vitest for the UI). Rules marked 🌐 need real sites:
verify them with the bundled engine against real links and record the outcome in
`docs/verification.md` (host, kind of link, preset, result, engine version, date — no personal
data). Every pure function named below (classification, preset → arguments, template, queue state
machine, error classification, settings migration) gets a table-driven test with at least two
positive and one negative case.

### 6.1 Platforms and links

- **P-1** First-class platforms: `youtube`, `instagram`, `vk`, `rutube`. Every other link is
  `generic` ("Other site") and is still downloaded through yt-dlp. An unknown site is never
  blocked.
- **P-2** A platform profile is one data row: id, display name, badge, link matchers, cookie
  domains, `login_expected`, extractor hints, known-limitations text, guide anchor. Adding a
  platform means adding a row and its tests, nothing else.
- **P-3** Link → platform is a pure, offline function. Starting matchers below — **confirm them
  against the bundled engine's extractors** (`yt-dlp --list-extractors` and the extractor source),
  do not trust this table blindly:

| Platform | Hosts and path shapes to check |
| --- | --- |
| YouTube | `youtube.com` (also `m.`, `music.`, `www.`), `youtu.be`, `youtube-nocookie.com`; `watch`, `shorts`, `live`, `playlist`, `@handle`, `channel`, `c`, `user`, `embed` |
| Instagram | `instagram.com` (also `www.`, `m.`); `/p/`, `/reel/`, `/stories/`, `/tv/`, profile pages |
| VK | `vk.com` (also `m.`), `vk.ru`, `vkvideo.ru`; `/video-<owner>_<id>`, `/video?z=`, `/video/playlist/`, clips, wall posts |
| Rutube | `rutube.ru` (also `m.`); `/video/<id>`, `/playlists/`, `/shorts/`, channels, `/video/<id>/?p=` |

- **P-4** Input is normalised before classification: surrounding whitespace is trimmed; if the
  pasted text contains a link among other words, the first `http(s)` link is used; a missing scheme
  gets `https://`; input with no dot in the host shows "That doesn't look like a link" and makes no
  network call.
- **P-5** Hosts match case-insensitively, with or without `www.` and `m.`. The classifier decides
  only the platform; whether a link is a single video or a playlist comes from metadata.
- **P-6** A failure on a first-class host is reported as "not supported for {Platform} yet" with the
  Update-engine action, never as a generic error.
- **P-7** `--impersonate chrome` stays on for every platform unless verification shows it breaks
  one; in that case it becomes a per-profile field with a test.
- **P-8** `docs/platforms.md` records, per first-class platform, what was verified on which engine
  version and date: anonymous video, video needing login, playlist, audio-only, best quality.
  The README and the landing state the same facts.

### 6.2 Link preview

- **M-1** A preview is fetched after a paste, or on Enter/Fetch for a typed link, after a 500 ms
  debounce. Only one request is in flight; a newer link makes an older result irrelevant.
- **M-2** The preview runs the engine in metadata-only mode through an `#[tauri::command(async)]`
  command, with the platform's cookie and proxy settings applied, with a 25 s timeout that can be
  cancelled. It never starts a download and writes nothing except the thumbnail cache.
- **M-3** Shown: thumbnail, title, channel or uploader, duration, platform badge, kind (video,
  audio-only, playlist, live), and the resolutions that actually exist.
- **M-4** States: idle, loading (skeleton), ready, error. Errors use the messages of §6.8.
- **M-5** Playlist: title, total count, thumbnail, an entry checklist (first 100 loaded, select
  all/none), "N of M selected". Above 200 entries, warn before adding.
- **M-6** Live streams are refused before download: "Live streams aren't supported yet" (§11).
  Finished live recordings download normally.
- **M-7** A preview is optional. Enter in the link field adds the item immediately; metadata is
  then resolved inside the job.
- **M-8** If the remembered preset asks for more than the video offers, the picker shows the real
  maximum ("720p — best available") instead of failing.
- **M-9** Preview results are cached in memory per session (last 50 links), never on disk.

### 6.3 Output formats

| Preset | Result | Behaviour | Default for |
| --- | --- | --- | --- |
| Audio · MP3 | `.mp3` | Extract and convert; quality choice applies | audio |
| Audio · M4A | `.m4a` | Best audio; no re-encoding when the source allows, otherwise AAC | |
| Audio · original | whatever the site offers | Best audio, no conversion | |
| Video · Universal MP4 | `.mp4`, H.264 + AAC, 8-bit, no HDR, plays everywhere | Prefer native compatible streams, remux only; if the site has none at or below the cap, download the best available and convert | **first run** |
| Video · Best quality | best video + best audio at or below the cap | Never re-encoded; merged with stream copy | |
| Custom | user's choice | container, video codec preference, resolution, frame-rate cap, HDR policy, audio codec | |

- **F-1** The chosen resolution is a maximum, never an upscale. Options: 360p, 480p, 720p, 1080p,
  2160p, 4320p, "Best available". Defaults: Universal 1080p, Best 2160p. The app remembers the
  last used preset.
- **F-2** Re-encoding happens only where the preset says so. Best quality is always stream copy.
- **F-3** If merging into MP4 fails because the streams do not fit the container, the file is
  saved as MKV instead, automatically, with one visible note. A download never fails just because
  the container was too strict.
- **F-4** When a site offers only pre-muxed single files, presets fall back to the best single
  file at or below the cap; F-3 still applies.
- **F-5** The audio-quality selector (Auto, 128, 192, 320 kbps) appears only for presets that
  convert. Auto is the engine's default.
- **F-6** Post-processing toggles: **embed metadata** (on), **embed chapters** (on, video, when
  the container supports them), **embed cover** (off). A toggle that the chosen output cannot
  honour is disabled, with a one-line reason.
- **F-7** The file extension always matches the container actually produced. The recorded path is
  the file after all post-processing (read it from the engine's final output), never a guess.
- **F-8** History stores the preset label and the exact selector used, so a repeat download
  reproduces it.
- **F-9** Conversion is shown as its own phase ("Converting"), counted as progress, and never
  treated as a stalled download.
- **F-10** Subtitles, SponsorBlock and thumbnail sidecar files are out of scope (§11).

### 6.4 File names and folders

- **N-1** Filename template with tokens `{title}`, `{channel}`, `{platform}`, `{quality}`, `{year}`,
  `{date}`, `{index}`, `{id}`. One-click choices: `{title}` (default), `{title} [{quality}]`,
  `{channel} - {title}`. The settings screen shows a live example. An unknown token is an error
  with the list of valid ones.
- **N-2** "Sort into platform subfolders" (default **on**): `<folder>/YouTube/`, `/Instagram/`,
  `/VK/`, `/Rutube/`, `/Other/`.
- **N-3** Names are valid on Windows, macOS and Linux at once, whatever system the app runs on:
  forbidden characters and control characters replaced, reserved device names suffixed, no trailing
  dot or space, at most 200 characters before the extension. Unicode and emoji are kept.
- **N-4** Collisions: an existing file is **never silently overwritten and never silently
  skipped**. A new download gets ` (2)`, ` (3)` and so on; history records the real path.
  Resuming the same item continues its partial file.
- **N-5** Partial files (`.part`, fragments, `.ytdl`) live next to the target, are cleaned up on
  cancel by default (setting: keep partial files), and are never shown as completed.
- **N-6** The save folder is checked when a job starts: it must exist and be writable (create and
  delete a probe file). If not, the job does not start, shows "Choose a download folder", and the
  queue holds the other jobs instead of failing them one by one.
- **N-7** Disk space: when metadata gives an estimated size, require free space of at least
  1.5× (1.1× when no conversion is possible). If short, the job waits with "Needs about 2.1 GB,
  1.4 GB free" and offers Continue anyway or Cancel. Unknown size: proceed. Failure of the
  space check itself is ignored.

### 6.5 Queue and job lifecycle

States: `queued`, `preparing`, `downloading`, `postprocessing`, `paused`, `completed`, `failed`,
`cancelled`. Terminal: the last three.

- **Q-1** "Add to queue" from the preview; Enter in the link field for an immediate add. Adding the
  same link twice is allowed.
- **Q-2** A playlist becomes a **batch**: one job per selected entry, each with its own pause,
  cancel and retry, shown under a collapsible header "Playlist: {title} (12 of 25)".
- **Q-3** Order is first in, first out. Concurrency is a setting (default 2, range 1–5) **and at
  most one active job per platform** (default 1) to avoid rate limits and bot checks. A job held
  back says "waiting for another YouTube download".
- **Q-4** Pause works on an active job (the process is stopped, partial files are kept, state
  `paused`) and on a waiting job. Pause all / Resume all exist.
- **Q-5** Resume restarts the job with the same selector. The partial download continues where the
  site supports it; where it cannot, it starts over. The UI says "Resume" and never claims a
  percentage it does not know.
- **Q-6** Cancel on an active job asks for confirmation in the app ("Cancel this download?"); on a
  waiting job it is immediate. Partial files are deleted unless N-5's setting says otherwise. A
  cancelled job disappears from the queue and is not written to history.
- **Q-7** Retry on a failed job re-queues it in place, reusing partial files; "Restart from
  scratch" in the job menu deletes the partial files first.
- **Q-8** Automatic retries only for transient errors (network, rate limit, stall): at most 2
  (setting 0–5), waiting 15 s then 60 s, with a visible countdown "Retrying in 12 s (2 of 3)".
  No automatic retry for any other class.
- **Q-9** Stall: no bytes for 180 s (setting) counts as transient and uses Q-8. The engine's own
  retries stay enabled.
- **Q-10** Closing the window with unfinished jobs asks in the app: "Quit? 2 downloads will be
  paused and can be resumed next time." On quit, running jobs are stopped (the child process is
  killed, as today) and the queue is saved.
- **Q-11** After a restart, jobs that were running are `paused`; waiting jobs stay `queued` but
  **nothing starts by itself**. A banner offers "Resume all". Downloads begin only on an explicit
  action.
- **Q-12** The queue is persisted in app-data as `queue.json`, written atomically, holding only
  unfinished jobs and what is needed to resume them.
- **Q-13** Progress and state changes are events carrying the job id. Existing throttles stay
  (Rust: at least 100 ms or 1 %; frontend coalescing). Only the affected row re-renders.
- **Q-14** The queue list shows per job: thumbnail or placeholder, title, platform badge, phase,
  progress bar with percent, downloaded of total, speed and ETA, and its actions. Finished jobs
  stay listed with "Open" until dismissed.

### 6.6 Authorization (cookies)

- **A-1** Each first-class platform and the "Other sites" profile have their own source: a browser
  (at least Chrome, plus those that work reliably per OS), a cookies.txt file, or none.
- **A-2** Resolution order for a download: the platform's own source; if that says "use default",
  the default profile; otherwise none.
- **A-3** Existing settings migrate like this: the old global cookie source becomes both the
  YouTube source and the "Other sites" default, because 0.0.x applied it to every link.
- **A-4** The cookie-failure chain stays, per platform: a cookie-shaped failure is retried once
  without cookies; if that fails too, the error appears with the action "Add cookies.txt".
- **A-5** A cookie file is validated when picked and when a job starts: exists, readable,
  non-empty, Netscape format (first non-comment line has at least seven tab-separated fields).
  Invalid files are refused with the reason.
- **A-6** Warnings that do not block: the file has no cookie for the platform's domain ("this
  looks like the wrong file"); the file is older than 30 days ("cookies may have expired —
  export again").
- **A-7** Only the path is stored. The file is never copied into app-data, and no log or history
  entry may contain a cookie value (test: stored text never matches a cookie-header pattern).
- **A-8** Username and password login is not supported and is never passed on a command line. The
  UI guides to cookies.txt instead.
- **A-9** Settings shows a status chip per platform, computed locally only: "No login needed",
  "Browser: Chrome", "cookies.txt — valid" or "check this file (reason)". No network probing.
- **A-10** "How do I get cookies.txt?" opens the matching section of the landing's guide (URL from
  `brand.json`).
- **A-11** Instagram is expected to demand login for most content. The preview and the queue warn
  proactively when a platform has `login_expected` and no source is configured. 🌐

### 6.7 Proxy and network

- **X-1** One global proxy address (empty means direct) and an optional override per platform.
- **X-2** Accepted forms: `http://`, `https://`, `socks5://`, `socks5h://`, each with optional
  `user:password@host:port`. Saved values are validated (scheme, host, port 1–65535).
- **X-3** The proxy applies to previews, downloads and the engine updater. Without a global
  proxy the updater connects directly, as today.
- **X-4** "Test connection" does a bounded check (10 s) through the proxy and reports "Proxy
  works (240 ms)" or the reason it failed.
- **X-5** Credentials in a proxy address are masked everywhere the app shows or stores it
  (`user:•••@host`).
- **X-6** A proxy that cannot be reached produces `proxy_error` with "Check proxy settings", not a
  generic network error.

### 6.8 Errors — classification is business logic

One pure function maps engine output (plus platform and phase) to an error class. The most
specific match wins. The listed phrases are starting points: verify them against real output where
you can and extend the table.

| Class | Typical engine output | What the user reads | Action | Auto-retry |
| --- | --- | --- | --- | --- |
| `disk_full` | "No space left on device", os error 28 | "The disk is full." | Choose another folder | no |
| `permission_denied` | "Permission denied", os error 13, "Access is denied" | "No write permission for the download folder." | Choose another folder | no |
| `path_too_long` | "File name too long", os error 36 | "The file name is too long for this folder." | Shorten the name template | no |
| `proxy_error` | "Cannot connect to proxy", "Tunnel connection failed" | "The proxy isn't reachable." | Check proxy settings | no |
| `auth_required` | "Sign in to confirm you're not a bot", "login required", "Use --cookies", "Private video", "Requested content is not available, rate-limit reached or login required" | "{Platform} needs you to sign in. Add a cookies.txt file." | Add cookies… | no |
| `geo_blocked` | "not available in your country", "not made this video available", HTTP 451 | "This video is blocked in your region." | Set up a proxy | no |
| `drm_protected` | "DRM" | "This video is protected by DRM and can't be downloaded." | — | no |
| `not_found` | "Video unavailable", "has been removed", "does not exist", HTTP 404 | "This video is unavailable. It may have been deleted or made private." | — | no |
| `not_media` | a post with images only, "no video formats" for a carousel | "This post has no downloadable video." | — | no |
| `rate_limited` | HTTP 429, "Too Many Requests" | "{Platform} is limiting requests. Waiting, then retrying." | — | yes |
| `unsupported_url` | "Unsupported URL", "Unable to extract", "No video formats found" | "This link isn't supported yet. Sites change often — update the engine." | Update engine | no |
| `engine_broken` | the preflight failed, the engine did not start | "The download engine is missing or broken." | Open settings | no |
| `network` | "Unable to download webpage", "Connection refused", "timed out", "Name or service not known", "Network is unreachable", HTTP 5xx | "Network problem. Check your connection, proxy or VPN." | Retry | yes |
| `postprocess_failed` | "Conversion failed", "Invalid data found", "does not contain any stream" | "Merging or converting failed." | Retry | once |
| `unknown` | anything else | "Something went wrong." plus the technical details | Retry | no |

- **E-1** Every failure shows: a plain sentence naming the platform when relevant, at most one
  primary action button, and the raw engine output collapsed under "Technical details".
- **E-2** A job stopped by the app (pause, cancel, quit) is never an error.
- **E-3** When the engine is older than 14 days, an `auth_required`, `unsupported_url` or
  `not_found` error also offers "Update engine".
- **E-4** History stores the class, the plain sentence, and at most the last 2,000 characters of
  engine output.
- **E-5** An ambiguous HTTP 403 resolves to `auth_required` for platforms with `login_expected`
  and to `unknown` elsewhere; the rule is explicit and tested.

### 6.9 History

- **H-1** An entry is written when a job completes or fails. Paused and cancelled jobs write
  nothing.
- **H-2** Fields: id, source link, platform, title, channel, thumbnail (cached locally so the tab
  works offline), duration, preset label, selector, container, real quality, file size, status,
  error class and message, start and finish time, file path, batch id.
- **H-3** Capacity: 1,000 entries, oldest removed first, their cached thumbnails removed with
  them.
- **H-4** Each row shows thumbnail, title, platform badge, type and container, quality, size,
  time and status, with its actions on hover and on keyboard focus.
- **H-5** Search matches title, channel and link, case-insensitive, as you type. Filters by
  platform, status (completed, failed) and type (audio, video), combinable; active filters are
  removable chips. Sort: newest (default), oldest, largest, alphabetical.
- **H-6** Missing files: one batched request checks existence for all visible entries, refreshed
  when the tab activates and after any file action. A missing file is dimmed, marked "File
  missing", and gets **Re-download**. A failed entry shows its message and gets **Retry**.
- **H-7** Actions: Open, Show in folder, Copy link, Copy file path, Re-download (missing or
  failed), Download again (completed: same settings, new file under N-4), Remove from history,
  Delete file and remove.
- **H-8** Deleting a file moves it to the system trash where the platform has one; permanent
  deletion only after an explicit second confirmation naming the file. Every removal asks first.
- **H-9** Bulk: select many, remove selected; "Remove all failed"; "Clear history" (records only —
  files are never deleted by it).
- **H-10** Entries from 0.0.x, which lack the new fields, render with sensible defaults; platform
  is inferred from the link.
- **H-11** The list is paginated (50 per page, "Show more") so 1,000 entries stay fast.
- **H-12** History stays on this machine. No sync, no statistics.

### 6.10 Settings

- **S-1** Settings carry `schemaVersion`. Every load passes through a migration function; the
  format without a version (0.0.x) migrates to the current one. Unknown keys are preserved.
  Invalid values fall back to defaults and produce one non-blocking notice.
- **S-2** Changes apply immediately (pickers included); every save is atomic, as today. Each
  section has "Reset to defaults", with a confirmation.
- **S-3** Sections: Downloads (folder, template, subfolders), Output (presets and defaults),
  Authorization, Network, Interface (theme: system, light, dark), Engine, Advanced.

| Setting | Default |
| --- | --- |
| Download folder | the system Downloads folder |
| Filename template / subfolders | `{title}` / on |
| Preset / resolution | remembers the last used; first run Video · Universal MP4 at 1080p |
| Parallel downloads / per platform | 2 / 1 |
| Automatic retries / stall timeout | 2 / 180 s |
| Keep partial files on cancel | off |
| Embed metadata / chapters / cover | on / on / off |
| Proxy | empty |
| Theme | system (an existing user's choice is kept) |

- **S-4** All defaults live in one place and are covered by a test that asserts the table above.
- **S-5** All user-visible text lives in one strings module; no prose is hard-coded in components.
  The interface is English in this release.

### 6.11 Local file actions

- **L-1** Open starts the file with the system's default handler. If none is registered, say so
  and offer Show in folder.
- **L-2** Show in folder opens the file manager with the file selected where the system supports
  it (Explorer, Finder, D-Bus file-manager interface on Linux); otherwise it opens the parent
  folder.
- **L-3** Copy file path puts the full path on the clipboard.
- **L-4** All three are `#[tauri::command(async)]` and never block the UI.
- **L-5** Paths are built with the platform's own separators everywhere; no hand-made joins.

### 6.12 Engine and diagnostics

- **G-1** Keep everything that exists: the preflight health check, the resolution chain, the
  sibling rule from `AGENTS.md` rule 11, the verified atomic nightly update, the TLS feature rule.
- **G-2** Settings shows a component table: yt-dlp, ffmpeg, ffprobe, deno — version, where it
  comes from (bundled, app-data, manual, PATH), OK or missing.
- **G-3** Show the engine's age in days next to its version. Updating stays a manual button.
- **G-4** The regression tests for "an updated engine keeps the bundled tools" stay green.
- **G-5** "Export diagnostics…" (optional, after the release if time is short): writes a text
  file the user chooses with app and component versions, OS, settings with proxy credentials
  masked, the last 50 log lines and the last 10 failures.

### 6.13 Privacy and security

- **V-1** No telemetry, no accounts. The app makes network requests only for what the user starts:
  previews, downloads, engine update, and thumbnails for previews.
- **V-2** Replace `csp: null` with a real policy. Remote thumbnails load through one allowlisted
  mechanism (a custom protocol or a Rust command with a host allowlist) — no arbitrary remote
  scripts, no unrestricted `connect-src`.
- **V-3** The engine is spawned with an argument list, never through a shell; the link is passed
  after `--`, as today.
- **V-4** No DRM circumvention, ever. DRM-protected content is reported, not worked around.

### 6.14 Interface

- **U-1** Three tabs — Download, History, Settings — all stay mounted (the existing convention),
  plus an About box. Top bar: mark, name, theme toggle.
- **U-2** Download tab, top to bottom: large link field with a paste button; preview card with the
  format controls on its right; the primary button "Add to queue"; the queue list; the live engine
  log for the selected job, collapsible. An empty state explains the three steps.
- **U-3** A design system in CSS variables: colour, spacing, radius, type scale, elevation. The
  components used are consistent across tabs: buttons, segmented control, select, text field, chip,
  card, progress bar, banner with action, confirm dialog, tooltip, toast, skeleton.
- **U-4** Dark and light themes, both with text contrast of at least 4.5:1. Enforced by a test
  that computes the contrast of the token pairs.
- **U-5** Motion: one-shot transitions of 150–200 ms only; `prefers-reduced-motion` is respected;
  no animated blur, no `backdrop-filter`, no perpetual animation except the spinner and the
  indeterminate bar. Enforced by a test that reads the stylesheet.
- **U-6** Keyboard: Ctrl/Cmd+V anywhere in the Download tab (outside a text field) pastes into the
  link field and previews; Enter adds; Esc cancels a preview; Ctrl/Cmd+1/2/3 switch tabs; Space on
  a focused queue row pauses or resumes. Every icon button has an accessible label and a tooltip.
- **U-7** Performance: no synchronous Tauri command does I/O or starts a process (enforced by a
  test over the command definitions); first paint never waits for the preflight; progress
  coalescing stays; with three active downloads a row updates at most ten times a second.
- **U-8** About box: name, version, "Powered by yt-dlp <version>, FFmpeg, deno", links to the
  website, the issue tracker, releases and the third-party licences, and the disclaimer.
- **U-9** PRs that change the interface attach a screenshot of the result, in both themes.

---

## 7. Landing site (second repository)

### 7.1 Form

- **W-1** Static output only: no server, no account, no cookies, no analytics, no trackers. System
  fonts. Images in modern formats with sensible sizes. Works from 360 px to wide screens. Dark and
  light follow the system.
- **W-2** Stack is the agent's choice (a static site generator with no client framework is the
  natural fit). The only JavaScript on the home page is a tiny script that detects the visitor's
  system and picks the primary download button. No calls to any API at runtime.

### 7.2 Pages and content

- **W-3** Home, one page with anchored sections:
  - Hero: mark, name, tagline, the system-detected **Download** button, a link to all downloads,
    and real screenshots of the app.
  - Downloads: a table per system — file, size, requirements, how to install, checksum, and a
    mirror link when one exists. Install notes are explicit: Linux (AppImage `chmod +x`, `.deb`
    via apt), Windows (SmartScreen: "More info → Run anyway"), macOS (right-click → Open, and the
    `xattr -cr` command).
  - Features and platforms, each with a screenshot.
  - How to get cookies (short) with a link to the guide.
  - FAQ, in plain language: is it free; why Instagram asks for cookies; does it remove DRM or
    paywalls (no); is anything collected (no).
  - Changelog: the last five releases, their highlights from the manifest.
  - Footer: MIT licence, source, issue tracker, third-party licences, the disclaimer, link to the
    site's own source.
- **W-4** A cookies guide page, one section per platform: how to export cookies.txt in Chrome,
  Firefox and Edge; a note on Incognito profiles; why a running Chrome on Windows can fail. Each
  section has a stable anchor — the app links to them.
- **W-5** A licences page: the app's MIT licence, the third-party notices including the GPL-3.0
  source-availability note for the bundled FFmpeg.
- **W-6** Every version number, file name, size, checksum and date comes from the manifest. None is
  typed into a page.
- **W-7** The manifest is read at build time. A committed fallback copy (`data/releases.fallback.json`)
  is used when it cannot be fetched, so a deploy never breaks; the build then prints a warning.
  Before the first release that publishes a manifest, the build derives the page from the
  repository's releases through the GitHub API at build time. The site never shows a download
  link that has not been checked to answer.

### 7.3 CI/CD (its own workflows)

- **W-8** On every pull request and push to `main`: format and lint, typecheck, build, internal
  link check, HTML validation, an axe accessibility check with zero critical or serious
  violations per page, unit tests for the manifest loader (parsing, per-system asset choice,
  fallback), and a Lighthouse run on the home page — Accessibility, Best practices and SEO above
  their thresholds block; Performance is reported but does not block.
- **W-9** Deploy on push to `main`, on `workflow_dispatch`, on an hourly schedule (to pick up a
  new app release without any token) and on `repository_dispatch`: build → deploy to GitHub Pages
  → if the mirror secrets exist, sync to the bucket with correct headers (HTML `no-cache`, hashed
  assets immutable) → purge the CDN.
- **W-10** After every deploy the workflow fetches the live Pages URL and fails if it is not 200,
  if the current version string is missing, or if a download link does not answer.
- **W-11** The README documents every secret the deploy can use, and where to get it.
- **W-12** The repository has a description, topics, and Pages enabled with "GitHub Actions" as
  the source.

---

## 8. App CI/CD, mirror and release

### 8.1 What stays

Every hard rule in `AGENTS.md`: three pipelines are the gate, no binary without a checksum, the
sibling rule, tests pass on Windows and macOS, LF line endings, `cargo fmt` is not a gate, the
read-your-run rule.

### 8.2 CI hygiene (first PR — it pays for the rest of the run)

- **C-1** Add a `concurrency` group per branch with `cancel-in-progress` for branches, so a
  superseded push frees its runners. Tag runs and `main` pushes are never cancelled.
- **C-2** One run per push. The `pull_request` trigger duplicates every branch push today; drop it
  or restrict it, and confirm that PR heads still get their checks from the push run.
- **C-3** macOS runner scarcity gets a policy: a cancelled-for-capacity macOS job is re-queued
  automatically (a small `workflow_run` workflow that re-runs failed jobs while the attempt count
  is below 3), and at development time with `gh run rerun <id> --failed`. A capacity cancellation
  is never "fixed" by changing code.
- **C-4** New gates, each landing in the PR that makes it true: `scripts/check-brand.sh` (B-12)
  with PR 2; the async-command test (U-7) and the real CSP (V-2) with PR 5 — the first PR that
  adds commands and loads remote thumbnails; the lint that no prose lives outside the strings
  module (S-5) with PR 6; the stylesheet and contrast tests (U-4, U-5) with PR 10.

### 8.3 Release job additions

- **C-5** `scripts/ci-release.sh` takes the title and the product name from `brand.json`; artifact
  patterns follow the new `productName`.
- **C-6** After the release is published, the job builds the manifest (§4 R-6) from the verified
  artifacts and pushes it to the `releases` branch. Idempotent, like everything else in the script.
- **C-7** An optional mirror job (§8.6) and an optional one-line notification to the landing
  repository (secret `LANDING_DISPATCH_TOKEN`; without it the landing's hourly schedule does the
  same job) run after the manifest is published. Both skip cleanly, with a clear line in the log,
  when their secrets are absent.

### 8.4 Licensing and documentation

- **D-1** `THIRD-PARTY-LICENSES.md` gains the new name, the platform badge icons with their
  licences, and any new dependency. The MIT licence keeps its year and holder up to date.
- **D-2** README: the new name, screenshots, an install table per system, the platform table, how
  to build from source on each system, links to the site for guides.
- **D-3** `AGENTS.md` and `CONTEXT.md` reflect two repositories, the manifest contract, the new
  rules and the full work log.

### 8.5 Releasing v0.1.0

- **C-8** Set the version to `0.1.0` in `package.json`, `src-tauri/tauri.conf.json`,
  `src-tauri/Cargo.toml` and both lockfiles. Remove `.github/release-notes/v0.0.2.md` and its
  screenshots; nothing of 0.0.2 is referenced any more except as history.
- **C-9** Write `.github/release-notes/v0.1.0.md` with the `<!-- pipelines -->` line: what it is,
  the download table with install notes for each system, screenshots in
  `.github/release-notes/v0.1.0/`, what is new compared with 0.0.1 (everything prepared for 0.0.2
  included), known limitations (unsigned builds, SmartScreen, Gatekeeper), licensing, the
  "if you installed yt-ui 0.0.1" note (remove the old package; settings are imported).
- **C-10** Tag only when `main` is green on the exact commit to be tagged, with a **completed**
  macOS job on that commit — not queued, not cancelled. After pushing the annotated tag, watch the
  release run and re-run a capacity-cancelled macOS job until the release publishes.
- **C-11** The release contains: AppImage, `.deb`, `-setup.exe`, `.dmg`, `SHA256SUMS`, the
  screenshots, and the manifest. Marked as the latest release.
- **C-12** Verify after publishing: every asset answers and is non-empty; download all four and
  check them against `SHA256SUMS` (if bandwidth does not allow, at least the `.deb`, and say so
  in the report). Fetch `latest.json` and confirm it lists all four with the right hashes.
- **C-13** Repo description, homepage (the landing URL) and topics are set. The `v0.0.1` release
  gets one line: superseded by `<NAME>` v0.1.0.
- **C-14** The live landing shows v0.1.0 with working download links.

### 8.6 Download mirror (Selectel, or any S3-compatible storage)

- **S3-1** Generic: an S3 endpoint, a bucket and two keys. Selectel facts checked today: endpoints
  look like `https://s3.ru-1.storage.selcloud.ru` (the pool is part of the host), the older
  `…storage.ru.selectel.ru` endpoints stop working on 2027-10-05, a public bucket can serve a
  static site, and its CDN cache is purged from the control panel or the API. Re-read the current
  documentation before implementing.
- **S3-2** Secrets (same names in both repos): `MIRROR_S3_ENDPOINT`, `MIRROR_S3_BUCKET`,
  `MIRROR_S3_ACCESS_KEY_ID`, `MIRROR_S3_SECRET_ACCESS_KEY`, `MIRROR_PUBLIC_BASE_URL`, and optional
  `MIRROR_CDN_AUTH_JSON` for the purge.
- **S3-3** The upload step copies every release artifact to `releases/<tag>/` and the manifest to
  the bucket root; the site deploy syncs the built site to the same or another bucket. Provider
  specifics live in one script each (`scripts/mirror-upload.sh`, `scripts/mirror-purge.sh`).
- **S3-4** A mirror link enters the manifest only after the public URL has been checked to answer.
- **S3-5** Without secrets nothing runs and nothing fails. With no account available to the agent,
  the logic is verified by unit tests against a stubbed uploader (the repo has done this before
  with a stubbed `gh`), and the report says "stub-verified", not "works".
- **S3-6** The README of each repo explains in five lines how the owner switches the mirror on.

---

## 9. Delivery plan

Linear unless noted. Work on the next PR while the previous one's run is in flight (stacked
branches are fine), but **merge strictly in order and only on green**. Every push costs a macOS
job that takes 25–30 minutes on a scarce runner, so push once or twice per PR, not ten times.

| # | Branch and PR | Content | Done when |
| --- | --- | --- | --- |
| 1 | `ci/hygiene` | C-1, C-2; the C-3 policy written down, and the automatic re-queue workflow as far as it can be verified | merged; one run per push observed |
| 2 | `chore/brand` | §5 entirely: B-1…B-16, `check-brand.sh` in CI, PLAN v2 (§10), the rename of the repository | merged; a local run of the gate is pasted in the PR — failing on a deliberate mismatch, passing on the real tree; migration tested |
| 3 | `feat/platforms` | P-1…P-7; settings schema v2 and migration (S-1…S-5); Settings reorganised into sections | merged; classification, link normalisation and migration tested |
| 4 | `feat/auth-network` | A-1…A-11, X-1…X-6, the error classifier and E-1…E-5, the per-platform banner; `docs/platforms.md` begun (P-8) | merged; cookie, proxy and error tables tested |
| 5 | `feat/formats` | the metadata command (M-2), F-1…F-9, N-1…N-7, the Downloads and Output settings sections, the async-command test (U-7), the real CSP (V-2) | merged; preset, template, collision and space-check tests |
| 6 | `feat/download-ui` | preview card and format controls (M-1, M-3…M-9), the strings module and its lint (S-5), the Download tab layout (U-2) | merged; screenshots attached |
| 7 | `feat/queue` | the queue engine: states, scheduler, persistence, recovery, retries (Q-1…Q-13) | merged; state-machine tests |
| 8 | `feat/queue-ui` | queue list and rows (Q-14), the restart banner and the quit confirmation (the UI side of Q-10, Q-11), keyboard (U-6) | merged; screenshots attached |
| 9 | `feat/history` | H-1…H-12, L-1…L-5 | merged; screenshots attached |
| 10 | `feat/ui-polish` | design system, About (U-1, U-3…U-5, U-8) | merged; new gates green |
| 11 | `ci/release` | C-5…C-7, S3-1…S3-6 | merged; the manifest script is tested against fixture artifacts in CI, and the mirror against a stub — the real publish runs only on a tag |
| 12 | `chore/release-v0.1.0` | C-8, C-9, D-1, D-2 | merged; notes and screenshots in place |
| L1 | landing `feat/scaffold` | W-1, W-2, W-8 | own CI green on its own PR |
| L2 | landing `feat/content` | W-3…W-7 | PR with screenshots; link check green |
| L3 | landing `feat/deploy` | W-9…W-12 | Pages live; post-deploy check green |
| — | Release | C-10…C-14 | the release and the live site verified |

The landing track (L1–L3) is independent and may run in parallel with PRs 3–11.

Each PR: tests written first and seen failing where practical; all pipelines green on its own
head; a description that lists the rule IDs it advances, the test evidence and the CI link;
merged by fast-forward; a `CONTEXT.md` entry.

**If the budget or the clock runs short**, finish the PR in hand to a coherent state, then stop in
this order of sacrifice, and never tag unless every release-blocking item is done: UI polish (10)
→ mirror extras (S3-3 purge, S3-6) → diagnostics export (G-5) → landing extras (changelog,
Lighthouse). Core downloads (3–6), the queue (7–8, at least pause, cancel, retry and resume),
history actions (9), release integrity (11, 12) and a live landing with correct download links are
never sacrificed.

---

## 10. Decisions in PLAN.md that this release supersedes

`PLAN.md` still locks the v1 scope. `AGENTS.md` rule 8 says not to re-litigate those without
proposing it first. This assignment **is** the proposal, made by the owner's request of
2026-12-11. Do it in this order:

1. Open a GitHub issue in the app repo titled "PLAN v2 — supersede the v1 locks for v0.1.0"
   containing the table below.
2. Add a "Decision log" section to `PLAN.md` that cites the issue and the date, mark the old
   rows as superseded, and write the v0.1.0 scope.

| v1 lock | v0.1.0 | Reason |
| --- | --- | --- |
| Linux and Windows only | Linux, Windows and macOS | already built and green |
| One download at a time | A queue: 2 parallel, 1 per platform | many links, many platforms |
| No cancel | Pause, resume, cancel, retry | a stuck download must not mean quitting |
| Video capped at 1080p, no quality choice | Presets and resolution choice up to 4320p | "output format setup" |
| mp3 or video toggle | Six output presets plus custom | same |
| One global cookie source, Chrome first | A source per platform, same failure chain | Instagram and VK need their own login |
| No playlists | Playlists as batches of jobs | requested |
| History is a passive list of 200 | Searchable history of 1,000 with actions | requested |
| Fixed `{title}` name | Configurable template and subfolders | requested |
| YouTube only | Four first-class platforms plus everything else | requested |

Unchanged: Tauri v2 with React; the bundled engine with the nightly override; updating the engine
is a manual button; no phone-home; MIT for the app's code.

---

## 11. Out of scope — open an issue for each, build none of them

Clipboard watcher · SponsorBlock · subtitles · live streams · image-only posts · anything around
DRM · username/password login · silent self-updates of the app · code signing and notarization
(the hooks exist; certificates do not) · cloud sync · mobile · browser extension · a translated
interface (the strings module is the only preparation) · bandwidth limits · a "Check for updates"
button (optional: may be added after the release if time allows — it reads the manifest and opens
the landing; it never runs by itself).

One issue is not a feature: the macOS FFmpeg source stops publishing Intel builds in January 2027
(`AGENTS.md`). Open it so it is not forgotten.

---

## 12. Context and token discipline

The run may be paid from a giveaway pool that expires at **04:00 MSK on Monday 2026-12-14**.
Treat context as a budgeted resource.

- Locate with `rg -n`, then read the region you need. Never read a whole lockfile, `Cargo.lock`,
  `package-lock.json` or the engine directory.
- Quote only the keys you change in manifests.
- Batch the edits to one file into one write.
- §1 is final. Re-verifying it spends tokens for nothing.
- No speculative refactors. A module outside the feature being built stays as it is.
- Validate macOS and release logic on Linux first, with stubs, as `AGENTS.md` already advises.
- Drop what the previous PR needed before starting the next; re-read only what the next one
  touches.
- After each merge, write the log entry while the details are fresh — it is your own recovery
  point after a context reset.

---

## 13. Definition of done

### 13.1 Anti-abandonment

Partial completion is not completion. These are the failure modes this section exists to prevent;
none of them counts as done:

- a pushed PR whose run was never watched to the end;
- "the workflow parses" offered as proof that a pipeline works;
- a tag pushed while the macOS job is queued or cancelled;
- a pipeline or a test removed or weakened to get a green run;
- "the mirror works" when it was only tested with a stub;
- "the landing is live" without having fetched the live URL;
- a half-finished feature merged to `main`;
- "should work — I did not get to verify it" in the report.

If the run cannot be finished, leave the tree coherent, do not tag, and report the partial state
exactly as §14.3 asks.

### 13.2 Release-blocking — all true before the tag is pushed

- [ ] PRs 1–9, 11 and 12 of §9 exist, are green on their own heads and are merged; PR 10 is
      merged, or was sacrificed under §9 and an issue is open for what is missing.
- [ ] The brand rules B-1…B-16 hold; `check-brand.sh` runs in CI.
- [ ] Every rule of §6 is implemented and tested; 🌐 rules are recorded in `docs/verification.md`
      with anything that could not be verified named as such. Rules left undone by a sacrificed
      PR 10 are named in the report and in an issue.
- [ ] The three pipelines are green and **completed** on the tagged commit, and the release run
      published C-11's asset list.
- [ ] C-12…C-14 are verified and the evidence is in the report.
- [ ] The landing is live at its Pages URL with correct download links, install notes per system,
      the cookies guide and the licences page; its CI is green on its own PRs.
- [ ] `PLAN.md` v2, the Decision log, `docs/brand.md`, `docs/platforms.md`,
      `docs/verification.md`, README, `AGENTS.md`, `CONTEXT.md` are updated.
- [ ] Every item of §11 has an issue.
- [ ] One final report per §14.

### 13.3 In scope, allowed to follow the tag

The mirror upload and purge wired and stub-verified (real activation needs the owner's account);
the automatic macOS re-queue; the diagnostics export; the "Check for updates" button; Lighthouse
thresholds on the landing. Anything not done from this list is in the report and in an issue.

---

## 14. The one report

Exactly one report reaches the owner. No questions, no offers, no "shall I…". There are three
valid shapes; any other message during the run is a contract violation.

### 14.1 Done

- URLs of every merged PR, the release, the landing, and the three pipelines on the tagged commit.
- What was verified and how — one line each; "stub-verified" and "not verifiable from this
  network" said plainly where they apply.
- Decisions made on the owner's behalf (name, defaults, anything deviating from this document).
- What only the owner can do next: add the mirror secrets, certificates, a domain.
- Test counts before and after.

### 14.2 Stopped at pre-flight

The table of §3 with pass or fail and the failing output; the one thing to fix; the statement that
no branch, commit, tag or release was touched.

### 14.3 Partial

What merged, with URLs; which pipelines are green and which are not, with links and reasons; an
explicit "v0.1.0 **not** tagged"; which rules of §6 are untested or unbuilt; where the tree stands.

---

## 15. Master checklist

Done means every line is checked. In the report, list any unchecked ID by name.

- [ ] **Pre-flight** — all hard checks pass and are logged (§3)
- [ ] **Repos** — two repositories, one contract: R-1…R-6 (§4)
- [ ] **Brand** — B-1…B-16 (§5): name chosen with evidence, assets, single source of truth, CI gate, rename complete, data imported from yt-ui
- [ ] **Platforms** — P-1…P-8 (§6.1): four first-class platforms, everything else still works, matrix recorded
- [ ] **Preview** — M-1…M-9 (§6.2)
- [ ] **Formats** — F-1…F-9 (§6.3): six presets, resolution choice, no silent re-encoding, MKV fallback
- [ ] **Files** — N-1…N-7 (§6.4): template, subfolders, safe names, no silent overwrite or skip, folder and space checks
- [ ] **Queue** — Q-1…Q-14 (§6.5): batches, per-platform limit, pause, resume, cancel, retry, restart recovery
- [ ] **Authorization** — A-1…A-11 (§6.6): a source per platform, validation, nothing stored but the path
- [ ] **Proxy** — X-1…X-6 (§6.7)
- [ ] **Errors** — E-1…E-5 and the table of §6.8: a class, a sentence and an action for every failure
- [ ] **History** — H-1…H-12 (§6.9): search, filters, missing files, re-download, safe deletion
- [ ] **Settings** — S-1…S-5 (§6.10): schema version, migration, defaults table tested
- [ ] **File actions** — L-1…L-5 (§6.11)
- [ ] **Engine** — G-1…G-4 (§6.12)
- [ ] **Privacy** — V-1…V-4 (§6.13): no telemetry, a real CSP
- [ ] **Interface** — U-1…U-9 (§6.14): fast, keyboard-friendly, both themes, gates in CI
- [ ] **Landing** — W-1…W-12 (§7): live, fast, accessible, own CI, manifest-driven
- [ ] **CI/CD** — C-1, C-2, C-4…C-7 (§8.2, §8.3); the automatic part of C-3 may follow the tag
- [ ] **Mirror** — S3-1…S3-6 (§8.6): wired, secret-driven, stub-verified, documented
- [ ] **Release** — C-8…C-14 (§8.5): v0.1.0 with four verified installers, checksums and manifest
- [ ] **Docs** — D-1…D-3 (§8.4), PLAN v2 with its Decision log (§10)
- [ ] **Backlog** — one issue per item of §11
- [ ] **Report** — exactly one, in the shape §14 requires

---

## Appendix — where the earlier stories live now

| Earlier story | Now in |
| --- | --- |
| Instant link preview | §6.2 |
| Format and quality presets | §6.3 |
| Live queue with pause, cancel, retry | §6.5 |
| Update engine must not break downloads | fixed on `main` (`17532e9`); protected by G-4 |
| Per-platform cookie setup | §6.6 |
| Clear authorization errors | §6.6, §6.8 |
| Proxy configuration | §6.7 |
| Download folder and filename template | §6.4, §6.10 |
| Open file and show in folder | §6.11 |
| Searchable history | §6.9 |
| Missing-file detection and re-download | §6.9 |
| Fast, keyboard-friendly interface | §6.14 |
| Cross-platform paths and dialogs | §6.4, §6.11, the pipelines |
| Dependency diagnostics | §6.12 |
| Three pipelines green | §8 |
| Correct GPL version | done on `main`; kept by D-1 |
| Verifiable binaries | done on `main`; kept by §8.1 |
| Install instructions per system | §7, C-9 |
| Branding and name (new) | §5 |
| Separate landing repository and CI/CD (new) | §4, §7 |
| Storage mirror (new) | §8.6 |
