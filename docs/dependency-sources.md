# macOS engine binaries — where they come from and how long the Intel ones last

Facts retrieved **2026-12-22 (UTC)** for [#78](https://github.com/auxfix/winch/issues/78) (ENG-FFM-01). Every row below cites the URL it was read from and the date. When a row matters for a decision, re-run the commands in [How to re-verify](#how-to-re-verify) first: "latest" URLs move, and the dated fact in this file is the notice, not the checksums.

This file covers the four binaries inside the macOS universal DMG's `Contents/Resources/engine/`. Linux and Windows take their FFmpeg from a different source and are not affected by the notice below ([THIRD-PARTY-LICENSES.md](../THIRD-PARTY-LICENSES.md)).

## Summary

- **The notice is real and dated.** The build server that supplies FFmpeg for macOS states that Intel release builds stop "starting January 2027". Intel *snapshot* builds already stopped in January 2026.
- **Only the universal DMG is at risk.** `scripts/fetch-engine.sh macos` downloads an amd64 FFmpeg and FFprobe and joins them with the arm64 slices. If the amd64 release channel disappears, the macOS pipeline fails and no DMG can be built.
- **9.1 is the newest Intel release build today** (built 2026-11-20). Its files and checksums are pinned below. Whether it stays downloadable after January 2027 is not stated by upstream.
- yt-dlp and deno are not covered by this notice; both still publish x86_64 macOS builds as of the retrieval date.

## The upstream notice

Quoted from the front page of [ffmpeg.martin-riedl.de](https://ffmpeg.martin-riedl.de/), section "Timeline for macOS (Intel) Builds", retrieved 2026-12-22:

> Apple has announced the discontinuation of Intel macOS, and so will I.
>
> - starting January 2026: no more regular snapshot builds for macOS Intel
> - starting January 2027: no more release builds for macOS Intel

What the same page showed on that date, consistent with the notice:

| Channel | Newest build shown | Created (CET) |
| --- | --- | --- |
| macOS Intel (amd64), snapshot | `N-122320-g38e89fe502` | 01 Jan 2026 21:38 |
| macOS Intel (amd64), release | `9.1` | 20 Nov 2026 23:07 |
| macOS Apple Silicon (arm64), snapshot | `N-129895-g2e35c08f41` | 12 Dec 2026 16:20 |
| macOS Apple Silicon (arm64), release | `9.1` | 20 Nov 2026 21:38 |

The [Intel release history](https://ffmpeg.martin-riedl.de/info/history/macos/amd64/release) lists `9.1` (2026-11-20) after `9.0.2` (2026-09-20) and `9.0.1` (2026-08-18): the channel was still active on the retrieval date.

## Provenance of every binary in the DMG

All values were read on 2026-12-22. "Resolved to" is where the script's redirect URL pointed that day.

| Binary in the DMG | Source | URL `scripts/fetch-engine.sh` uses | Checksum file | Resolved to | Retrieved: version, size, SHA-256 | Licence |
| --- | --- | --- | --- | --- | --- | --- |
| `ffmpeg`, arm64 slice | ffmpeg.martin-riedl.de, release channel | `https://ffmpeg.martin-riedl.de/redirect/latest/macos/arm64/release/ffmpeg.zip` | `<resolved URL>.sha256` | `/download/macos/arm64/1795207104_9.1/ffmpeg.zip` | 9.1, 28,623,086 bytes, `1f66e9a690a7f1c9e60b012379f8869c11818d1797f45b21dbb2f2564ba61ae1` | GPL-3.0-or-later |
| `ffmpeg`, **Intel** slice | same, amd64 | `https://ffmpeg.martin-riedl.de/redirect/latest/macos/amd64/release/ffmpeg.zip` | `<resolved URL>.sha256` | `/download/macos/amd64/1795212433_9.1/ffmpeg.zip` | 9.1, 34,064,287 bytes, `35b3d82cccc2c1d644d49d15f5e57eb913a08ef68f798042c90eecec62c51f1e` | GPL-3.0-or-later |
| `ffprobe`, arm64 slice | same, arm64 | `…/redirect/latest/macos/arm64/release/ffprobe.zip` | `<resolved URL>.sha256` | `/download/macos/arm64/1795207104_9.1/ffprobe.zip` | 9.1, 28,541,295 bytes, `6ef2df5f575042923a28537ab37adf936f28bf3e7b85de23a1447ed447ec1dbd` | GPL-3.0-or-later |
| `ffprobe`, **Intel** slice | same, amd64 | `…/redirect/latest/macos/amd64/release/ffprobe.zip` | `<resolved URL>.sha256` | `/download/macos/amd64/1795212433_9.1/ffprobe.zip` | 9.1, 33,959,464 bytes, `41ca7b7cba7992e33f1da3f1bf54db8ec103a4d387b1bfac3162062e8b1074ad` | GPL-3.0-or-later |
| `yt-dlp` | [yt-dlp/yt-dlp-nightly-builds](https://github.com/yt-dlp/yt-dlp-nightly-builds), asset `yt-dlp_macos` | `https://github.com/yt-dlp/yt-dlp-nightly-builds/releases/latest/download/yt-dlp_macos` | [`SHA2-256SUMS`](https://github.com/yt-dlp/yt-dlp-nightly-builds/releases/latest/download/SHA2-256SUMS) in the same release | tag `2026.12.18.232715`, published 2026-12-18T23:32:52Z | `2026.12.18.232715`, 37,858,016 bytes, `a0ef3577f302b383eb9f05843118c04cd62adf8720d671d1b5bb5c7b4f2b4b72` | Unlicense |
| `deno`, arm64 slice | [denoland/deno](https://github.com/denoland/deno), asset `deno-aarch64-apple-darwin.zip` | `https://github.com/denoland/deno/releases/latest/download/deno-aarch64-apple-darwin.zip` | `<asset URL>.sha256sum` | release `v2.9.9`, published 2026-12-09T10:38:30Z | 2.9.9, 39,730,351 bytes, `09a92f9c78ae8f6215631156dd5585f038aa81f9e20d185d6f8a7dcfe925e17f` | MIT |
| `deno`, Intel slice | same, asset `deno-x86_64-apple-darwin.zip` | `https://github.com/denoland/deno/releases/latest/download/deno-x86_64-apple-darwin.zip` | `<asset URL>.sha256sum` | release `v2.9.9`, published 2026-12-09T10:38:30Z | 2.9.9, 44,261,942 bytes, `a9b39ef1fb1839eb3a5c37573f3967ce43be4ea0cc0592cacec7a924b2f9e6cb` | MIT |

`yt-dlp_macos` is one universal file (`x86_64` and `arm64`, read with `llvm-lipo -info` on 2026-12-22). deno ships two single-architecture files; the script joins them with `lipo`.

### Build identity of the FFmpeg builds

Read from the upstream `versions.txt` next to each zip (`…/1795212433_9.1/versions.txt` for Intel, `…/1795207104_9.1/versions.txt` for Apple Silicon), retrieved 2026-12-22:

- `ffmpeg version 9.1-https://www.martin-riedl.de` — `built with Apple clang version 14.0.0` (`clang-1400.0.29.202` for amd64, `clang-1400.0.29.102` for arm64).
- The configuration line contains `--enable-gpl --enable-version3` and no `--enable-nonfree`. It is the same on both architectures apart from the `--prefix` path.
- Library versions are identical on both: libavutil 61.19.100, libavcodec 63.24.100, libavformat 63.16.100, libswscale 10.5.100, libswresample 7.6.100.

What the bundled universal binary reports, from the macOS job of CI run [51013888899](https://github.com/auxfix/winch/actions/runs/51013888899) on 2026-12-22 (`ci-report/ci-report-macos/smoke.log` on the `ci-report` branch):

| Binary | `-version` / `--version` first line | Needs macOS | `-L` |
| --- | --- | --- | --- |
| `ffmpeg` | `ffmpeg version 9.1-https://www.martin-riedl.de Copyright (c) 2000-2026 the FFmpeg developers` | 12.0 or later | GPL-3.0-or-later (`--enable-gpl --enable-version3`, no nonfree) |
| `ffprobe` | `ffprobe version 9.1-https://www.martin-riedl.de Copyright (c) 2007-2026 the FFmpeg developers` | 12.0 or later | not read by the smoke check |
| `yt-dlp` | `2026.12.18.232715` | 11.0 or later | not applicable |
| `deno` | `deno 2.9.9 (stable, release, aarch64-apple-darwin)` | 12.0 or later | not applicable |

The smoke check reads `-L` from `ffmpeg` only: it fails unless the text says "either version 3 of the License" and the configuration carries `--enable-gpl` and `--enable-version3`.

## The last verified Intel release build

Pinned so it can be found again even if the "latest" redirect goes away. These are direct file URLs, not redirects.

| File | URL | SHA-256 (published in `<URL>.sha256`, confirmed by download on 2026-12-22) |
| --- | --- | --- |
| `ffmpeg.zip` | `https://ffmpeg.martin-riedl.de/download/macos/amd64/1795212433_9.1/ffmpeg.zip` | `35b3d82cccc2c1d644d49d15f5e57eb913a08ef68f798042c90eecec62c51f1e` |
| `ffprobe.zip` | `https://ffmpeg.martin-riedl.de/download/macos/amd64/1795212433_9.1/ffprobe.zip` | `41ca7b7cba7992e33f1da3f1bf54db8ec103a4d387b1bfac3162062e8b1074ad` |

"Last" means "newest on 2026-12-22". A further Intel release before the cutoff is possible; the history page is the place to look. No copy of these files is stored in this repository (AGENTS.md rule 1: no engine binaries are committed).

## What breaks, when, and for which artefact

Starting January 2027 the macOS DMG is the only artefact at risk. `scripts/fetch-engine.sh macos` resolves `redirect/latest/macos/amd64/release/{ffmpeg,ffprobe}.zip` (lines 149–165), verifies each zip against `<final URL>.sha256` and joins the two slices with `lipo`. Upstream says it will publish no new amd64 release build after that date. Two outcomes are possible and upstream states neither: either the amd64 redirect and files go away, in which case the script exits with `no redirect target for …` (or the checksum fetch fails), the macOS bundle job goes red and no DMG can be built until a replacement is wired in; or the redirect keeps serving build 9.1, in which case builds keep passing but every Intel Mac runs an FFmpeg that never receives another fix. The AppImage, the `.deb` and the Windows installer take FFmpeg from yt-dlp's FFmpeg-Builds and are not affected. The application code is not affected either: this is a build-input problem, not a runtime one. What to do about it is decision D-01 in [#79](https://github.com/auxfix/winch/issues/79).

## Not verified

Written down so nobody reads it as fact:

- Whether the amd64 release files or the `redirect/latest/macos/amd64/release/` URLs remain downloadable after January 2027, and on which day the cutoff falls.
- Whether another Intel release build appears before the cutoff.
- What yt-dlp and deno intend for Intel macOS. No announcement was looked for; only their current assets were checked.
- The binaries were inspected on Linux (`strings`, `llvm-lipo -info`), not executed. The `-version` and `-L` lines above come from the macOS CI job.
- `ffprobe -L` was not read; the smoke check runs `-L` on `ffmpeg` only.

## How to re-verify

```bash
# Where do the redirects point today?
for tool in ffmpeg ffprobe; do for slice in arm64 amd64; do
  curl -s -o /dev/null -w "$tool $slice -> %{redirect_url}\n" \
    "https://ffmpeg.martin-riedl.de/redirect/latest/macos/$slice/release/$tool.zip"
done; done

# Published checksum of a resolved file
curl -s "<resolved URL>.sha256"

# Version and configuration of a build directory
curl -s "https://ffmpeg.martin-riedl.de/download/macos/amd64/<id>/versions.txt"

# Is the Intel release channel still moving?
curl -s https://ffmpeg.martin-riedl.de/info/history/macos/amd64/release
```

`bash scripts/fetch-engine.sh macos` on a Mac performs the same resolution, download and checksum verification the pipeline does.
