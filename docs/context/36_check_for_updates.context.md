# 36 — “Check for updates” button: explicit manifest read, never automatic

| | |
| --- | --- |
| Iteration | 36 |
| Branch | `feat/v0.1.4-ui-i18n-updates` |
| Issue | [#24](https://github.com/auxfix/winch/issues/24) — optional "Check for updates" button |
| Pull request | [#69](https://github.com/auxfix/winch/pull/69) on `auxfix/winch` — merged as `ef1193e` |
| Request | the owner, 2026-12-17: implement the In Progress issues and release v0.1.4 |
| Tests | vitest **+2 update-check cases**, cargo **+2 updater version tests** |

## Request and goal

Issue #24: read the release manifest and open the landing site, but never
run by itself. The button lives in Settings → Interface → Updates.

## What was built

- **Rust (`src-tauri/src/updater.rs`)**: `RELEASE_MANIFEST_URL`
  (`https://raw.githubusercontent.com/auxfix/winch/releases/latest.json`),
  pure `is_newer_version` (numeric semver comparison) and
  `manifest_latest` (extracts `latest` from schema 1), both unit-tested.
- **Rust commands (`src-tauri/src/lib.rs`)**: `#[tauri::command(async)]
  check_for_update` reads the fixed manifest URL through the global proxy
  (`updater::blocking_client`, 10 s timeout), returns
  `{ current, latest, updateAvailable, url }`; `open_link(url)` validates
  the URL against the landing host and `https://github.com/auxfix/winch…`
  before calling the opener plugin. Both are async (rule 16).
- **Frontend (`SettingsTab`)**: an Updates row with a button that is the
  only caller of `check_for_update`; it shows “Checking…”, “You have the
  latest version (vX).”, “Winch vY is available.” with “Open download page”,
  or an error sentence. No mount/effect/timer invokes the check.
- **Tests (`tests/v014.test.tsx`)**: asserts no `check_for_update` call on
  mount, click → result → `open_link` with the landing URL, and the
  up-to-date branch. Rust tests cover version ordering and manifest parsing.

## Why it is built this way

The frontend CSP forbids arbitrary `connect-src` (rule 17), and the existing
`reqwest` client already supports the proxy/TLS setup (rule 7), so the fetch
belongs in an async Rust command. Validating opened links on the Rust side
keeps the opener surface narrow even though the plugin capability is already
scoped to the landing host. Comparing versions numerically in Rust avoids
locale/UI parsing differences and is testable without a network.

## What went wrong

No product failure occurred. The only failure encountered was a TypeScript
`SectionId` type error after the i18n refactor (recorded in iteration 35),
unrelated to the update command.

## Evidence

- `cargo test` — **289 passed** (including `updater::version_tests`);
  `cargo clippy --all-targets` clean.
- `npx vitest run` — **175 passed** including the two update-check tests.
- `npm run build` clean.

## How to work with it

The manifest is schema 1 and carries `latest: "vX.Y.Z"`; `check_for_update`
returns the normalized version without `v`. The button must stay
user-triggered — do not add an automatic check or timer. To open another
project link, add it to `allowed_external_url` in `lib.rs` and keep the
opener capability scoped.

## Left open

- A live check in a built app against the published manifest (the unit and
  component tests use doubles; the release-day C-12/C-14 checks verify the
  real manifest separately).
- The check compares the running version with the manifest's `latest`; it
  does not download or install anything itself.
