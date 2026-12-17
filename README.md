# Winch

<div align="center">

<img src="brand/logo.svg" width="110" alt="The Winch logo" />

## 🪝 Pull videos in. Keep them.

**A small, friendly downloader for the internet's best stuff.** Paste a link
— YouTube, Instagram, VK, Rutube or almost anywhere else — pick mp3 or video,
press the big orange button, done. ✨

### 1️⃣ paste a link &nbsp;→&nbsp; 2️⃣ pick a format &nbsp;→&nbsp; 3️⃣ get the file 🎉

[![Latest release](https://img.shields.io/github/v/release/auxfix/winch?label=release)](https://github.com/auxfix/winch/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/auxfix/winch/ci.yml?branch=main&label=CI)](https://github.com/auxfix/winch/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/licence-MIT-green.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platform-Linux%20%C2%B7%20Windows%20%C2%B7%20macOS-blue)

| Download | History | Settings |
| :---: | :---: | :---: |
| ![The Download tab](.github/release-notes/v0.1.4/download.png) | ![The History tab](.github/release-notes/v0.1.4/history.png) | ![The Settings tab](.github/release-notes/v0.1.4/settings.png) |

**[Download the latest release](https://github.com/auxfix/winch/releases/latest)**
· [Project site](https://auxfix.github.io/winch-site/) · [Report a bug](https://github.com/auxfix/winch/issues)

</div>

> 🎁 **Zero setup.** Every installer carries the whole toolkit inside —
> yt-dlp, ffmpeg, ffprobe, deno — so there is nothing else to install:
> download, install, paste a link. It just works. 🚀

| 🧪 464 tests green | 🌍 4 platforms + friends | 📦 3 installers | 🎚️ 6 presets | 🧩 563 crates, licence-checked |
| :---: | :---: | :---: | :---: | :---: |
| every push, all 3 OSes | YouTube · Instagram · VK · Rutube + the long tail | AppImage · .deb · exe · DMG | pick one, forget codecs | re-read from crates.io |

## About Winch

Winch is a desktop application that provides support for downloading media
content from popular video platforms and social networks. Paste a link, choose
audio or video, and save the file to a folder on your computer.

The app is fully client-side: it runs on your machine and has no server side.
Winch uses the open-source yt-dlp engine and bundled media tools to process
links locally, shows a preview before downloading, and keeps a queue and
history on your device.

Winch is intended for personal, non-commercial use. It is available for Linux,
Windows and macOS.

## ✨ What it does

- 👀 **Look before you leap.** Paste a link and Winch shows what's behind it —
  title, channel, duration, a thumbnail — before anything lands on your disk.
  A playlist? It comes up as a checklist: pick the episodes you want.
- 🧲 **A queue that remembers.** Line up as many links as you like; they
  download one after another. Pause, resume, cancel, retry. Close the app
  mid-download and Winch picks the job up next launch — and asks before it
  quits with work still in the queue.
- 🌍 **Recognises four platforms by name.** YouTube, Instagram, VK and Rutube each
  get their own sign-in handling and their own plain-language error messages.
  Every other site yt-dlp supports works too.
- 🎚️ **Six presets, no settings anxiety.** Audio · MP3, Audio · M4A, Audio ·
  original, Video · Universal MP4, Video · Best quality (capped at 1080p) and
  Custom — pick one and forget about codecs.
- 🗃️ **Files that behave.** Name them your way (`{title}`, `{channel}`,
  `{quality}`, …); names stay safe on all three systems, never overwrite each
  other, and a free-space check runs before every download.
- 📚 **A history you can actually use.** Search, filter and sort everything
  you've downloaded; open a file, show it in its folder, copy the link,
  download it again or send it to the trash.
- 🔑 **Sign-in help, not sign-in tricks.** Cookies come from your own browser
  or a `cookies.txt` file — per platform if you like — and Winch warns you up
  front when a video needs a login. It's a yt-dlp front-end: the session
  cookies are yours, and nothing is signed in on your behalf.
- 🛡️ **A proxy, if you need one.** One for everything or a per-platform
  override; passwords are masked wherever they'd be shown.
- 💬 **Errors in plain language.** Every failure becomes one sentence and one
  suggested action — and a retry button only where retrying can actually
  help. The live engine log stays one click away.
- 🩺 **A launch check.** Missing engine parts are listed with fix hints
  before you wonder why nothing downloads.
- ⬆️ **Fresh engine on demand.** *Update engine* pulls the newest yt-dlp
  nightly; the bundled ffmpeg/ffprobe/deno stay put.
- 🌐 **English or Russian.** Pick the language in Settings or let Winch
  follow your system locale; the whole interface switches instantly.
- 🪟 **An About box and a manual update check.** *About Winch* shows the
  app and bundled engine versions; *Check for updates* asks the release
  manifest only when you press it and opens the download page if a newer
  version exists.
- 📋 **Clipboard watcher, off by default.** Turn it on in Settings and a
  copied link offers a quick preview — nothing downloads by itself.
- ⌨️ **Keyboard-first, dark and light**: `Ctrl/Cmd+V` pastes a link,
  `Enter` adds it, `Ctrl/Cmd+1/2/3` switch tabs, `Space` pauses or resumes
  the focused job.
- 🕵️ **No spying.** No accounts, no ads, no analytics, no home calls — the
  only network traffic is your downloads and the thumbnails you look at.
  Your links and your history never leave your machine.

## 🌍 Platforms

| Platform | Recognised from | Sign-in | What was verified |
| --- | --- | --- | --- |
| YouTube | `youtube.com`, `youtu.be`, `youtube-nocookie.com` | optional: browser cookies or `cookies.txt` | anonymous video, audio-only, best quality and playlists — yes; login-only videos — covered by tests with recorded engine output, not by a live run |
| Instagram | `instagram.com` | a login is usually required: browser cookies or `cookies.txt` | the login wall itself — yes; a public Reel downloaded anonymously — yes (live, 2026-12-16); a download with cookies — covered by tests with recorded engine output, not by a live run |
| VK | `vk.com`, `vk.ru`, `vkvideo.ru` | optional | the real failure shapes (restricted, deleted) — yes; an anonymous download — not verifiable from the build network |
| Rutube | `rutube.ru` | optional | an anonymous video and the "video missing" failure — yes; playlists and format variants ride the generic path |
| Any other site | everything yt-dlp supports | per site | whatever yt-dlp can do with the link |

The evidence behind every row is in
[`docs/platforms.md`](docs/platforms.md). Guides (the cookie guide, for
example), the licence overview and the
[legal page](https://auxfix.github.io/winch-site/legal/) live on the
[project site](https://auxfix.github.io/winch-site/).

## 📦 Install

🎯 Grab the file for your system from the
[latest release](https://github.com/auxfix/winch/releases/latest) —
the newest one, top of the page:

| System | File | Good to know |
| --- | --- | --- |
| 🐧 Linux (x86_64) | `Winch_<version>_amd64.AppImage` or `.deb` | AppImage: `chmod +x` it and run; needs WebKitGTK 4.1, which current desktop distros ship. `.deb`: `sudo apt install ./Winch_<version>_amd64.deb`. |
| 🪟 Windows 10/11 (x64) | `Winch_<version>_x64-setup.exe` | Installs per user, no admin rights needed. Needs the Microsoft Edge WebView2 Runtime, which the installer downloads if the machine lacks it. |
| 🍎 macOS 12+ | `Winch_<version>_universal.dmg` | One DMG for Apple Silicon **and** Intel: open it and drag **Winch** to **Applications**. |

Every release also carries a `SHA256SUMS` file (`sha256sum -c SHA256SUMS` on
Linux, `shasum -a 256 -c SHA256SUMS` on macOS).

The builds are **not code-signed** yet (no certificates), so each OS shows
its own one-time warning for an unknown publisher:

- 🪟 **Windows** — SmartScreen: "Windows protected your PC" → **More info** →
  **Run anyway**.
- 🍎 **macOS** — Gatekeeper: "Apple could not verify Winch is free of
  malware" → open **System Settings → Privacy & Security**, scroll to the
  security section, click **Open anyway** and confirm once. (Or strip the
  quarantine flag in Terminal: `xattr -cr /Applications/Winch.app`.)
- 🐧 **Linux** — no warning.

Signing is wired up in CI and switches on automatically once signing
certificates are added to the repository secrets.

## ⚖️ Legal information

> **Purpose and responsibility.** Winch is intended for personal,
> non-commercial use only. You are responsible for how you use the app and
> for complying with copyright law and the rules of the platforms you
> download from. The developer does not control, host, review or store the
> content you download, and does not operate any server that receives your
> links or files. Download only content you have the right to use, and
> respect the terms of service of each platform. The app is provided as is,
> without warranties or guarantees regarding downloaded material.

**No server side, no logs.** Winch is a fully client-side application: all
operations are performed locally on your device. It has no server side, does
not collect usage data or personal information, and does not keep logs of your
downloads or links. Your files and history stay on your computer.

**Platform terms and copyright.** Downloading content may conflict with the
terms of use of some platforms. You are responsible for checking and following
each platform's user agreement, as well as applicable copyright law. Use Winch
only for content you are allowed to download and do not redistribute material
you do not own.

### FAQ

**What is the application for?**
Winch is for personal, non-commercial use: it helps you save media content
from supported platforms to your own computer.

**Does the application store downloaded files or logs?**
No. Winch is a fully client-side application: everything is processed locally
on your device, it has no server, and it does not collect or store your
downloaded files or logs remotely.

**What should I do if content is protected by copyright?**
Do not distribute it and do not use it for commercial purposes. Keep it for
personal use only and follow the platform's terms and copyright law.

### Dependency licenses

The Winch source code is open on GitHub at
[auxfix/winch](https://github.com/auxfix/winch) under the MIT licence. Every
component the app uses keeps its own licence:

| Library / component | Repository link | License type | License requirements |
| --- | --- | --- | --- |
| Winch | [auxfix/winch](https://github.com/auxfix/winch) | MIT | Include the MIT copyright and permission notice in copies or substantial portions of the software. |
| yt-dlp | [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) | Unlicense | Public domain dedication; no attribution required. |
| FFmpeg / ffprobe | [FFmpeg/FFmpeg](https://github.com/FFmpeg/FFmpeg) | GPL-3.0-or-later | Bundled builds use `--enable-gpl --enable-version3`; if you redistribute the binaries, provide the corresponding source (FFmpeg source at the build revision and the build scripts listed in `THIRD-PARTY-LICENSES.md`) under GPL-3.0-or-later. The complete corresponding source is available from the FFmpeg git repository and the build repositories, and on request under the written offer in [`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md#ffmpeg-source-availability-gpl-compliance). |
| deno | [denoland/deno](https://github.com/denoland/deno) | MIT | Include the MIT copyright and permission notice; full text in [`licenses/deno-MIT.txt`](licenses/deno-MIT.txt). |

The full inventory — bundled binaries, the Rust crate tree and frontend
packages — lives in [`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md).
Platform names in this README are used only in a technical context (which
links the app can process); see [`LEGAL.md`](LEGAL.md) for the complete legal
reference, the complaint-response template and the publication checklist.
Changes to legal texts are recorded in
[`LEGAL_CHANGELOG.md`](LEGAL_CHANGELOG.md). The landing site has a separate
legal page in English and Russian:
[winch-site/legal](https://auxfix.github.io/winch-site/legal/) ·
[winch-site/ru/legal](https://auxfix.github.io/winch-site/ru/legal/).

## 🔧 For developers

Everything below is for building, hacking or releasing — click a section to
unfold it.

<details>
<summary><b>Getting set up</b></summary>

Tauri's [prerequisites page](https://tauri.app/start/prerequisites/) covers
the platform list; the short version:

- **All platforms:** Node.js 22, npm, Rust (stable; MSVC toolchain on Windows).
- **Linux:** `libwebkit2gtk-4.1-dev` (Debian/Ubuntu) or `webkit2gtk-4.1`
  (Arch), plus `binutils` and `patchelf` for the AppImage.
- **macOS:** Xcode command line tools, and for the universal build
  `rustup target add aarch64-apple-darwin x86_64-apple-darwin` plus `nasm`
  (`brew install nasm`) for the x86_64 slice.

Then, from a fresh clone:

```bash
npm install
```

</details>

<details>
<summary><b>Engine binaries (one fetch per build OS)</b></summary>

```bash
bash scripts/fetch-engine.sh linux     # or: windows (Git-Bash), macos
```

It pulls the yt-dlp nightly, ffmpeg + ffprobe and deno into
`src-tauri/engine/`, verifying every download against the SHA-256 published
upstream. On macOS it also joins both architectures into universal binaries
with `lipo`. The binaries are build-day inputs: they are gitignored and never
committed.

</details>

<details>
<summary><b>Building</b></summary>

```bash
npm run tauri build -- --bundles appimage,deb                              # Linux
npm run tauri build -- --target x86_64-pc-windows-msvc --bundles nsis      # Windows
npm run tauri build -- --target universal-apple-darwin --bundles dmg       # macOS
npm run tauri dev                                                            # dev mode (engine = bare `yt-dlp` on PATH)
```

The bundles land in `src-tauri/target/<target>/release/bundle/`.

**Linux/Wayland note.** The app sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` at
startup unless you already set it. Without it, WebKitGTK on some
Wayland/GPU stacks crashes with `Gdk-Message: Error 71 (Protocol error)
dispatching to Wayland display`. If you want GPU compositing back, set the
variable yourself (any value, e.g. `0`) before launching; the override is
skipped when it's present.

</details>

<details>
<summary><b>Architecture</b></summary>

```
┌─ Tauri v2 app ─────────────────────────────────────────────┐
│  React webview (Download | History | Settings)              │
│        │ invoke() / download-event                          │
│  Rust commands: preview + queue + history + settings +      │
│   thumbnails + file actions · metadata/engine/health         │
│        │ spawn                                              │
│  yt-dlp ── ffmpeg / ffprobe (media) · deno (YouTube JS)    │
└─────────────────────────────────────────────────────────────┘
```

- `src/App.tsx` — shell (topbar, theme toggle, tabs, preflight banner, quit
  dialog, Ctrl/Cmd+1/2/3); all tabs stay mounted so state survives switches.
- `src/components/` — the three panels plus `preview/`, `queue/` and
  `history/`; every visible word lives in `src/strings.ts`.
- `src-tauri/src/lib.rs` — Tauri commands, the `download-event` channel,
  engine resolution and the production `Host` seams.
- `src-tauri/src/queue/` — persistent job model, FIFO scheduler, retries,
  holds, recovery and the `Runner`/`Clock` test seams.
- `src-tauri/src/downloader.rs` — argv builder, `--newline` parsers, the
  tracked subprocess runner and `hide_console_window`.
- `src-tauri/src/presets.rs` / `filenames.rs` / `metadata.rs` — six presets
  and pure argv, template/sanitizer/collision helpers, bounded metadata
  probe with cancellation and YouTube oEmbed fallback.
- `src-tauri/src/platform.rs` / `auth.rs` / `proxy.rs` / `errors.rs` — link
  classification, cookie-free-by-default auth chain, proxy resolution and the
  one error classifier.
- `src-tauri/src/thumbnail.rs` — the one allowlisted remote-image door.
- `src-tauri/src/engine.rs` / `health.rs` — which yt-dlp runs and where its
  sibling tools come from; the preflight identity probe.
- `src-tauri/src/settings.rs` / `history.rs` / `updater.rs` — JSON stores
  (schema v3 migration, 1,000-entry history with cached thumbnails, trash),
  and the nightly updater.

**Which engine runs:** a manual override from Settings → the nightly
downloaded by *Update engine* (app-data) → the bundled one → bare `yt-dlp` on
PATH (dev). ffmpeg, ffprobe and deno always come from the app bundle,
wherever the yt-dlp binary itself came from.

**Where the bundle keeps the engine:**

| Bundle | Engine directory |
| --- | --- |
| AppImage | `<APPDIR>/usr/lib/<product name>/engine/` — discovered by the smoke check |
| `.deb` | `/usr/lib/<product name>/engine/` — read from the installed package |
| Windows installer | `<install dir>\engine\` (per-user install dir: `%LOCALAPPDATA%\Winch`) |
| macOS `.app` | `Contents/Resources/engine/` |

</details>

<details>
<summary><b>Testing — the gates</b></summary>

All gates must be green at all times; fixes land as a RED→GREEN pass per
unit:

```bash
cd src-tauri && cargo test            # Rust: 289 tests
npx vitest run                        # front-end: 175 tests
cd src-tauri && cargo clippy --all-targets   # no warnings
npx tsc --noEmit                      # types clean
bash scripts/check-brand.sh           # names/strings agree with brand/brand.json
node scripts/check-context.mjs        # context/docs index, links, sections, versions, notes
node scripts/test-check-context.mjs   # deliberate-failure self-test for the gate
```

CI runs these gates plus the three bundle pipelines — Linux, Windows and
macOS — on every push and every PR (`.github/workflows/ci.yml`). Each
pipeline builds the real installer and then smoke-checks it: the artifact
exists and is non-empty, and the engine binaries actually run from inside
the packaged layout. Every run publishes its step logs to the `ci-report`
branch, so results are readable without signing in.

</details>

<details>
<summary><b>Releases, the manifest and the optional mirror</b></summary>

Releases are tag-driven: pushing a `vX.Y.Z` tag runs the same pipelines and
then publishes a GitHub Release from their artifacts
(`scripts/ci-release.sh`):

1. every pipeline must be green — a failed one means no release;
2. each artifact is verified (present, non-empty, expected type) and gets a
   `SHA256SUMS` file;
3. the release notes come from `.github/release-notes/vX.Y.Z.md`, with the
   pipeline links and the auto-generated commit log appended — the commit log
   is generated against the previous **published release** (`gh release
   list`), never against the previous tag (a tag can exist without a
   release, and diffing against it would empty the notes);
4. the artifacts are optionally copied to the S3 mirror, then the release
   manifest is built, published to the `releases` branch and attached to the
   release as `latest.json`.

To cut a release:

```bash
# 1. bump `version` in package.json, src-tauri/tauri.conf.json and
#    src-tauri/Cargo.toml (keep all three equal), sync both lockfiles
# 2. add .github/release-notes/vX.Y.Z.md
# 3. commit, wait for green pipelines on main, then:
git tag -a vX.Y.Z -m "..." && git push origin vX.Y.Z
```

Re-pushing a tag is safe: an existing release gets its notes and assets
refreshed instead of failing.

**The release manifest.** Every publish also writes a versioned (schema 1)
manifest that the [landing](https://github.com/auxfix/winch-site) reads at
build time:

- <https://raw.githubusercontent.com/auxfix/winch/releases/latest.json> —
  all releases, newest first;
- <https://raw.githubusercontent.com/auxfix/winch/releases.json> — the last
  20 releases, same document shape.

`scripts/release-manifest.mjs` builds it from the verified artifacts (name,
bytes and sha256 are read from the files / `SHA256SUMS`, never typed), the
published release metadata and the front matter of the notes: a YAML-ish
block between `---` lines at the top of `.github/release-notes/vX.Y.Z.md`
carrying `title`, `highlights` (list), `requirements` (`windows` / `macos` /
`linux`) and `screenshots` (list of `asset` + `alt`). GitHub never sees the
block — the release script strips it before publishing the notes. Merges are
idempotent: a re-run replaces only its own tag's entry. The rehearsal job
builds and validates the manifest from the real artifacts of every branch
push, long before the tag exists.

**The optional download mirror** (any S3-compatible storage, e.g. Selectel).
Five lines to switch it on:

1. Create a public S3-compatible bucket (Selectel: Object Storage,
   optionally in front of their CDN).
2. Add repository secrets `MIRROR_S3_ENDPOINT` (e.g.
   `https://s3.ru-1.storage.selcloud.ru`), `MIRROR_S3_BUCKET`,
   `MIRROR_S3_ACCESS_KEY_ID`, `MIRROR_S3_SECRET_ACCESS_KEY` (Selectel:
   Object Storage → credentials) and `MIRROR_PUBLIC_BASE_URL` (the public
   bucket/CDN URL used for the answer checks).
3. Optional CDN cache purge: `MIRROR_CDN_AUTH_JSON` with
   `{"token":"<project IAM token>","endpoint":"https://api.selectel.ru","domain":"<cdn-domain>"}`.
4. Optional immediate landing update: `LANDING_DISPATCH_TOKEN` (a token for
   `auxfix/winch-site` allowed to send `repository_dispatch`); without it the
   landing's hourly schedule picks the release up anyway.
5. Cut a release. Every optional step skips with one log line when its
   secrets are absent; a mirror link enters the manifest only after its
   public URL answered. The mirror logic is **stub-verified**
   (`scripts/test-mirror.sh` in the frontend job) — no cloud account was
   available to test against.

**Code signing (optional).** The pipelines sign automatically when these
repository secrets exist; without them the builds are unsigned:

| Platform | Secrets |
| --- | --- |
| macOS | `APPLE_CERTIFICATE` (base64 `.p12`), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`; for notarization also `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` |
| Windows | `WINDOWS_CERTIFICATE` (base64 PFX), `WINDOWS_CERTIFICATE_PASSWORD` |

</details>

## 📄 Licensing

The plain-language legal reference is [`LEGAL.md`](LEGAL.md); changes to legal
texts are recorded in [`LEGAL_CHANGELOG.md`](LEGAL_CHANGELOG.md).

- **Winch's own code: MIT** — see [`LICENSE`](LICENSE).
- The installers ship third-party binaries: yt-dlp (Unlicense),
  ffmpeg/ffprobe (**GPL-3.0-or-later** — every bundled build is configured
  `--enable-gpl --enable-version3`), deno (MIT). Attribution, the GPL text
  and the source-availability offer live in
  [`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md) and `licenses/`.
- The Rust dependency tree (563 crates) was re-checked licence by licence
  against crates.io: permissive choices throughout — the one crate that also
  offers an LGPL option (`r-efi`) is used under its MIT option, and the
  file-level-copyleft MPL crates ship as published upstream sources.

## 🤝 Contributing

Contributions welcome — the app is small and opinionated on purpose, so a
few ground rules:

1. **Read `PLAN.md` first.** It is the locked decisions list (engine delivery
   channel, cookie strategy, what's in vs what's deferred — see the issue
   tracker for the deferred list). Don't open PRs that re-litigate locked
   decisions; propose it as an issue first.
2. **Ship one slice per PR.** A fix/feature should carry its backend bit, its
   UI bit, and its tests together. Big multi-bucket PRs rot; keep it
   reviewable.
3. **Tests are RED→GREEN by habit.** Write the failing test first, then the
   fix. If you're deliberately changing a contract (e.g. the runner now
   feeding stderr to the parser), say so in the commit message.
4. **Don't regenerate engine assets.** `src-tauri/engine/` is filled by
   `scripts/fetch-engine.sh`; commit script changes, not re-fetched binaries
   — binaries are build-day inputs and live unpacked on the build machine.
5. **Commit style:** one-line summary, blank line, bullet body. Example:
   `fix(engine): --progress, ffmpeg-location, PATH for deno`.
6. **Cross-platform honesty:** changes to engine resolution, path handling,
   or arg building must be Windows-safe and macOS-safe (`cfg!(windows)`
   gates, `PathBuf` joins, no Unix-only shell assumptions). CI builds all
   three OSes; still call out what you couldn't test.
7. **Where the bugs live** ("my app doesn't do X" fixes):
   `src-tauri/src/downloader.rs` (arg builder/parser/runner),
   `src-tauri/src/lib.rs` (commands, events, engine resolution),
   `src/components/*.tsx` (the three tabs). The shell conventions (all tabs
   stay mounted; Settings refetches on open) are deliberate — see
   `src/App.tsx`.
8. **Agent instructions live in `AGENTS.md`**, with the full history and
   handoff in `CONTEXT.md` and one long-form file per work iteration in
   `docs/context/`.

## 🐞 Filing issues

Please include:

- your OS and where you got the app (release artifact, or built from source
  at which commit);
- what you expected and what happened;
- for a failed download: the one-line error and the **Full engine output**
  block the app shows under it (check it for cookies or tokens before
  posting);
- for a startup problem: what the **Missing components** banner says, or the
  output of `yt-dlp --version` if you run the engine from the bundle
  manually.

## 🗂 Project layout

```text
src/                     React front end (DownloadTab, HistoryTab, SettingsTab)
src-tauri/src/           Rust commands, engine chain, yt-dlp plumbing
src-tauri/engine/        fetched binaries (build-day inputs, gitignored)
src-tauri/icons/         app icons, generated from src-tauri/app-icon.svg
src-tauri/installer/     Windows installer artwork (source + BMP)
scripts/fetch-engine.sh  engine set fetcher (run per build OS, checksum-verified)
scripts/ci-*.sh          CI helpers: step logging, bundle smoke checks, release,
                         brand gate, engine fetch
brand/                   brand.json (single source of truth), master logo, palette
tests/                   vitest suites
docs/context/            one long-form context file per work iteration
.github/workflows/       CI: gates + Linux/Windows/macOS pipelines + release
.github/release-notes/   per-tag hand-crafted release notes and screenshots
licenses/                bundled-license texts (GPL-3.0, deno MIT)
PLAN.md                  locked decisions / milestone ledger
AGENTS.md                operating rules for coding agents
CONTEXT.md               project history, handoff and work log
THIRD-PARTY-LICENSES.md  what ships, under which license, source offers
LEGAL.md                 legal reference, disclaimers, FAQ, templates
LEGAL_CHANGELOG.md       history of legal-text changes
```
