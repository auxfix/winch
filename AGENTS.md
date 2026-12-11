# AGENTS.md — operating rules for coding agents

**yt-ui**: Tauri v2 + React 19 + TypeScript desktop GUI around yt-dlp (mp3/video
downloader). Linux-first, Windows code-safe. Full history & handoff:
[`CONTEXT.md`](CONTEXT.md). Locked product decisions: [`PLAN.md`](PLAN.md).

## Commands — run the gates before claiming done

```bash
npx vitest run                          # frontend tests (jsdom)
npm run build                           # tsc + vite build (typecheck gate)
cd src-tauri && cargo test              # Rust unit tests (live beside the code)
cd src-tauri && cargo clippy --all-targets   # MUST stay warning-free
```

All four are green in CI (`-D warnings` on clippy). A change that breaks any
gate is not done. **No `cargo fmt` gate — the codebase is intentionally not
rustfmt-formatted; do not reformat en masse.**

Engine binaries (needed to actually *run* the app, never to test):
`bash scripts/fetch-engine.sh linux` (requires **bash** — Ubuntu's sh is dash
and the script uses `pipefail`).

## Hard rules

1. **Never commit anything from `src-tauri/engine/`** — binaries are
   build-day inputs, gitignored. `engine/README.txt` is intentionally tracked
   (it keeps tauri-build's `engine/*` resource glob alive; deleting it breaks
   every fresh-clone `cargo test`/CI).
2. **Shell scripts that run in CI must not assume `/bin/sh` is bash.** On
   Ubuntu runners it's dash: no `pipefail`, no arrays. Use `bash` shebangs and
   explicit `bash script.sh` invocation.
3. **Keep the UI shell conventions**: all tabs stay mounted (hidden via the
   `hidden` attribute) so in-flight download state survives tab switches;
   panels that show backend data refetch on an `active` prop (see
   `SettingsTab`/`HistoryTab`).
4. **Rust commands that can block must be `#[tauri::command(async)]`** — sync
   Tauri commands run on the main thread and freeze the UI. Never spawn a
   process or do unbounded I/O in a sync command.
5. **CSS performance is a feature here**: the app was once "super laggy"
   because of animated `filter: blur()` layers + `backdrop-filter` over
   animated backgrounds (WebKitGTK burns CPU on those). No animated blur, no
   perpetual infinite animations beyond the small spinner/indeterminate bar.
6. **Licensing guardrails**: bundled ffmpeg/ffprobe are GPL-2.0-or-later
   separate-process binaries; ffplay must stay excluded; deno is MIT; the app
   is MIT. Before changing `scripts/fetch-engine.sh`, `tauri.conf.json`
   `bundle.resources`, or dependencies — read `THIRD-PARTY-LICENSES.md` and
   update it (and the `licenses/` texts) in the same change.
7. **reqwest is built with `default-features = false` + `default-tls`.** If you
   touch its features, keep a TLS backend enabled or HTTPS silently dies at
   runtime (this exact bug shipped once — `update_engine` was dead on arrival).
8. Don't re-litigate PLAN.md's locked decisions (bundle strategy, cookie
   chain, queue-of-one, no cancel in v1, 1080p cap) without proposing it as an
   issue first.

## Commit style

One-line summary, blank line, bullet body. Prefixes in use: `fix(...)`,
`perf(...)`, `feat(...)`, `ci(...)`, `chore(...)`, `docs`. Mention test counts
when they change. Tests are RED→GREEN by habit: failing test first, then the
fix.

## Architecture 30-second map

- `src/App.tsx` — shell (topbar, theme toggle, tabs, preflight banner);
  `src/components/{DownloadTab,HistoryTab,SettingsTab}.tsx` — the three panels.
- `src-tauri/src/lib.rs` — commands, `DownloadEvent` enum (started/progress/
  finished/log over the `download-event` channel), engine resolution
  (user app-data > bundled > PATH), kill-child-on-exit.
- `src-tauri/src/downloader.rs` — argv builder, `--newline` parsers, subprocess
  runner (`run_engine_tracked` streams stdout+stderr line-by-line).
- `src-tauri/src/health.rs` — preflight incl. `--version` identity probe
  (a file that exists but isn't yt-dlp must fail).
- Frontend throttles progress (Rust ≥100 ms/≥1 % delta, JS coalesces bursts);
  don't remove those throttles — they exist because yt-dlp emits many lines/s.

## Gotchas that have already bitten this repo

- tauri-build validates resource globs **at compile time** (empty `engine/` =
  failed build script).
- GitHub ubuntu-22.04 runners have **no nasm** (aws-lc-sys needs it; both
  workflows install it — keep that).
- GitHub Actions **logs need repo admin via API**; step statuses/annotations
  are public. No `gh` CLI on the dev machine; git remote is SSH (pushes are
  non-interactive).
- Releases are tag-driven (`v*`): bump version in `package.json`,
  `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` (+ sync lockfiles),
  optional `.github/release-notes/vX.Y.Z.md`, then push branch **and** tag.
  Re-pushing a tag is safe (release step edits in place).
