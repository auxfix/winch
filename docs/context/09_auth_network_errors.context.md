# 09 — PR 4: per-platform authorization, proxy, and the one error classifier

| | |
| --- | --- |
| Iteration | 09 — pull request 4 of the v0.1.0 assignment ([`ASSIGNMENT-v0.1.0.md`](../../ASSIGNMENT-v0.1.0.md), §9 row 4) |
| Branch | `feat/auth-network`, stacked on `feat/platforms` (`3292694`) |
| Rules | A-1…A-11 (cookies per platform), X-1…X-6 (proxy), E-1…E-5 (error classification; E-2 designed-for, wired in PR 7), §6.1 P-6, §6.1 P-8 (`docs/platforms.md` begun) |
| Files | `src-tauri/src/{auth,proxy,errors}.rs` (new), `src-tauri/src/{settings,downloader,history,updater,lib}.rs`, `src-tauri/Cargo.toml`, `src-tauri/capabilities/default.json`, `src/{strings.ts,App.tsx,App.css}`, `src/components/{SettingsTab,DownloadTab}.tsx`, `tests/{app,settings,cookie-flow,download-tab}.test.tsx`, `docs/platforms.md` (new), `CONTEXT.md`, `AGENTS.md`, `THIRD-PARTY-LICENSES.md` |

## The request

"PR 4 — feat/auth-network": a cookie source per first-class platform and
the Other-sites profile with pure resolution and migration (A-1…A-3), the
cookie failure chain and validation (A-4…A-7), locally-computed status
chips and the cookies guide link (A-8…A-10), the `login_expected` warning
hook (A-11); one global proxy with per-platform overrides, validation,
masking, a bounded test-connection and the socks-capable updater (X-1…
X-6); one pure error classifier with per-class sentence/action/retry, the
failure UI, history fields and the 403 rule (§6.8, E-1…E-5); real-engine
verification recorded in `docs/platforms.md` (P-8). Work tree only — no
push, no `gh` writes, exactly one commit at the end.

## What was built

**Three new Rust modules.**

- `auth.rs` — `resolve` implements A-2 (platform row → Other profile →
  none; `default` on the Other profile itself has nothing above it and
  behaves as none). Cookies.txt validation (A-5): exists, readable,
  non-empty, Netscape (first non-comment line ≥ 7 tab-separated fields).
  A-6 warnings: no cookie line for any of the platform's cookie domains
  ("wrong file"), file mtime older than 30 days. A-9 `status()` computes
  the chip keys (`no_login | browser | file_ok | file_bad |
  login_expected`) from settings + file reads only. A-11 `login_warning`
  returns a stable key for `login_expected && resolve == None`.
- `proxy.rs` — validation of `http|https|socks5|socks5h://[user:pass@]
  host:port` (port 1–65535, bracketed IPv6, userinfo before the LAST
  `@`), `mask` (`user:•••@host:port`), `effective` (override wins over
  global; invalid values fall back to global).
