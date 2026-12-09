# Third-Party Licenses

What yt-ui ships, under which license, and where its source lives. This applies
to every release artifact (AppImage, .deb) and to the engine binaries fetched
by `scripts/fetch-engine.sh` and replaced by the in-app **Update engine**
button.

## Bundled binaries

The installer embeds the engine set from `src-tauri/engine/` (see
`bundle.resources` in `src-tauri/tauri.conf.json`). Binaries are fetched per
build OS by `scripts/fetch-engine.sh`; "Update engine" replaces only `yt-dlp`
with the newest nightly from the same upstream.

| Component | Upstream | License | Notes |
| --- | --- | --- | --- |
| yt-dlp (nightly) | [yt-dlp/yt-dlp-nightly-builds](https://github.com/yt-dlp/yt-dlp-nightly-builds) | **Unlicense** | yt-dlp is dedicated to the public domain ([The Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE)). The nightly-builds repo carries no license file; its assets are yt-dlp builds under the same terms. |
| ffmpeg, ffprobe | [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds), asset `ffmpeg-master-latest-linux64-gpl` | **GPL-2.0-or-later** | FFmpeg is LGPL-2.1+ by default, but these are `--enable-gpl` builds, which makes all of FFmpeg GPL-2.0-or-later ([ffmpeg.org/legal.html](https://ffmpeg.org/legal.html)). The FFmpeg-Builds *repository* is MIT; the binaries it produces inherit FFmpeg's license. Full text: [licenses/gpl-2.0.txt](licenses/gpl-2.0.txt). |
| deno | [denoland/deno](https://github.com/denoland/deno) | **MIT** | JS runtime required by yt-dlp's YouTube challenge solver. © 2018-2026 the Deno authors; full text: [licenses/deno-MIT.txt](licenses/deno-MIT.txt). |

### ffplay — intentionally not bundled

`ffplay` ships inside the same FFmpeg build archives and would carry the same
**GPL-2.0-or-later** terms, but it is a media player that neither yt-dlp nor
yt-ui ever invokes, so `scripts/fetch-engine.sh` excludes it from every
bundle (Linux and Windows). If a local `src-tauri/engine/` still contains an
`ffplay`/`ffplay.exe` from an older fetch, the same GPL-2.0-or-later license
and the source-availability terms below apply to it — and it is safe to
delete; the app's preflight never looks for it.

### Full component inventory

Every binary that can end up in a bundle or an app-data engine update, and
its license:

| Binary | License | Ships in bundles? |
| --- | --- | --- |
| yt-dlp (nightly) | Unlicense | yes (also replaced by "Update engine") |
| ffmpeg | GPL-2.0-or-later | yes |
| ffprobe | GPL-2.0-or-later | yes |
| ffplay | GPL-2.0-or-later | **no** (excluded on purpose) |
| deno | MIT | yes |

### FFmpeg source availability (GPL compliance)

The GPL requires that recipients of the binaries can obtain the corresponding
source:

- The source is the [FFmpeg git tree](https://github.com/FFmpeg/FFmpeg)
  (master, at the revision the build was cut from) together with the exact
  build scripts of [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds)
  — both are public.
- **Written offer:** for any yt-ui release, the maintainers will provide the
  complete corresponding source for the bundled ffmpeg/ffprobe binaries on
  request, at no more than the cost of physical distribution. This offer
  accompanies every distribution and remains valid for as long as the binaries
  are distributed, and for at least three years thereafter.

yt-ui runs ffmpeg/ffprobe/yt-dlp/deno as **separate OS processes** (spawned
with arguments, communicating over pipes). They are independent programs; the
GPL terms of the FFmpeg binaries do not extend to yt-ui's own source code.

## Rust dependencies

The resolved tree contains 480 crates (`src-tauri/Cargo.lock` — the exact,
reproducible list). All 479 external crates declare permissive licenses;
**none is copyleft** (no GPL/LGPL/AGPL anywhere in the dependency tree). The
mix is dominated by MIT and Apache-2.0 (often dual-licensed), with smaller
numbers of Unicode-3.0, Zlib, ISC, BSD-3-Clause, Apache-2.0, CDLA-Permissive-2.0
(webpki-root-certs), and MPL-2.0 (cssparser, selectors, option-ext). The
MPL-2.0 files are published crate sources, available from their upstream
repositories listed in `Cargo.lock`.

## Frontend & tooling

| Component | License |
| --- | --- |
| React / react-dom | MIT |
| Tauri (framework + runtime) | MIT OR Apache-2.0 |
| @tauri-apps/api, @tauri-apps/plugin-dialog | MIT OR Apache-2.0 |
| TypeScript, Vite, Vitest, Testing Library (build/test only) | MIT / Apache-2.0 |

Standard MIT permission notice (applies to all MIT-licensed components above;
each package's own LICENSE file carries the verbatim text and copyright line):

> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in
> all copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

## yt-ui itself

MIT — see [LICENSE](LICENSE). Bundling the GPL-licensed FFmpeg binaries does
not change this: they remain separate, GPL-licensed programs within the
bundle, and yt-ui's own code stays under MIT.
