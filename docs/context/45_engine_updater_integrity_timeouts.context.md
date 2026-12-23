# 45 — Engine updater integrity and timeouts (#80 + #81)

| | |
| --- | --- |
| Iteration | 45 |
| Work id | `ENG-UPD-01` + `ENG-UPD-02` ([#80](https://github.com/auxfix/winch/issues/80), [#81](https://github.com/auxfix/winch/issues/81)) — first patch release **v0.1.5** under D-14 |
| Branch | `unit/80-81-engine-updater-integrity-timeouts` |
| Pull request | #142 |
| Issues | [#80](https://github.com/auxfix/winch/issues/80), [#81](https://github.com/auxfix/winch/issues/81) (board: In Progress → Review) |
| Baseline | app `a19c3ad` (PR #141 — `Auto tag` job, scripts/auto-tag.sh, milestone re-map; main CI 51086595976), site `7cec1cad` (PR #28 merged — `/versions/` archive, site deploy run 51086507469) |
| Release | **v0.1.5** — five manifests bumped, `.github/release-notes/v0.1.5.md` added; the tag is pushed automatically by the `Auto tag` job once main CI is green on the merge commit |
| Tests | cargo **309** (+20), vitest **176** (+1), clippy `--all-targets` warning-free, `npm run build` clean, brand/context gates green |

## Request and goal

Two Q0 reliability units in one pull request (the policy allows units that
share a PR to share one release, and this is the first unit patch release
under D-14, so it also proves the automatic tag):

- **#80 `ENG-UPD-01` — verify nightly downloads.** "Update engine" used to
  download the nightly asset straight to the app-data engine path and only
  then probe it. It must verify the bytes against the `SHA2-256SUMS` file
  yt-dlp publishes with the same nightly release, refuse a release without a
  checksum list or a missing/malformed row, and never replace a working
  engine with a failed or partial download.
- **#81 `ENG-UPD-02` — bound network operations.** Every updater request
  must have a connect timeout, an overall request timeout and a byte cap,
  and a stalled server must end in a clear, localized error within a
  bounded time instead of leaving the update button busy indefinitely.

## What was built

- **`src-tauri/src/updater.rs`** (rewritten fetch/install half; the release
  manifest helpers for `check_for_update` are untouched):
  - constants `SUMS_ASSET = "SHA2-256SUMS"`, `CONNECT_TIMEOUT` 10 s,
    `METADATA_TIMEOUT` 30 s, `DOWNLOAD_TIMEOUT` 300 s, `MAX_METADATA_BYTES`
    8 MiB, `MAX_SUMS_BYTES` 1 MiB, `MAX_ENGINE_BYTES` 512 MiB;
  - `blocking_client(proxy)` now builds through `client_with(proxy, 10 s,
    30 s)` with `.user_agent("winch").connect_timeout(...).timeout(...)` and
    the proxy — same signature, so `check_for_update` and `test_proxy` keep
    working;
  - `PickedAsset { tag, asset, url, sums_url: Option<String> }` — `pick_asset`
    also reads the `SHA2-256SUMS` `browser_download_url` from the same
    release JSON;
  - pure functions `checksum_for(sums_text, asset)` (64-hex + whitespace +
    optional `*` + asset name per non-empty line; garbage, blank-only text
    or conflicting duplicate rows → `ChecksumMalformed`; no matching row →
    `ChecksumMissing`), `checksums_match(expected, actual)` (case-insensitive,
    strict 64-hex) and `sha256_file(path)` (chunked, lowercase hex via the
    `sha2` crate);
  - `verify_and_install(part, dest, asset, sums_text, verify)` — checksum →
    hash `.part` → mismatch → probe closure → atomic rename; removes `.part`
    on every error;
  - `fetch_text(client, url, timeout, max_bytes)` — per-request `.timeout`,
    non-2xx → `HttpStatus`, `Content-Length` over the cap → refused, read
    loop with explicit elapsed-time deadline and byte cap, UTF-8 check;
    `fetch_release_json` / `fetch_sums` wrap it;
  - `download_engine(client, url, dest, asset, sums_text, verify)` →
    `download_engine_with(..., DOWNLOAD_TIMEOUT, MAX_ENGINE_BYTES, ...)` —
    checksum row resolved **before** any download, streaming into
    `yt-dlp.part` with deadline + cap, `chmod 0o755` on unix, then
    `verify_and_install`; `.part` removed on every error;
  - tests: fixture `SUMS_FIXTURE` (real 2026-12-18 nightly rows), 16 new
    tests — row selection, uppercase/CRLF/`*` parsing, missing row,
    malformed lists, comparison strictness, known digest, install/replace,
    wrong checksum / missing row / malformed sums / failed probe keep the
    previous engine and remove `.part`, and local-socket tests for a stalled
    body (`Timeout` within the bound, engine untouched), a stalled metadata
    request, an oversized response and HTTP 503. No test touches the
    network.
- **`src-tauri/src/errors.rs`** — `UpdateError` (`#[serde(tag = "error",
  rename_all = "camelCase")]`): `Timeout`, `Connection`,
  `ChecksumMismatch { expected, actual }`, `ChecksumMissing { asset }`,
  `ChecksumMalformed`, `ChecksumUnavailable`, `NoAsset { os }`,
  `HttpStatus { status }`, `VerificationFailed { message }`, `Io { message }`,
  `Other { message }`, each with `key()`, an English `sentence()`, `Display`
  and `std::error::Error`; `is_transient()` is true only for `Timeout` and
  `Connection`; classifiers `classify_update_request` (reqwest error:
  timeout/connect/status/other) and `classify_update_io` (unwraps an inner
  reqwest error, then TimedOut/transient io kinds → `Connection`, else
  `Io`); 4 new tests (unique keys + sentences, serde tag equals key,
  transient set, io-kind classification).
- **`src-tauri/src/lib.rs`** — `update_engine` returns
  `Result<String, errors::UpdateError>`: resolve proxy, `blocking_client`,
  `fetch_release_json`, `pick_asset` (`NoAsset`), require `sums_url`
  (`ChecksumUnavailable`), `fetch_sums`, then `download_engine` with a probe
  closure that runs `health::probe_engine_version(candidate, 5 s)` and
  requires `health::looks_like_ytdlp` (`VerificationFailed` otherwise).
- **`src-tauri/Cargo.toml` / `Cargo.lock`** — direct `sha2 = "0.10"` (already
  in the tree transitively via Tauri; MIT OR Apache-2.0).
- **Frontend** — `ENGINE_UPDATE_ERRORS` in `src/strings.ts` (11 English
  sentences) and the RU mirror in `src/i18n.tsx`; `SettingsTab` maps a
  rejected updater call's `{ error: "<key>" }` through the dictionary, falls
  back to `message`/`String(e)`; new vitest case checks the localized
  sentence for `timeout` and `checksumMismatch`, a raw fallback, and that
  the button re-enables.
- **Release v0.1.5** — version bumped in the five manifests
  (`package.json`, `package-lock.json` root + `packages[""].version`,
  `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`)
  and the notes file `.github/release-notes/v0.1.5.md` with
  `<!-- pipelines -->`, highlights, download table and licensing section.
- **Docs** — `AGENTS.md` updater bullet and rules; `THIRD-PARTY-LICENSES.md`
  records `sha2`; this context file and its index row; `CONTEXT.md` snapshot
  and work log.

## Why it is built this way

- **Verify into `.part`, rename last.** The previous engine path is only
  touched after the checksum matched, the probe passed and every byte is on
  disk; the rename is the one atomic step. Removing `.part` on every error
  keeps the app-data directory clean, and the temp-dir tests prove an
  existing engine survives each failure class.
- **Checksums parsed before the download starts.** A release without
  `SHA2-256SUMS`, a missing row or a malformed list fails immediately
  instead of after downloading 100+ MiB. The parser is strict — any
  unreadable line is `ChecksumMalformed` rather than skipped — so a
  truncated or HTML-error checksum file can never accidentally "match" a
  silent row skip; duplicate rows that disagree are refused too.
- **Integrity, not authenticity.** The checksum proves the bytes equal what
  the publisher listed next to the asset. Whoever controls the GitHub
  release controls both files; `.sig` verification/key pinning stays out of
  scope (documented in the module docs, the rule in `AGENTS.md` and the
  notes file).
- **An explicit deadline loop rather than trusting a single timeout.**
  reqwest's blocking client already defaults to a 30 s timeout and
  `RequestBuilder::timeout` restarts per read, so a trickling server could
  stretch a body indefinitely; the read loop also checks elapsed time
  against the intended bound (300 s for the binary, 30 s for metadata) and
  counts bytes against the cap. A stalled-before-headers request hits the
  per-request timeout exactly.
- **Typed errors over strings** follow the history-delete pattern: backend
  `#[serde(tag = "error")]` enum → `ENGINE_UPDATE_ERRORS` in both
  dictionaries → localized sentence in the Settings alert. `key()` and the
  serde tag are tested to agree so a key typo fails in `cargo test`, not in
  the UI.
- **One PR, one release.** #80 and #81 both touch the same updater path and
  UI; splitting them would produce two patch releases for one coherent
  change. D-14 policy: "Units that share one pull request share one
  release."

## What went wrong

1. **The issue premise "no timeouts at all" was not literally true.**
   Reading the reqwest 0.13.5 source showed the blocking client defaults to
   a 30 s timeout, so `Response::bytes()` was already bounded. The gaps were
   the 5-minute binary download (a fixed 30 s default would cut it off),
   no connect-specific timeout, no byte caps, no per-read deadline and no
   typed/localized errors. Implemented explicit per-class timeouts and
   caps anyway; the context/release notes describe the result, not the
   premise.
2. **Disk reached 100 % during clippy** (`No space left on device` creating
   a fingerprint dir). Removed `src-tauri/target/debug/incremental` (3.1 G)
   and `src-tauri/target/release` (4.1 G) → 8.6 G free; clippy then ran.
   The workspace stays near full — watch `df` before heavy builds.
3. **Clippy findings after the first pass** — unused `Path` import in the
   updater tests (now `PathBuf`), a `collapsible_if` in `fetch_text`
   (collapsed to a let-chain), and dead-code warnings for
   `UpdateError::key`/`is_transient` used only in tests (kept with
   `#[allow(dead_code)]` and doc comments — they document and test the
   wire contract).
4. **A zsh quirk while reading logs:** `echo ======` expands `=cmd`
   (`zsh: ===== not found`); avoid bare `=`-prefixed words.
5. **The first `ci-report` path guess was wrong:** the auto-tag log lives at
   `ci-report/ci-report-auto-tag/auto-tag.log`, not `ci-report/auto-tag/`.
   Found via `git ls-tree -r --name-only FETCH_HEAD ci-report/`.

## Evidence

- `cd src-tauri && cargo test` — **309 passed, 0 failed** (289 before; +20:
  16 in `updater::tests`, 4 in `errors::tests`).
- `npx vitest run` — **12 files, 176 tests passed** (175 before; +1
  localized updater failure test in `tests/app.test.tsx`).
- `cd src-tauri && cargo clippy --all-targets` — clean after the fixes
  above; `npm run build` (tsc + vite) clean.
- Stalled-transfer tests run against a local nonblocking listener on
  `127.0.0.1:0` and assert `Err(UpdateError::Timeout)` within 5 s for a
  300 ms bound, `.part` absent and the destination engine bytes unchanged;
  the oversized-response test serves a body over the cap and gets it
  refused; the 503 test checks `HttpStatus { status: 503 }`.
- Local gates before the PR: `node scripts/check-context.mjs`,
  `node scripts/test-check-context.mjs` (8/8), `bash scripts/check-brand.sh`,
  `bash scripts/test-auto-tag.sh` (25 checks).
- Tag baseline: `Auto tag` already ran once on `main` (`a19c3ad`, CI run
  51086595976) and logged `v0.1.4 already exists — nothing to do`; v0.1.5 is
  the first merge that must create a tag and dispatch the tag run.
- **Release (2026-12-23):** PR #142 merged as `abe7ff0`. Main CI run
  [51091379698](https://github.com/auxfix/winch/actions/runs/51091379698) —
  macOS capacity-cancelled on attempts 1–3 (the automatic re-queue stops at
  three; the run sat red overnight), manual `gh run rerun --failed`; attempt
  4 green including `Release rehearsal` and **`Auto tag`**. The first real
  automatic tag: `AUTO-TAG plan: create annotated tag v0.1.5 on abe7ff0…` →
  `[new tag] v0.1.5 -> v0.1.5` → `AUTO-TAG: created v0.1.5 … and dispatched
  the tag run`. Tag run
  [51345981615](https://github.com/auxfix/winch/actions/runs/51345981615)
  success attempt 1; [Winch v0.1.5](https://github.com/auxfix/winch/releases/tag/v0.1.5)
  published 2026-12-23T13:53:53Z (Latest).
- **C-12:** 4 installers + `SHA256SUMS`, all URLs 200, `sha256sum -c` 4/4;
  release and `releases` branch `latest.json` byte-identical (SHA-256
  `c22cddaf3875d4c4b0b26724d87b05c521c9d579861e51e12967a7184d73f283`,
  schema 1, latest v0.1.5, 6 releases). **C-13:** v0.1.4 notes open with
  "Superseded by Winch v0.1.5". **C-14:** manual site Deploy
  [51349523422](https://github.com/auxfix/winch-site/actions/runs/51349523422)
  success; live `/`, `/ru/`, `/versions/`, `/ru/versions/` show v0.1.5.
- #80, #81 and #138 closed as completed and moved to Done; branch deleted.
  Row-by-row record: `docs/verification.md` §12.

## How to work with it

- Run `cd src-tauri && cargo test updater` for the updater unit suite (no
  network, temp dirs only); the module docs at the top of `updater.rs` list
  the timeout/byte-cap table.
- A new updater failure kind: add the variant to `errors::UpdateError` with
  its `key()`/`sentence()`, add it to `ENGINE_UPDATE_ERRORS` in both
  `src/strings.ts` and `src/i18n.tsx`, and extend the key-set test in
  `errors.rs`.
- A new response body read must go through `fetch_text` or the read loop in
  `download_engine_with` — both enforce the deadline and the byte cap; never
  call `Response::bytes()`/`text()` without a cap.
- `update_engine` stays `#[tauri::command(async)]` (rule 16) and never
  blocks the main thread; the engine path is resolved through
  `engine_file_name()` and written under the app-data dir.
- To try it live: launch the debug build, Settings → Engine → **Update
  engine**, and compare the app-data `yt-dlp` SHA-256 with the live
  `SHA2-256SUMS` row; the previous engine stays on any failure.
- `sha2` is a direct dependency for this one purpose; adding/removing it
  requires the `THIRD-PARTY-LICENSES.md` sentence and the licence texts
  (rule 6) — the sentence is in place.

## Left open

- **Authenticity** — `.sig` verification/key pinning is explicitly out of
  scope (#80 proves integrity against the publisher's list only).
- **#83** (macOS updater support — `update_engine` still rejects macOS with
  `NoAsset { os }` because the asset picker is Windows/Linux only) is the
  next updater unit.
- **#82** (single-flight / interrupted-update recovery) and **#84**
  (regression matrix) remain separate Q0 units.
- **The release shipped without screenshots** (v0.1.4 had three): none were
  captured for this unit; the notes' download table and `<!-- pipelines -->`
  links are the only visuals.
- **A red `main` run can wait for a human after three capacity cancels** —
  the re-queue workflow stops there and the auto tag depends on the run;
  this release lost ~18 hours to it. Worth folding into #85 (tag-run
  re-queue fix) or the re-queue script's `main` behaviour.
- **The release does not trigger a site deploy** (the dispatch secret is
  absent); C-14 always needs a manual `gh workflow run deploy.yml`.
- **Windows/macOS compilation of `update_engine`** is exercised only by the
  CI Rust/bundle jobs on this PR (the Linux local run compiles neither
  `cfg(windows)` branch nor macOS-specific paths).