- `errors.rs` — the one classifier. Buckets ordered most-specific first:
  launch-phase io errors → engine_broken, disk_full, path_too_long,
  permission_denied (run phase only), proxy_error, specific-auth
  (cookie-store failures and Instagram's rate-limit-worded login wall),
  rate_limited, geo_blocked, drm, not_found, not_media ("no video
  formats" resolves to not_media — the table lists the phrase in two rows
  and the more specific class wins; documented), the E-5 403 rule,
  generic auth, unsupported_url (P-6 sentence on first-class platforms),
  network, postprocess, unknown. Each class carries its sentence, at most
  one action and the retry flag exactly as the table says. `StoppedByApp`
  exists for E-2 but is never produced by `classify` — the queue (PR 7)
  maps a stopped job before classification, so a pause/cancel can never
  surface as an error; that design is spelled out in the module docs.
  E-3 helpers: `offers_update_engine(class, age_days)` plus a
  days_from_civil-based parse of the nightly stamp `YYYY.MM.DD.*`.

**Settings.** v2 gained `auth` (five `CookieSource { mode, path }` rows)
and `proxy_overrides`; both go through the existing sanitize path
(invalid mode/path/value → that row drops to its default + the one
notice). Migration A-3: the 0.0.x global cookie source becomes YouTube's
row AND the Other default (0.0.x applied it everywhere), Instagram/VK/
Rutube start `default`; defaults keep 0.0.x behavior (Other = browser).
`set_settings` now validates proxy addresses and cookie-file paths and
refuses with a stable reason key; `set_cookie_file` (the failure-banner
pick) validates and writes YouTube + Other — the same two surfaces the
A-3 migration populated, so one pick covers both.

**Wiring.** `start_download` classifies the link, resolves the cookie
source (A-5 re-validation at job start), resolves the proxy (override >
global) and passes `--proxy`; on failure it classifies once
(`message + stderr tail`), emits `sentence`/`errorClass`/
`offerUpdateEngine` (E-1/E-3) and stores `errorClass`/`errorMessage`/
`engineOutput` (last 2000 chars) in history (E-4). The A-4 chain: cookies
in play + `auth_required` → retry once without cookies → otherwise the
classifier's Add-cookies action. The old `classify_is_cookie_issue` and
`should_retry_without_cookies(used_chrome,…)` are gone. The updater and
`test_proxy` (10 s, any HTTP status counts, 204 endpoint) build their
reqwest clients through `updater::blocking_client(Option<&str>)`; reqwest
gained `socks` while keeping `default-features = false` +
`default-tls` (AGENTS.md rule 7). `open_guide` opens
`<brand website>cookies-guide#<anchor>` via `tauri-plugin-opener`; the
capability scopes the plugin to `https://auxfix.github.io/*`. The Rust
crate is used without the npm package (the JS package is not in this
checkout's symlinked node_modules, and `npm ci` is forbidden) — the
capability entry keeps the door scoped for the JS path later.

**UI.** Settings → Authorization: five rows (source select, file picker,
chip, warnings, how-to). Settings → Network: global proxy, five override
inputs, masked-credentials hint, Test connection with "Proxy works
(240 ms)" / "Check proxy settings". Download failure card: classifier
sentence, at most one primary action, E-3 stale-engine offer, raw output
collapsed under "Technical details" (renamed from "Full engine output").
All prose in `src/strings.ts`; the error sentences are the one exception
(classifier output = business data, stored in history verbatim; noted in
CONTEXT.md).

## What went wrong (and how it was found)

- **Double `Default` impl on `AuthSettings`** — deriving `Default` while
  writing the manual table impl; cargo caught it (E0119), the derive went.
- **A botched test edit in `downloader.rs`** (replacing the wrong block
  orphaned `save_path_sets_output_dir`'s body) — found by reading the
  region after the compiler complained about 3-argument
  `should_retry_without_cookies` calls; repaired by hand.
- **`test_proxy`'s `.and_then`** mixed `Result<_, String>` with
  `Result<Response, Error>` — rewritten as a closure with one error type.
- **A wrong epoch constant in the engine-age test** (20634 instead of
  20799 days for 2026-12-12) — the calendar arithmetic was right, my
  expectation wasn't; recomputed by hand (56 years + 14 leaps + 345).
- **reqwest accepts `ftp://` in `Proxy::all`** (scheme checked at request
  time, not build time) — the "build rejects bad scheme" assertion was
  replaced with an unparseable address.
- **SettingsTab crashed in tests** (`normalize is not defined` — the
  helper was referenced but never written in the rewrite) and
  `auth_status` could resolve to `undefined` under the dev double — fixed
  with the helper and an `Array.isArray` guard; rows now render from the
  settings draft even with no backend.
- **Two test-side bugs**: an unescaped `?` in a regex against the how-to
  label, and the proxy-test expectation not accounting for the
  "direct connection" variant when no proxy is set.
- **The X-5 storage wording**: storing a masked proxy would make it
  non-functional; the accepted reading (raw in the settings file only,
  masked in every display/log surface) is recorded in CONTEXT.md.

## Evidence

- Real-engine probes (read-only `--simulate`, engine `2026.12.10.232943`,
  2026-12-12): YouTube anonymous/audio/best via the local socks5h proxy;
  YouTube channel tab flat-listed; Rutube real front-page video (`hls-
  5500-1`); Instagram's real anonymous wall; VK deleted/access texts; the
  dead-socks `SocksHTTPSConnection … Connection refused` failure that
  pinned the proxy_error markers. Full table: `docs/platforms.md`.
- Tests: cargo 110 → **153**, vitest 47 → **55**; vitest, `npm run
  build`, cargo test, `cargo clippy --all-targets -- -D warnings` and
  `scripts/check-brand.sh` all green locally (one run each, final state).
- PR 3's CI link was filled in the same change: run
  [48878224210](https://github.com/auxfix/winch/actions/runs/48878224210)
  on head `3292694`.

## Screenshots

Captured later from the `feat/formats` head (which contains this PR's
UI unchanged) with the real AppImage on a virtual display, both themes,
stored in-repo during iteration 10 (U-9 for this PR — the interface it
shipped had no screenshot until then):

![Settings page 1, dark](shots/09-settings-dark.png)
![Settings page 1, light](shots/09-settings-light.png)
![Settings page 2, dark](shots/09-settings-2-dark.png)
![Settings page 2, light](shots/09-settings-2-light.png)

## Why it is built this way

Cookie resolution, proxy resolution and error classification are pure tables
and functions so every rule can be tested without a browser, a network or a
GUI. One classifier owns every engine phrase so the preview, the queue and
history cannot disagree about what a failure means; the captured phrases came
from real engine output (`docs/platforms.md`). The cookie-store-missing family
is its own `AuthRequired` shape because it triggers one cookie-free retry
rather than sending the user to fix credentials they never configured.

## How to work with the result


- The classifier is the only place that maps engine text to meaning:
  extend the bucket tables + `real_captured_output_maps_to_its_class`
  when a new failure shape shows up (AGENTS.md rule).
- Cookie/proxy reason keys cross the IPC boundary (`file_missing`,
  `proxy_bad_port`, …); their prose lives in `src/strings.ts`
  (`COOKIE_REASONS`, `PROXY_REASONS`).
- `docs/platforms.md` rows marked "could not verify from this network"
  need an account-holding network to complete (YouTube age-gated, cookie'd
  Instagram/VK, VK anonymous video).

## Left open

- PR 6/7 wire `login_warning` and `StoppedByApp` (both `#[allow(dead_code)]`
  with unit tests today, by design).
- The landing page (`cookies-guide` + anchors) does not exist yet; the
  how-to buttons open URLs on the site host that PR 9 will fill.
- CI on this head: the branch is intentionally unpushed this iteration;
  the push/PR step happens per the delivery plan.
