# Verification summary — what is proven, and how

Baseline 2026-12-22. Levels: documentation review · static validation · unit
tests · integration tests · state-machine tests · package smoke tests · GUI
automation · human desktop verification · release rehearsal · external
confirmation.

## Proven

| Area | Evidence | Level |
| --- | --- | --- |
| Rust application logic | 289 tests (`cargo test`), clippy warning-free | unit, integration, state-machine |
| Frontend behaviour | 175 tests (`npx vitest run`), typecheck and build clean, strings lint, design-system contrast/motion gate | integration (jsdom), static |
| Website | 42 tests, typecheck, format, build of 8 pages, link check, html-validate, pa11y 8/8 | integration, static |
| Release path | six releases in twelve days; Release rehearsal on every branch push; Release job idempotent on tag re-push | release rehearsal |
| Published artefacts | v0.1.4: installers 4/4 `sha256sum -c`, 9 asset URLs 200, `latest.json` byte-identical (schema 1, 5 releases), v0.1.3 marked superseded | release rehearsal + post-release checks |
| Linux app on X11 | v0.1.4 AppImage driven on Xvfb: live preview, tabs, themes, screenshots | GUI automation (XTEST) |
| Branch protection | 7 required checks, 1 approving review, linear history, admin enforcement off (owner merge) | static |
| Engine provenance at build time | every fetch checksum-verified (`scripts/fetch-engine.sh`); `ffmpeg -L` checked in every pipeline | package smoke tests |

## Not verified (stated plainly)

| Gap | Why it matters | Issue |
| --- | --- | --- |
| Windows 10/11 windowed app, install, upgrade, uninstall | installer exists but was never launched by a human | [#87](https://github.com/auxfix/winch/issues/87) |
| macOS windowed app on Apple Silicon and Intel, Gatekeeper experience | same | [#88](https://github.com/auxfix/winch/issues/88) |
| Linux on Wayland, KDE, fractional scaling, high-DPI | only X11 under Xvfb was exercised | [#89](https://github.com/auxfix/winch/issues/89) |
| Upgrade from real earlier releases (settings, history, queue) | migrations are unit-tested with synthetic data only | [#90](https://github.com/auxfix/winch/issues/90) |
| Interrupted writes, malformed files, newer-schema behaviour for queue and history | not uniformly covered | [#93](https://github.com/auxfix/winch/issues/93) |
| Engine updater against a live nightly after the integrity changes | network side has no test double by design | manual step in [#80](https://github.com/auxfix/winch/issues/80) |
| Clipboard polling on a real desktop | unit-tested; Xvfb has no clipboard manager | platform acceptance runs |
| Live download paths for Instagram with cookies, login-only YouTube, anonymous VK | covered by recorded engine output only | [#92](https://github.com/auxfix/winch/issues/92), acceptance runs |
| Code signing / notarization | no certificates | [#18](https://github.com/auxfix/winch/issues/18) |
| GUI automation on Windows and macOS | no mechanism selected | [#91](https://github.com/auxfix/winch/issues/91) |
| Coverage numbers | never measured | [#94](https://github.com/auxfix/winch/issues/94) |
| Performance baseline | never measured | [#113](https://github.com/auxfix/winch/issues/113) |

## Rules for future evidence

- Record OS, architecture, app version, installer identity, date, test type
  and result; keep personal data, cookies and private URLs out of evidence.
- An installer that exists is not a working installation; a passing engine
  probe is not a working graphical application.
- Do not claim a verification level that was not achieved; mark untested
  combinations "not verified".
