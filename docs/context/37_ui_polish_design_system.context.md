# 37 — UI polish: design tokens, contrast and motion gates, About box

| | |
| --- | --- |
| Iteration | 37 |
| Branch | `feat/v0.1.4-ui-i18n-updates` |
| Issue | [#38](https://github.com/auxfix/winch/issues/38) — PR 10 (ui-polish) was sacrificed: design system, contrast gate, motion rules, About box |
| Pull request | [#69](https://github.com/auxfix/winch/pull/69) on `auxfix/winch` — merged as `ef1193e` |
| Request | the owner, 2026-12-17: implement the In Progress issues and release v0.1.4 |
| Tests | vitest **+6 design-system gates +1 About box test** |

## Request and goal

Issue #38 recorded that v0.1.0's UI-polish PR (U-3 design system, U-4
contrast gate, U-5 motion rules, U-8 About box) was sacrificed. Implement
those requirements and enforce the two CSS rules mechanically.

## What was built

- **U-3 tokens (`src/App.css`, `brand/brand.css`)**: colour tokens already
  existed per theme; added `--space-1…7`, `--radius-xs…pill`,
  `--elevation-1…3`, `--motion-fast/base/slow` (150/180/200 ms), and mapped
  cards, inputs, buttons, tabs and surfaces onto them. Type scale tokens
  live in `brand/brand.css`.
- **U-4 contrast**: adjusted `--text-faint` (dark `#8b93a7`, light `#5f6776`),
  `--accent-contrast` (dark `#14060b`, light `#ffffff`), light `--accent-2`
  (`#c2410c`) and light status tokens so all text tokens pass ≥ 4.5:1 on
  bg/surface/surface-solid/surface-2 (including the composited translucent
  surface). `tests/design-system.test.ts` parses the stylesheet tokens and
  computes WCAG contrast for both themes.
- **U-5 motion**: all transitions now resolve through `--motion-*` tokens
  (180/200 ms); `rise` and `sheen` are one-shot 200 ms; only the spinner
  (`spin`) and indeterminate bar (`slide`) remain infinite; no animated
  `blur`/`backdrop-filter`; the existing `prefers-reduced-motion` block
  stays. The design-system test asserts these rules from `App.css`.
- **U-8 About box (`src/components/AboutDialog.tsx`)**: top-bar “About
  Winch” button opens a dialog with app version (`app_version` command),
  “Powered by yt-dlp `<version>`, FFmpeg, deno” (`engine_version`), links
  to website/issues/releases/third-party licences (through `open_link`),
  the neutral disclaimer, Esc/backdrop close, and localized strings.
- **CSS** for `.topbar-actions`, `.about-*`, `.update-row`,
  `.clipboard-banner`.

## Why it is built this way

The gates parse the real stylesheet rather than hard-coded colour copies,
so changing a token cannot silently break contrast or motion rules. Using
the existing tokens and brand palette avoids a visual redesign; the only
colour changes are the failing contrast pairs. About links go through the
Rust allowlist (see iteration 36) because the frontend has no direct opener
capability for github.com.

## What went wrong

- Initial contrast calculations showed `--text-faint` and white-on-accent
  failed 4.5:1 in both themes; fixed by choosing accessible token values
  (dark accent text is now dark, light accent-2 was darkened).
- The motion gate initially rejected the 0.9 s spinner / 1.2 s indeterminate
  bar; they are the explicit U-5 exceptions and are allowlisted by name
  (`spin`, `slide`) in the test.

## Evidence

- `tests/design-system.test.ts` — **6 passed** (tokens, dark/light contrast,
  transitions, infinite animations, blur/reduced motion).
- `tests/v014.test.tsx` — About box test (version, attribution, links,
  disclaimer, Esc).
- `npx vitest run` **175 passed**; `npm run build` clean.

## How to work with it

Run `npx vitest run tests/design-system.test.ts` after touching CSS tokens.
New transitions must use `var(--motion-*)` with 150–200 ms; new animations
need a one-shot duration and must not use blur/backdrop-filter. About box
text lives in `strings.ts` + `i18n.tsx`; links must be in
`allowed_external_url`.

## Left open

- A full visual pass over every component at all widths in a real windowed
  build (the gates verify tokens and rules; they cannot judge aesthetics).
- The design system uses tokens across the touched surfaces; older legacy
  rules still carry some literal pixel values outside the checked surfaces.
