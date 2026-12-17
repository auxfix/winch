# Legal information — Winch

This document collects the legal and usage information for Winch in one place:
the desktop application, its repository and its landing page. It is written in
plain language so that users can understand what the app is for and what they
are responsible for.

## 1. Neutral description of functionality

Winch is a desktop application that provides support for downloading media
content from popular video platforms and social networks. Paste a link, choose
audio or video, and save the file to a folder on your computer.

The app is fully client-side: it runs on your machine and has no server side.
Winch uses the open-source yt-dlp engine and bundled media tools to process
links locally, shows a preview before downloading, and keeps a queue and
history on your device.

Winch is intended for personal, non-commercial use. It is available for Linux,
Windows and macOS.

## 2. Purpose and responsibility (universal block)

Winch is intended for personal, non-commercial use only. You are responsible
for how you use the app and for complying with copyright law and the rules of
the platforms you download from. The developer does not control, host, review
or store the content you download, and does not operate any server that
receives your links or files. Download only content you have the right to
use, and respect the terms of service of each platform. The app is provided as
is, without warranties or guarantees regarding downloaded material.

## 3. No server side and no logs

Winch is a fully client-side application: all operations are performed locally
on your device. It has no server side, does not collect usage data or personal
information, and does not keep logs of your downloads or links. Your files and
history stay on your computer.

## 4. Warning about platform terms

Downloading content may conflict with the terms of use of some platforms. You
are responsible for checking and following each platform's user agreement, as
well as applicable copyright law. Use Winch only for content you are allowed
to download and do not redistribute material you do not own.

## 5. Dependency licenses (README template)

The Winch source code is open on GitHub at
<https://github.com/auxfix/winch> under the MIT licence. Every component the
app uses keeps its own licence; the table below records the component, where
its source lives, its licence type and what that licence requires from anyone
who redistributes it. The complete inventory, including the bundled binary
builds and the Rust crate tree, is in
[`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md).

Ready-to-copy template:

```markdown
| Library / component | Repository link | License type | License requirements |
| --- | --- | --- | --- |
| Winch | https://github.com/auxfix/winch | MIT | Include the MIT copyright and permission notice in copies or substantial portions of the software. |
| yt-dlp | https://github.com/yt-dlp/yt-dlp | Unlicense | Public domain dedication; no attribution required. |
| FFmpeg / ffprobe | https://github.com/FFmpeg/FFmpeg | GPL-3.0-or-later | Bundled builds use `--enable-gpl --enable-version3`; if you redistribute the binaries, provide the corresponding source (FFmpeg source at the build revision and the build scripts listed in `THIRD-PARTY-LICENSES.md`) under GPL-3.0-or-later. |
| deno | https://github.com/denoland/deno | MIT | Include the MIT copyright and permission notice; the full text is in `licenses/deno-MIT.txt`. |
```

**GPL example row.** The FFmpeg / ffprobe row above is the GPL example: the
binaries are GPL-3.0-or-later, and the source code is available from the
[FFmpeg git repository](https://github.com/FFmpeg/FFmpeg) at the revision a
build was cut from, together with the build scripts
([yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds) for Linux and
Windows; [ffmpeg.martin-riedl.de](https://ffmpeg.martin-riedl.de) for macOS).
Winch's [written offer](THIRD-PARTY-LICENSES.md#ffmpeg-source-availability-gpl-compliance)
also makes the complete corresponding source available on request.

## 6. FAQ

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

## 7. Complaint / DMCA response template

Use this reply when you receive a copyright complaint or a similar notice
through GitHub (57 words):

> Thank you for your notice. Winch is a client-side application: it has no
> server side and does not host, store or distribute any media content. Users
> are responsible for how they use the app and for complying with copyright
> law. We are ready to provide any requested information and to make changes
> to the project if needed.

## 8. Legal texts changelog template

Changes to legal texts are recorded in
[`LEGAL_CHANGELOG.md`](LEGAL_CHANGELOG.md). Add a row for every change with the
date, location, a short summary and the commit link when one exists:

```markdown
| Date | Location | Summary of changes | Commit |
| --- | --- | --- | --- |
| YYYY-MM-DD | README / landing page / other | What changed and why | https://github.com/auxfix/winch/commit/<sha> |
```

Example rows:

| Date | Location | Summary of changes | Commit |
| --- | --- | --- | --- |
| 2026-12-17 | README, LEGAL.md, landing page | Added neutral description, disclaimer, no-server/no-logs note, platform-terms warning, FAQ, dependency licence table and legal changelog. | [link](LEGAL_CHANGELOG.md) |
| 2026-12-17 | README, landing page | Replaced access-restriction wording and platform marketing epithets with neutral technical phrasing. | [link](LEGAL_CHANGELOG.md) |

## 9. Platform mention nuance

Platform names are used only as technical facts — which links the application
can process — not as advertising, recommendation or endorsement. Do not use
marketing epithets such as "first-class", "best" or "like family" next to
platform names, and do not present the app as a way around access restrictions or
paid features. Write "support for downloading from platform X"
or "recognises links from platform X" instead. This also covers Russian legal
specifics: avoid wording that could be perceived as advertising or promoting
organisations banned in Russia; mention a platform only where the
functionality genuinely requires it, in neutral technical context and without
promotional language.

## What to check before publication

- [ ] The neutral description (≤120 words), disclaimer (80–100 words), no-server/no-logs block (30–50 words) and platform-terms warning (40–60 words) are present in `README.md` and on the landing legal page, with word counts checked.
- [ ] Exactly three FAQ pairs are present in `README.md` and in both language versions of the landing legal page; EN and RU texts match in meaning.
- [ ] All texts stay neutral about access restrictions and paid features, and platform names appear only in neutral technical context without marketing epithets.
- [ ] The dependency licence table lists every bundled component with repository, licence type and obligations, including the GPL source-availability row; the repository source link points to GitHub.
- [ ] `LEGAL_CHANGELOG.md` has a row for this change (date, location, summary, commit link) and all links to `LEGAL.md`, `THIRD-PARTY-LICENSES.md` and `licenses/` resolve.
