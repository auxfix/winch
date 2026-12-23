# Verification against real sites

Rules marked 🌐 in `ASSIGNMENT-v0.1.0.md` §6 need real sites. Everything that
can be exercised without the network has an automated test (Rust for the
logic, vitest for the UI). This file records what was really run, with which
engine, and what came out — and, as plainly, what could **not** be verified
from the build network. No personal data: every link below is a public page.

| | |
| --- | --- |
| Engine | yt-dlp nightly `2026.12.10.232943` (the bundled one); ffmpeg/ffprobe and deno from the same bundle |
| Date | 2026-12-12 |
| Network | `rutube.ru` answers directly. YouTube and Instagram are unreachable directly from this machine and were reached **only** through a proxy that was already running (`socks5h://127.0.0.1:10808`, entered as the app's proxy setting). Nothing was installed, reconfigured or paid for. |
| Method | (1) read-only probes with the bundled engine (`--dump-single-json`, `--simulate`); (2) **real downloads through the built Linux AppImage** on Xvfb with an isolated profile and default settings (cookie source = the browser, no browser installed), one job per row; the result was read from the file on disk, from `ffprobe`, and from the app's own `history.json` |

## 1. End-to-end through the built app

Build: the Linux AppImage of commit `995d931` and its predecessors on the
same branch (`98d24e4`, `51eb220`). Rows marked "found a defect" were run on
the earlier build and are the origin of PR #37.

| Host | Kind of link | Preset | Result | Engine | Date |
| --- | --- | --- | --- | --- | --- |
| rutube.ru | public video, 0:49 | Audio · MP3 | **works** — `…/Rutube/<title>.mp3`, 644 KB, `ffprobe`: mp3, 49.4 s | 2026.12.10.232943 | 2026-12-12 |
| rutube.ru | public video, 11:05 | Audio · MP3 | **works** — 10,491,012 bytes, `ffprobe`: mp3, 664.7 s; history: title, channel, duration 665, platform `rutube`, file size 10491012, thumbnail cached | 2026.12.10.232943 | 2026-12-12 |
| youtube.com | public video ("Me at the zoo"), 0:19, anonymous, **through the proxy** | Audio · MP3 | **works** — `…/YouTube/Me at the zoo.mp3`, 121,715 bytes, `ffprobe`: mp3, 19.0 s; history: title, duration 19, file size 121715 | 2026.12.10.232943 | 2026-12-12 |
| rutube.ru | a live stream | any | **refused before download**: the preview shows "Live streams aren't supported yet", Add to queue stays disabled (M-6) | 2026.12.10.232943 | 2026-12-12 |
| youtube.com | the same video, link preview only | — | **bot-check wall, reported correctly**: "YouTube needs you to sign in. Add a cookies.txt file." (engine: `Sign in to confirm you're not a bot`); a second probe minutes later passed anonymously — YouTube's wall comes and goes per request on the proxy's exit address | 2026.12.10.232943 | 2026-12-12 |
| any | restart with an unfinished job | — | the job comes back held ("will stay paused until you resume it"); nothing starts by itself (Q-11) | — | 2026-12-12 |
| any | download folder missing | — | the job is held and the whole queue waits (N-6) — backend verified live; the banner is covered by `tests/queue-order.test.tsx` | — | 2026-12-12 |

### Defects the live run found (all fixed in PR #37 before the tag)

| Seen live | Cause | Fixed by |
| --- | --- | --- |
| With the default cookie source and no Chrome installed, every preview failed with the raw engine line `could not find chrome cookies database` | the phrase was classified `Unknown`; no fallback anywhere | the family is classified `AuthRequired` with its own sentence; preview, the job's metadata probe and the download each retry once without the browser flag |
| A job held for a missing folder showed "Starting…" forever, with no reason and no banner | the `add_to_queue` response carried a snapshot older than the worker's instant verdict and overwrote it; the folder hold was never carried by an event | a response is never applied over events logged while its command was in flight; the folder hold arrives by event |
| A finished row was labelled "Downloading" | the row preferred the last engine phase over the state | a terminal job is labelled by its state |
| A waiting job recovered after a restart offered only Pause and Cancel | queued + held rows never showed Resume | such a row offers Resume; Space resumes it |
| History recorded a 10 MB file as 400 MB | the entry stored the streamed total, not the finished file | the entry stores the file's size on disk |
| Files were named after the URL and had no thumbnail | the job's own metadata probe lacked the cookie fallback | same fallback as the preview |
| A YouTube row in History had no thumbnail | the thumbnail fetch ignored the proxy setting | thumbnails go through the same proxy resolution as the platform's downloads |
| Rutube previews had no thumbnail | the CDN host was not allowlisted | `pic.rtbcdn.ru` is allowlisted |

## 1b. v0.1.1 live run (2026-12-16, commit `11d5de2`)

Build: the Linux AppImage of `11d5de2` on Xvfb `:98` with an isolated
profile (`XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME` under `/tmp`), fresh
default settings, no proxy, XTEST input. The window was resized from 800×600
to 1200×820 with `XResizeWindow` to exercise the responsive layout.

| Check | Result | Date |
| --- | --- | --- |
| Fresh default settings, first download: engine argv | `--impersonate chrome … -f bv*[height<=720]+ba/b[height<=720]/bv*[height<=720]+ba/b …`, **no `--cookies` / `--cookies-from-browser`** (#52) | 2026-12-16 |
| Link preview + queue row thumbnails (#46) | Rutube preview card shows the remote thumbnail; the downloading queue row shows its thumbnail; History row shows the cached thumbnail | 2026-12-16 |
| Video · Universal MP4 at 720p (#43) | downloaded 335,260,223 B; `ffprobe`: h264 1280×720 video + aac audio — not a low-res progressive fallback | 2026-12-16 |
| Queue order (#45) | a second link added while the first downloaded appeared at the top (display order; the first kept downloading, the second showed "waiting for another Rutube download") | 2026-12-16 |
| Layout at 1200×820 (#49) | shell centred with margins up to 1180 px; preview card and format controls side by side; settings form spans the wider shell | 2026-12-16 |
| Theme toggle (#50) | icon centred in its button in both themes (system → light crescent → dark sun) | 2026-12-16 |
| History row | title, channel, `Video · Universal MP4 · 720p · mp4`, 41:01, 320 MB, thumbnail; `history.json` written with the 720p selector | 2026-12-16 |

The live run caught one thing the unit tests could not: the default window
size was still 800×600 in `tauri.conf.json` (the intended 960×700 edit had
not landed in the commit). Fixed in the follow-up commit on the same branch.
Not exercised live: Windows-only #44/#47/#51 (compiled and tested only by
the Windows CI job) and the failed-row details button (#47, unit-tested).

## 2. Read-only probes with the bundled engine

Recorded verbatim (engine output, exit codes) in [`platforms.md`](platforms.md).

| Host | Kind of link | Arguments | Result | Engine | Date |
| --- | --- | --- | --- | --- | --- |
| youtube.com | anonymous video | `--simulate` (through the proxy) | works | 2026.12.10.232943 | 2026-12-12 |
| youtube.com | anonymous video | `-f bestaudio` | works (opus) | 2026.12.10.232943 | 2026-12-12 |
| youtube.com | anonymous video | `-f 'bestvideo+bestaudio/best'` | works | 2026.12.10.232943 | 2026-12-12 |
| youtube.com | a channel's video tab | `--flat-playlist` | works | 2026.12.10.232943 | 2026-12-12 |
| instagram.com | a public post, anonymous | `--simulate` (through the proxy) | **login wall** (expected shape, kept in `auth_required`) | 2026.12.10.232943 | 2026-12-12 |
| vk.com | a restricted video / a deleted video | `--simulate` (direct) | the real failure shapes (`Access restricted`, `This video has been deleted`) | 2026.12.10.232943 | 2026-12-12 |
| vk.com | any video, with an unreachable proxy | `--proxy socks5h://127.0.0.1:9` | the proxy failure shape (X-6) | 2026.12.10.232943 | 2026-12-12 |
| rutube.ru | anonymous video, a missing video | `--simulate` (direct) | works; the "video missing" failure shape | 2026.12.10.232943 | 2026-12-12 |

## 3. Could not be verified from this network — stated plainly

- **A login-only YouTube video** (age-gated, members-only): no stable public
  link was available and no account was used. The sign-in path is covered by
  unit tests with recorded engine output only.
- **Instagram with cookies, and login-only Instagram posts**: no Instagram
  account was available. The login wall was verified live on 2026-12-12; a
  public Reel was downloaded anonymously live on 2026-12-16 (§6), while
  everything behind a login remains unit-tested only.
- **An anonymous VK video download**: VK served its video catalog only after
  login from this network. VK's failure shapes were verified live; a
  successful VK download was not.
- **Video presets end-to-end**: the v0.1.1 live run produced a Video ·
  Universal MP4 at 720p through the window (§1b); Audio · MP3, M4A,
  Video · Best quality and Custom were not each driven live end-to-end. The
  argument builder, the merge/MKV rescue and the re-encode rules are
  unit-tested against recorded engine output.
- **The windowed app on Windows and macOS**: each pipeline builds, installs
  or mounts its bundle and runs the bundled engine from it in CI; no human
  clicked through the app on those systems, and neither did this run.
- **The system trash on Windows and macOS**: the move is implemented by the
  `trash` crate and exercised in tests through a fake; it was not driven on a
  live Windows or macOS desktop.
- **A download mirror, its CDN purge and the landing notification token**:
  stub-verified only (`scripts/test-mirror.sh`); no cloud resource was
  created.

## 4. How to re-run the live part

Build the Linux AppImage, start it with an isolated profile, add one of the
links above per preset, and compare the file on disk with the History row:
the size shown there must be `stat` of the file, not what the engine
streamed. For YouTube or Instagram from a network that blocks them, enter the
proxy in Settings first — Winch never installs or changes one.

## 5. v0.1.1 release and post-release checks (2026-12-16)

- Tag `v0.1.1` on merged `main` `dbb4a20`; tag run
  [49821140623](https://github.com/auxfix/winch/actions/runs/49821140623)
  completed success after re-running the runner-cancelled macOS bundle job;
  the **Release** job published
  [Winch v0.1.1](https://github.com/auxfix/winch/releases/tag/v0.1.1) at
  2026-12-16T15:12:26Z.
- **C-12:** all four installers downloaded from the release and
  `sha256sum -c SHA256SUMS` matched **4/4**; all download URLs answered 200;
  release `latest.json` and `releases` branch `latest.json` are
  byte-identical (SHA-256 `5ddb2ba6d41be2790ce3c8d5dff290364116b65d2f78708b636775cd79384ac4`),
  schema 1, `latest: v0.1.1`, two releases listed. Per-file checksums are in
  `docs/context/23_v0.1.1_release.context.md`.
- **C-13:** the published v0.1.0 release notes carry a "Superseded by Winch
  v0.1.1" line at the top.
- **C-14:** winch-site Deploy run
  [49829935619](https://github.com/auxfix/winch-site/actions/runs/49829935619)
  logged `[releases] release manifest loaded (2 release(s)), latest v0.1.1`
  and deployed after a rerun of the transient `deploy-pages` artifact error;
  live `https://auxfix.github.io/winch-site/` and `/ru/` list
  `Winch_0.1.1_*` installers, and live `screenshots/*.webp` match the local
  files from iteration 22 byte-for-byte.
- Not verified: the windowed app on real Windows/macOS desktops (same
  limitation as §3); signing/notarization (no secrets).

## 6. v0.1.2 follow-up checks (2026-12-16)

- **YouTube oEmbed fallback (#59/#60):** live `GET
  https://www.youtube.com/oembed?url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3Dz_NSw3aLWwk&format=json`
  returned HTTP 200 with title `ChatGPT Skydive is truly a game changer!`,
  author `Maximilian Schwarzmüller` and thumbnail
  `https://i.ytimg.com/vi/z_NSw3aLWwk/hqdefault.jpg` — the shape pinned by
  `metadata::tests::parses_oembed_title_channel_thumbnail_and_id`. The
  branch AppImage was not rebuilt for a live YouTube download; the queue
  filename/thumbnail regression tests and oEmbed parser tests cover the
  mapping.
- **Instagram Reel URI (#61):** `https://www.instagram.com/reels/DhAefkaTxkj/`
  extracted in ~3–4 s with local yt-dlp `2026.12.10.232943` and the
  AppImage-bundled `2026.12.14.235905` (direct and through the local socks
  proxy). The v0.1.1 Linux AppImage preview showed the title, channel,
  resolutions and thumbnail in ~4 s; mp3 and video downloads finished in ~6 s
  and wrote history. **No hang reproduced** on Linux/Xvfb. Clipboard paste
  via a custom X11 helper was inconclusive (WebKitGTK requested its custom
  pasteboard format), so the URL was typed. Hardening is covered by the Rust
  grandchild-pipe/timeout tests and the preview watchdog vitest.
- **Compact screenshots (#58):** captures are 960×700; README PNGs replaced
  and the 12 landing webp variants are 1600×1167/800×583. Site checks: 40
  tests, typecheck 0 errors, build 6 pages. After winch-site PR #9 merged,
  the deploy succeeded and all 12 live webp hashes matched local.
- **v0.1.2 release:** shipped — see §7 for tag, release and post-release
  C-12/C-13/C-14 verification.
- Not re-verified live: Windows/macOS windowed app, real desktop trash and
  file actions, login-only platform flows, signing/notarization.

## 7. v0.1.2 release and post-release checks (2026-12-17)

- Tag `v0.1.2` on merged `main` `1bcc441` (PR #62); tag run
  [49908693384](https://github.com/auxfix/winch/actions/runs/49908693384)
  succeeded on attempt 1 (Frontend incl. context gate/self-test, Rust, Linux,
  Windows, macOS, Release, CI report; Release rehearsal skipped on tags as
  designed) and published
  [Winch v0.1.2](https://github.com/auxfix/winch/releases/tag/v0.1.2) at
  2026-12-16T21:37:04Z. Main CI run 49902901507 was green on attempt 2
  after `macos-requeue` re-ran the runner-cancelled macOS job.
- **C-12:** all four v0.1.2 installers downloaded from the release and
  `sha256sum -c SHA256SUMS` matched **4/4**; all download URLs answered 200;
  release `latest.json` and `releases` branch `latest.json` are
  byte-identical (SHA-256
  `f83c076da3a00a49d00dbe45008019ecc7d21266f29c696d710f4d462b665532`),
  schema 1, `latest: v0.1.2`, three releases listed. Per-file checksums are
  in `docs/context/30_v0.1.2_release.context.md`.
- **C-13:** the published v0.1.1 release notes carry a "Superseded by Winch
  v0.1.2" line at the top (v0.1.0 already carried its v0.1.1 line).
- **C-14:** scheduled site Deploy run
  [49989624078](https://github.com/auxfix/winch-site/actions/runs/49989624078)
  logged `[releases] release manifest loaded (3 release(s)), latest v0.1.2`
  and deployed. Live `https://auxfix.github.io/winch-site/` and `/ru/` show
  `Winch v0.1.2` and the four `Winch_0.1.2_*` assets; the Russian changelog
  title renders; all 12 live `screenshots/*.webp` match local files.
- Issues #55/#56/#58/#59/#60/#61 closed as completed and moved to Done on
  board #3; merged branches deleted.
- Not verified: windowed app on real Windows/macOS desktops (same
  limitation as §3); signing/notarization (no secrets); a full live
  bot-checked YouTube queue download on a branch build (oEmbed endpoint and
  parser/queue mapping are verified, manual test requested on v0.1.2).

## 8. v0.1.3 release preparation (2026-12-17)

- #64/#65 merged to `main` via app PR #66 (`c53307d`; main CI run
  [50063797344](https://github.com/auxfix/winch/actions/runs/50063797344)
  green attempt 1) and site PR #10 (`476dbaa`; site CI 50064196780 and Deploy
  50064196756 success). Live `https://auxfix.github.io/winch-site/legal/` and
  `/ru/legal/` returned 200 with EN/RU content, language switch and footer
  link; neutral "Platform support" / "Поддержка платформ" and DRM FAQ live.
- Release prep on `release/v0.1.3`: manifests 0.1.3, the v0.1.3 notes
  (front matter + download table + marker), site `RELEASES_RU['v0.1.3']`.
  Local gates: vitest 160, cargo 287, clippy clean, build clean, brand gate
  OK, context gate OK (34 files), self-test 8/8; site 42 tests, typecheck,
  format, build (8 pages), links, html and a11y (8/8 URLs) clean. Release
  rehearsal runs on the branch push.
- Not yet done: owner merge, tag `v0.1.3`, C-12/C-13/C-14 verification and
  moving #64/#65 to Done — recorded in iteration 34 after the release.
  Manual duplicate-title download test on a built app remains open.

## 9. v0.1.3 release and post-release checks (2026-12-17)

- Tag `v0.1.3` on merged `main` `0ddc04c` (PR #67); tag run
  [50075857554](https://github.com/auxfix/winch/actions/runs/50075857554)
  attempt 1 had macOS cancelled by runner scarcity and Release skipped;
  automatic re-queue did not re-run the tag, so `gh run rerun --failed`
  produced attempt 2, **success** (Frontend, Rust, Linux, Windows, macOS,
  Release, CI report) publishing
  [Winch v0.1.3](https://github.com/auxfix/winch/releases/tag/v0.1.3) at
  2026-12-17T14:59:31Z. Main CI run 50072292580 was green attempt 1
  including Release rehearsal.
- **C-12:** all four v0.1.3 installers downloaded and
  `sha256sum -c SHA256SUMS` matched **4/4**; all six asset URLs answered
  200; release `latest.json` and `releases` branch `latest.json` are
  byte-identical (SHA-256
  `cd84abbc4ce6b101100106bfff314c8d34b2b338951b9ce5888e0c17a2a63817`),
  schema 1, `latest: v0.1.3`, four releases listed. Per-file checksums are
  in `docs/context/34_v0.1.3_release.context.md`.
- **C-13:** the published v0.1.2 release notes carry a "Superseded by Winch
  v0.1.3" line at the top.
- **C-14:** manual site Deploy run
  [50083693600](https://github.com/auxfix/winch-site/actions/runs/50083693600)
  attempt 1 deployed but failed its immediate `check:live` on Pages
  propagation (`live page does not contain the current version 0.1.3`);
  attempt 2 succeeded, logged
  `[releases] release manifest loaded (4 release(s)), latest v0.1.3` and
  `check-live: ... version 0.1.3 present; checking 4 download link(s)` with
  all four links OK. Live `https://auxfix.github.io/winch-site/` and `/ru/`
  show `Winch v0.1.3`, the four `Winch_0.1.3_*` assets and the Russian
  changelog title; `/legal/` and `/ru/legal/` return 200.
- Issues #64/#65 closed as completed and moved to Done on board #3; merged
  branches deleted. Not verified: manual duplicate-title download on a
  built app; windowed app on real Windows/macOS desktops; signing.

## 10. v0.1.4 preparation, built-app drive and screenshot refresh (2026-12-17)

- Local gates on `feat/v0.1.4-ui-i18n-updates`: vitest **175/175**,
  `npm run build` clean, cargo **289/289**, clippy clean, brand gate OK,
  context gate OK, self-test 8/8; site **42/42**, typecheck, format, build
  (8 pages), links, html, a11y 8/8.
- Built Linux `Winch_0.1.4_amd64.AppImage` from the branch and drove it on
  Xvfb (960×700, isolated dark and light profiles with real cached history):
  typed the Rutube trailer URL and waited for the live metadata preview
  (title, thumbnail, formats, duration), switched tabs, opened Settings on
  the Interface card (Theme, Language, Watch clipboard, Check for updates,
  Engine). Captured fresh 960×700 PNGs for Download, History and Settings.
- README links moved to `.github/release-notes/v0.1.4/` and counts updated
  to 464 tests (289 cargo + 175 vitest); all 12 site webp screenshots
  regenerated at 1600×1167 / 800×583 (quality 82) and site feature lede/alt
  copy refreshed.
- Not verified in a live run: pressing Check for updates against the
  published manifest from the built app (covered by Rust unit tests and the
  settings UI tests), the About dialog opened in the built app (unit-tested),
  and clipboard polling on a real desktop (unit-tested; Xvfb has no
  clipboard manager). Windows/macOS windowed app remains unverified.

## 11. v0.1.4 release and post-release checks (2026-12-17)

- PRs merged: app [#69](https://github.com/auxfix/winch/pull/69) as
  `ef1193e`; site [#12](https://github.com/auxfix/winch-site/pull/12) as
  `82d2324`. Main CI run
  [50094560965](https://github.com/auxfix/winch/actions/runs/50094560965)
  **success attempt 1** including Release rehearsal; site main CI
  [50094468682](https://github.com/auxfix/winch-site/actions/runs/50094468682)
  success.
- Tag `v0.1.4` on `ef1193e`; tag run
  [50099051112](https://github.com/auxfix/winch/actions/runs/50099051112)
  attempt 1–3 each had only the macOS bundle cancelled by runner capacity
  (automatic `macos-requeue.sh` skipped tag `v0.1.4` because its branch-tip
  check queried `git/ref/heads/v0.1.4`); manual `gh run rerun --failed`
  started attempts 2–4, **attempt 4 succeeded** (17:22:34Z) with Frontend,
  Rust, Linux, Windows, macOS, Release and CI report green.
- Release [Winch v0.1.4](https://github.com/auxfix/winch/releases/tag/v0.1.4)
  published 2026-12-17T17:22:06Z with nine assets (4 installers, SHA256SUMS,
  latest.json, 3 screenshots).
- **C-12:** all four installers downloaded and `sha256sum -c SHA256SUMS`
  matched **4/4**; all nine asset URLs answered 200; release and `releases`
  branch `latest.json` byte-identical (SHA-256
  `61b287e86786e901c501c0f8270b23af00c4e4cf71ff01f1bce21608138072b0`),
  schema 1, `latest: v0.1.4`, five releases listed; per-file checksums are
  in `docs/context/40_v0.1.4_release.context.md`.
- **C-13:** published v0.1.3 notes carry a "Superseded by Winch v0.1.4" line
  at the top.
- **C-14:** manual site Deploy run
  [50113158108](https://github.com/auxfix/winch-site/actions/runs/50113158108)
  **success attempt 1**: logged `[releases] release manifest loaded
  (5 release(s)), latest v0.1.4` and `check-live: ... version 0.1.4 present;
  checking 4 download link(s)… check-live OK`. Live `/` and `/ru/` return
  200 with `Winch v0.1.4` and `Winch_0.1.4_*` asset names; `/ru/` carries
  the Russian title "Winch v0.1.4: русский интерфейс, окно «О программе»,
  обновления и превью из буфера обмена"; 12/12 live `screenshots/*.webp`
  hashes match local files; `/legal/` and `/ru/legal/` return 200.
- Issues #22/#24/#38/#10 closed as completed and moved to Done on board #3;
  merged branches deleted. Not verified: manual Windows/macOS windowed app,
  native clipboard read on a real desktop, signing/notarization.

## 12. v0.1.5 built-app drive and release (2026-12-22/23)

Build: the Linux **debug** binary of the PR #142 branch on Xvfb `:98`
(`GDK_BACKEND=x11`, `WAYLAND_DISPLAY` unset, isolated `XDG_CONFIG_HOME` /
`XDG_DATA_HOME` / `HOME`, Vite dev server on 1420 because a debug build loads
`devUrl`), previous engine `2026.12.10.232943` copied into the isolated
app-data directory. Input through XTEST.

| Check | Result | Date |
| --- | --- | --- |
| Update engine, first attempt | **failed**: button stuck on "Updating…", app log `thread 'tokio-rt-worker' panicked … Cannot drop a runtime in a context where blocking is not allowed` — a `reqwest::blocking::Client` built/dropped inside `#[tauri::command(async)]` (tokio worker) | 2026-12-22 |
| Check for updates, first attempt | same panic | 2026-12-22 |
| Fix | `update_engine`, `check_for_update`, `test_proxy` became `async fn`s running their blocking bodies in `tauri::async_runtime::spawn_blocking` (`updater::run_blocking`); regression test added | 2026-12-22 |
| Test connection, after fix | no panic, request completes | 2026-12-22 |
| Check for updates, after fix | "You have the latest version (v0.1.5)." | 2026-12-22 |
| Update engine, after fix | finished in ~6 s; UI `Engine: 2026.12.18.232715 (user)`; app-data `yt-dlp` SHA-256 `518a0e9b76f047eb12c4a08446e56a9c9e8ab8e1d277ec1e0fba635e54eb651f` = the live `SHA2-256SUMS` row for `yt-dlp_linux`; no `.part` left; no panic | 2026-12-22 |

Not exercised live: a forced failed update through the GUI (checksum
mismatch, timeout — unit tests cover them with local sockets), Windows and
macOS.

- PR #142 merged by the owner as `abe7ff0`. Main CI run
  [51091379698](https://github.com/auxfix/winch/actions/runs/51091379698):
  Frontend, Rust, Linux and Windows green on attempt 1; the macOS bundle was
  capacity-cancelled on attempts 1–3 (the automatic re-queue stops after
  three), a manual `gh run rerun --failed` started **attempt 4**, which
  succeeded together with `Release rehearsal` and **`Auto tag`**.
- `Auto tag` (first real run; `ci-report/ci-report-auto-tag/auto-tag.log`):
  `AUTO-TAG plan: create annotated tag v0.1.5 on abe7ff0… and dispatch ci.yml
  on v0.1.5` → `[new tag] v0.1.5 -> v0.1.5` → `AUTO-TAG: created v0.1.5 on
  abe7ff0… and dispatched the tag run`.
- Tag run [51345981615](https://github.com/auxfix/winch/actions/runs/51345981615)
  **success on attempt 1** (all bundles, Release, CI report).
- Release [Winch v0.1.5](https://github.com/auxfix/winch/releases/tag/v0.1.5)
  published 2026-12-23T13:53:53Z, marked Latest, six assets (4 installers,
  SHA256SUMS, latest.json — no screenshots this release).
- **C-12:** all four installers and `SHA256SUMS` downloaded (HTTP 200) and
  `sha256sum -c SHA256SUMS` matched **4/4**; release and `releases` branch
  `latest.json` byte-identical (SHA-256
  `c22cddaf3875d4c4b0b26724d87b05c521c9d579861e51e12967a7184d73f283`),
  schema 1, `latest: v0.1.5`, six releases listed.
- **C-13:** published v0.1.4 notes carry a "Superseded by Winch v0.1.5" line
  at the top.
- **C-14:** manual site Deploy run
  [51349523422](https://github.com/auxfix/winch-site/actions/runs/51349523422)
  success (the release dispatches no site deploy — the secret is absent).
  Live `/`, `/ru/`, `/versions/`, `/ru/versions/` return 200 with v0.1.5 and
  `Winch_0.1.5_*` asset names; the AppImage and Windows installer links
  answer 200.
- #80, #81 and #138 closed as completed and Done on board #3; branch deleted.

