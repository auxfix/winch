# 32 — Neutral legal information for the app repository and landing site

| | |
| --- | --- |
| Iteration | 32 |
| Branch | `fix/instagram-filenames-legal` (app repo) and `docs/legal-pages` (winch-site) |
| Issue | [#65](https://github.com/auxfix/winch/issues/65) — `legal info` |
| Pull request | app [#66](https://github.com/auxfix/winch/pull/66), site [#10](https://github.com/auxfix/winch-site/pull/10) — both merged by the owner: app `c53307d` (2026-12-17, CI [50063797344](https://github.com/auxfix/winch/actions/runs/50063797344) green), site `476dbaa` (live `/legal/` + `/ru/legal/` verified) |
| Commits | app `a6016d6` (+ `522416d` changelog links), site `54b3f2e`; merged in `f8f3b57` (app) and `476dbaa` (site) |
| CI | app run [50053786828](https://github.com/auxfix/winch/actions/runs/50053786828) attempt 2 **success**; site run [50053862386](https://github.com/auxfix/winch-site/actions/runs/50053862386) **success** |
| Tests | cargo **287** (unchanged for this part), vitest **160**; site **40 → 42** |

## Request and goal

The owner asked to implement issue #65: update the landing site, app and
repositories with required legal information without bloating the marketing
part of the UI. Legal information must exist and be accessible but separated
from selling/marketing content — ideally a separate page on the landing site
and a separate Markdown file in the repository. It must be legally aware
enough to count, available in English and Russian on the landing site, and
take local legal specifics into account (Russian wording must avoid anything
that could be read as advertising or promoting organisations banned in
Russia; platform names only in technical context). The issue lists nine
deliverables, from a neutral functionality description and disclaimers to a
complaint-response template and a legal changelog.

## What was built

### App repository

- **`LEGAL.md`** — the standalone legal reference with all nine deliverables
  clearly numbered:
  1. neutral functionality description (3 paragraphs, **94 words**; uses
     "support for downloading media content from popular video platforms and
     social networks", states client-side / no server side, no bypass wording);
  2. universal purpose-and-responsibility disclaimer (**88 words**);
  3. no-server-side / no-logs block (**45 words**);
  4. platform-terms warning (**48 words**);
  5. dependency-licences README template with the four required columns, an
     explanation that the source is open on GitHub, a ready-to-copy table and
     a GPL example row pointing to the FFmpeg source and build repositories
     plus the written offer in `THIRD-PARTY-LICENSES.md`;
  6. exactly three FAQ pairs;
  7. complaint/DMCA response template (**57 words**);
  8. legal-texts changelog template with two example rows;
  9. platform-mention nuance for technical-only use and Russian specifics;
     plus the five-item "What to check before publication" checklist.
- **`LEGAL_CHANGELOG.md`** — date / location / summary / commit table with
  two rows for the 2026-12-17 change and a copyable row template.
- **`README.md`** — added `## About Winch` (the neutral description) and a
  separate `## ⚖️ Legal information` section holding the disclaimer,
  no-server/no-logs block, platform-terms warning, the three FAQ pairs, the
  dependency-licence table (Winch, yt-dlp, FFmpeg/ffprobe, deno) and links to
  `LEGAL.md`, `LEGAL_CHANGELOG.md`, `THIRD-PARTY-LICENSES.md` and the landing
  legal pages; removed "never bypasses a login wall" from the sign-in bullet;
  changed "Knows four platforms" to "Recognises four platforms"; added the
  two legal files to the project layout; updated test counts to 447 total /
  287 Rust.

### Landing site (`auxfix/winch-site`)

- **`src/components/Legal.astro`**, **`src/pages/legal.astro`** and
  **`src/pages/ru/legal.astro`** — dedicated `/legal/` and `/ru/legal/` pages
  with sections for About, Purpose and responsibility, No server side and no
  logs, Platform terms and copyright, FAQ (3 pairs), How platform names are
  used, Dependency licences (table) and Changes to legal texts.
- **`src/lib/i18n.ts`** — full EN/RU legal copy added under a `legal` key;
  `footer.legal` label added. Native Russian text (not word-for-word) covers
  all sections, including the Russian-specific nuance. Home card 2 was
  neutralised ("Platform support" / "Поддержка платформ", removing the
  "first-class" / "как родные" epithets) and the DRM FAQ question was
  reworded to neutral "DRM-protected or paid content" / "с DRM или платной
  подпиской" wording without access-restriction verbs.
- **`src/layouts/Base.astro`** — footer link to `${pageBase}legal/`; the
  marketing home page and header nav were left unchanged.
- **`src/lib/i18n.test.ts`** — added a sanctioned identical-name exception
  for the `FFmpeg / ffprobe` product name and two tests: EN word budgets
  (description ≤120, disclaimer 80–100, no-server 30–50, platform terms
  40–60, exactly 3 FAQ pairs) and neutral wording (no bypass/get-around/
  Russian access-restriction verbs in legal strings). Site tests 40 → **42**.
- **`.pa11yci.json`** — added `/legal/` and `/ru/legal/` so accessibility
  coverage includes the new pages (6 → 8 URLs). **`README.md`** — one bullet
  documenting the separate legal page.

### Project docs

- `AGENTS.md` rule 18 records the legal-text rules (separate from marketing,
  neutral wording, EN/RU parity, changelog rows, word budgets).
- `CONTEXT.md` snapshot, quirks, work log and backlog updated for #64/#65;
  `docs/context/README.md` lists iterations 31 and 32.

## Why it is built this way

The owner wanted legal information separated from the marketing UI, so the
landing site gets its own pages reachable from the footer rather than blocks
inserted into the hero/features/FAQ sections, and the repository gets a
standalone `LEGAL.md` instead of legal prose scattered through the README.
The existing `i18n.test.ts` dictionary-parity gate guarantees the Russian
page cannot drift from the English one; word-budget tests pin the issue's
length limits so future edits cannot silently break them. Platform names are
kept to technical context and marketing epithets removed to satisfy the
Russian-specific concern about promoting banned organisations. `LEGAL.md`
and `LEGAL_CHANGELOG.md` make the project's position auditable and give the
owner ready-to-use templates for complaints and future legal edits.

## What went wrong

1. **i18n parity test failed on the Russian legal table.** `FFmpeg / ffprobe`
   contains a space, so the parity test treated it as untranslated prose.
   Added `.legal.rows[2][0]` to the existing `identicalOk` allowlist (the same
   mechanism already used for the SPDX licence label and the app's "Other
   site" row label) rather than mistranslating a product name.
2. **First draft still used the word "bypass"** in the prohibition text and
   checklist, and "first-class" as an example of an epithet. Reworded to
   "access restrictions"/"paid features" and added a test forbidding the
   bypass/access-restriction verbs in legal strings.
3. **Accessibility check initially missed the new pages.** `npm run
   check:a11y` ran against 6 hard-coded URLs; added both legal URLs to
   `.pa11yci.json`, after which 8/8 URLs pass with zero errors.
4. **Prettier and typecheck** passed after formatting the new component and
   strings; no formatting edits were needed beyond the initial written style.

## Evidence

- Word-count check on `LEGAL.md`: description 94 (limit 120), disclaimer 88
  (limit 80–100), no-server 45 (limit 30–50), platform terms 48 (limit
  40–60), complaint 57 (limit 70); all 9 section headings present.
- Site gates: `npm test` **42 passed** (3 files); `npm run typecheck`
  0 errors; `npm run format:check` clean; `npm run build` 8 pages;
  `npm run check:links` OK (274 hrefs/srcs on 8 pages); `npm run check:html`
  clean; `npm run check:a11y` **8/8 URLs passed**.
- App gates: `npx vitest run` 160 passed; `npm run build` clean; `cargo test`
  287 passed; `cargo clippy --all-targets` clean; `check-brand.sh`,
  `check-context.mjs`, `test-check-context.mjs` green (run before push).
- Issue: https://github.com/auxfix/winch/issues/65
- PRs: app https://github.com/auxfix/winch/pull/66, site https://github.com/auxfix/winch-site/pull/10
- CI: app run 50053786828 attempt 2 success; site run 50053862386 success.

## How to work with it

- Legal text edits touch three places together: `LEGAL.md` + `README.md` in
  the app repo and `src/lib/i18n.ts` (both `en` and `ru`) plus
  `src/components/Legal.astro` in the site repo; add a row to
  `LEGAL_CHANGELOG.md` with date, location, summary and commit link.
- Keep the EN word budgets pinned by `src/lib/i18n.test.ts`; keep exactly
  three FAQ pairs; keep platform names in neutral technical context; write
  Russian copy natively (see the site's i18n tests for parity and untranslated
  leaf detection).
- Run site gates from the site repo with `unset ARGV0;` (`npm test`,
  `npm run typecheck`, `npm run format:check`, `npm run build`,
  `npm run check:links`, `npm run check:html`, `npm run check:a11y`). The
  site's legal pages are `/legal/` and `/ru/legal/`, linked only from the
  footer.
- After the site PR merges, the scheduled Deploy workflow picks up the new
  pages; verify the live `/legal/` and `/ru/legal/` URLs and their language
  switch.

## Left open

- Owner/legal review of the final wording; no lawyer was consulted and the
  texts are plain-language project policy, not a formal legal opinion.
- Live deployment of the site legal pages after the site PR merges (only the
  local build and checks were verified here).
- Manual Windows/macOS GUI testing and a live duplicate-title download for
  #64; the site copy's Russian wording was written natively but not reviewed
  by a native speaker in this run.
