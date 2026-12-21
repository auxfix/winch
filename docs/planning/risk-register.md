# Risk register

Status: **open**, **mitigating**, **accepted**, **closed**. Confidence follows
the assignment's classes: verified-current, verified-historical, reported,
inferred, unknown. Baseline 2026-12-22.

| ID | Risk | Confidence | Impact | Status | Mitigation / issue | Date it matters |
| --- | --- | --- | --- | --- | --- | --- |
| R-01 | macOS FFmpeg Intel release builds end; universal DMG cannot be rebuilt | reported by AGENTS.md; upstream notice not yet captured | Critical — blocks every release (all three pipelines are the gate) | mitigating | [#78](https://github.com/auxfix/winch/issues/78) (facts) → [#79](https://github.com/auxfix/winch/issues/79) (decision and fix) | **January 2027** |
| R-02 | Engine updater activates a download after only a `--version` probe; no checksum, no timeout, no backend guard | verified-current (`updater.rs`, `lib.rs::update_engine`) | High — a bad engine poisons every download until manually cleared | mitigating | [#80](https://github.com/auxfix/winch/issues/80), [#81](https://github.com/auxfix/winch/issues/81), [#82](https://github.com/auxfix/winch/issues/82), matrix [#84](https://github.com/auxfix/winch/issues/84) | v0.1.5 |
| R-03 | Engine update is unavailable on macOS (`asset_name` returns `None`) | verified-current | Moderate — macOS users stay on the bundled engine until reinstall | mitigating | [#83](https://github.com/auxfix/winch/issues/83) | v0.1.5 (optional) |
| R-04 | Tag runs cancelled by macOS runner scarcity are not auto-re-queued; three manual reruns were needed on v0.1.4 | verified-historical (run 50099051112) and verified-current (script logic) | Moderate — release delay, not corruption | mitigating | [#85](https://github.com/auxfix/winch/issues/85) | next tag |
| R-05 | Windows and macOS windowed apps have never been tested by a human | verified-current (docs/verification.md) | High — unknown install and runtime defects | mitigating | [#87](https://github.com/auxfix/winch/issues/87), [#88](https://github.com/auxfix/winch/issues/88), [#89](https://github.com/auxfix/winch/issues/89) (blocked on hardware) | v0.2.0 |
| R-06 | Installers are unsigned | verified-current | Moderate — warnings reduce trust and conversion | accepted for now | [#18](https://github.com/auxfix/winch/issues/18) (budget), cost in [#127](https://github.com/auxfix/winch/issues/127) | — |
| R-07 | yt-dlp bot-detection and site APIs change weekly | verified-historical (v0.1.1–v0.1.2 fixes) | High — core workflow can break between releases | accepted; managed | nightly engine update, [#103](https://github.com/auxfix/winch/issues/103), maintenance tracker [#131](https://github.com/auxfix/winch/issues/131) | continuous |
| R-08 | Single maintainer plus agents; knowledge concentrated in agents | inferred | High — continuity | mitigating | [#128](https://github.com/auxfix/winch/issues/128), architecture docs [#97](https://github.com/auxfix/winch/issues/97) | Q4 |
| R-09 | Node 20 action runtimes are being retired | verified-historical (CI warnings) | Moderate — required checks could fail at the forced cutover | mitigating | [#109](https://github.com/auxfix/winch/issues/109) | before the forced cutover |
| R-10 | Persistence recovery on interrupted writes / malformed data is not uniformly proven | inferred | High — user data | mitigating | [#93](https://github.com/auxfix/winch/issues/93), [#90](https://github.com/auxfix/winch/issues/90), [#101](https://github.com/auxfix/winch/issues/101) | v0.2.0 |
| R-11 | No security reporting policy; no privacy data-flow reference | verified-current | Moderate | mitigating | [#95](https://github.com/auxfix/winch/issues/95), [#96](https://github.com/auxfix/winch/issues/96) | v0.2.0 |
| R-12 | Adoption is effectively zero and unmeasurable (no analytics, automated-looking download counts) | verified-current (GitHub API, 2026-12-21) | Moderate — product direction without evidence | mitigating | [#123](https://github.com/auxfix/winch/issues/123), [#122](https://github.com/auxfix/winch/issues/122), [#126](https://github.com/auxfix/winch/issues/126) | Q3–Q4 |
| R-13 | Repository carries ~354 MB of dead history and many stale branches | verified-current (CONTEXT.md §12) | Low — clone time | accepted | [#114](https://github.com/auxfix/winch/issues/114) (owner decision) | Q2 |
| R-14 | Installers are 150–297 MB because the engine is bundled | verified-current | Low — deliberate trade for zero setup | accepted | measured in [#113](https://github.com/auxfix/winch/issues/113); slim installer is a discovery decision only | — |
| R-15 | Some live download paths are proven only by recorded engine output (Instagram with cookies, login-only YouTube, anonymous VK) | verified-historical (docs/platforms.md) | Moderate | accepted; documented | [#92](https://github.com/auxfix/winch/issues/92); manual checks in platform acceptance | v0.2.0 |

Closed: none yet at the start of the programme.
