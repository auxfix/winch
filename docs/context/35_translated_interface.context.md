# 35 — Russian interface: English/Russian strings, language setting and instant switching

| | |
| --- | --- |
| Iteration | 35 |
| Branch | `feat/v0.1.4-ui-i18n-updates` (branched from `main` / `324ca9f`) |
| Issue | [#22](https://github.com/auxfix/winch/issues/22) — out of scope: translated interface |
| Pull request | [#69](https://github.com/auxfix/winch/pull/69) on `auxfix/winch` — merged as `ef1193e` |
| Request | the owner, 2026-12-17: implement the four In Progress issues and release v0.1.4 |
| Tests | vitest **160 → 175** (9 new v0.1.4 tests + 6 design-system gates); cargo **287 → 289** |

## Request and goal

Issue #22 was left out of v0.1.0 because the S-5 strings module was the only
preparation. The owner asked to implement the four In Progress board tasks
(#22, #24, #38, #10) and ship them in v0.1.4. For #22 the goal is a fully
translated Russian interface alongside English, switchable at runtime.

## What was built

- **`src/i18n.tsx`** — new module with `Locale` (`en`/`ru`), `Language`
  (`system`/`english`/`russian`), `resolveLocale`, an English bundle built
  from the existing `src/strings.ts` exports (so S-5 and the brand gate keep
  working), a complete Russian mirror, `I18nProvider` and `useStrings()`.
  The Russian bundle is structurally checked against English by a test.
- **All components use `useStrings()` / `getStrings()`**: App, DownloadTab,
  HistoryTab, HistoryRow, PreviewCard, usePreview, JobRow, JobThumb,
  QueueList, SettingsTab, history/format.ts. Helper functions that run
  outside React (`JobRow`'s prose helpers, `describeSaveError`,
  `formatWhen`) read `getStrings()` so they follow the current locale.
- **Settings → Interface → Language** (System / English / Русский) persists
  `language` immediately through `set_settings`; App's `onLanguageChanged`
  updates the provider without remounting any tab (rule 3). `resolveLocale`
  follows `navigator.language` for System.
- **Rust settings** (`src-tauri/src/settings.rs`): `Language` enum
  (`system|english|russian`, default `System`), validation in
  `sanitize_and_parse` (invalid value falls back with the one notice), and
  `s3_defaults_table` assertions. `document.documentElement.lang` tracks the
  resolved locale.
- **Tests** (`tests/v014.test.tsx`): key-tree parity EN/RU, initial Russian
  rendering, live switch and persistence. Existing tests stay green because
  the default English resolves to `en`.

## Why it is built this way

Keeping `src/strings.ts` as the English source and wrapping it in
`src/i18n.tsx` preserves the S-5 strings-lint contract (no prose in
components) and `scripts/check-brand.sh` (which greps `strings.ts` and
requires App to import from `./strings`). A React context makes every mounted
tab re-render on a language change, which matters because tabs stay mounted
(rule 3). Backend error sentences stay in Rust (business logic stored in
history verbatim); UI labels, table headings, confirmations and settings
prose are translated.

## What went wrong

- `COLOR_THEME` initially capitalised the theme label (`Color theme: System`)
  while an existing app test and the previous aria-label used the lowercase
  raw value (`Color theme: system`); fixed in `strings.ts` and the RU bundle.
- `SectionId` was typed as `keyof typeof SECTIONS` after the import moved to
  the hook; replaced with the literal union to satisfy strict TypeScript.
- The brand gate allows exactly one old-brand line in `src/strings.ts`; a
  Russian migration banner copy was removed so no second old-brand mention
  appears anywhere.

## Evidence

- `unset ARGV0; npx vitest run` — **175 passed** (12 files).
- `npm run build` — clean (`tsc` + vite).
- `cargo test` — **289 passed**; `cargo clippy --all-targets` clean.
- Tests: `tests/v014.test.tsx` (#22 cases), `tests/design-system.test.ts`.

## How to work with it

Add new UI prose to `src/strings.ts` and mirror it in `src/i18n.tsx`; the
parity test fails when a key is missing on either side. Components must call
`useStrings()` (or `getStrings()` outside render) instead of importing prose
tables directly. The language value lives in settings as `language` with
values `system`, `english` or `russian`.

## Left open

- Backend-produced sentences (error classifier text, history stored
  sentences, health component details) remain English; they are business
  logic/Rust strings and were not part of this UI pass.
- Native Russian proofread of every screen in a running build (the automated
  tests check structure and representative labels; a full live pass is
  listed for manual verification).
