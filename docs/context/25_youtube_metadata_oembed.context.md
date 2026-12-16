# 25 — YouTube metadata oEmbed fallback for titles and thumbnails (#59, #60)

| | |
| --- | --- |
| Iteration | 25 |
| Branch | `fix/v0.1.1-followups` |
| Pull request | [#62](https://github.com/auxfix/winch/pull/62) on `auxfix/winch` — the owner merges |
| Request | issues #59/#60: preview images broken in History and queue rows; downloaded filename falls back to the sanitized URL instead of the metadata title |
| Tests | metadata oEmbed 3, queue title/thumbnail 2, UI thumbnail failure 2 (counts inside cargo 286 / vitest 160) |

## Request and goal

After v0.1.1 the owner reported that YouTube queue rows and history rows had
no thumbnail, and that a downloaded file was named
`https___www.youtube.com_watch_v=...mp4` instead of the video title. Both
values come from the queue's metadata probe; #60 and #59 were investigated
together because they share that root cause.

## What was built

- **Root cause:** after #52 made cookies opt-in, the anonymous yt-dlp
  metadata probe can hit YouTube's bot-check (`Sign in to confirm you're not
  a bot`), returning `Failed` with no JSON. The queue then had no `title`
  (so `title_or_url` fell back to `job.url`) and no `thumbnail_url`, and
  history had no thumbnail to cache. The download itself could still pass,
  so the file downloaded with the URL name.
- **Fallback in `metadata.rs`:** `youtube_oembed_url` (percent-encodes the
  video URL), `OEmbedInfo`, `parse_oembed` (requires `title`, accepts only
  https thumbnails, derives video id from `/vi/<id>/`) and
  `fetch_youtube_oembed` (reqwest blocking, 10 s timeout, proxy-aware,
  best-effort).
- **Wiring in `lib.rs`:** `Host::probe_metadata` uses the oEmbed answer for
  a YouTube link when the normal probe failed/timed out or parsed with an
  empty title and the video is not live. It returns the title, channel,
  video id and https thumbnail as the job `Meta`; all other platforms keep
  the existing failure behavior. The URL fallback remains only when no
  title is available at all.
- **Tests:** metadata URL/parse/reject tests; queue
  `metadata_title_drives_the_output_base` and
  `metadata_title_and_thumbnail_reach_the_job`; vitest History Thumb
  failure-fallback and queue JobThumb failure-fallback regression tests
  alongside the existing successful-path tests.

## Why it is built this way

YouTube's public oEmbed endpoint returns the video title, author and
thumbnail without cookies or yt-dlp, so it recovers exactly the two lost
fields without touching the cookie-free default. It is only a fallback: when
yt-dlp succeeds with a title, nothing changes; non-YouTube platforms never
call it. The request is bounded (10 s) and proxy-aware, and the result still
goes through the existing allowlisted `fetch_thumbnail` door for display.

## What went wrong

- The first queue test compile failed because `Job.title` is
  `Option<String>` and `Job` has no `video_id` field; the assertion was
  corrected to `job.title.as_deref()` and checks `thumbnail_url`/title only.
- A History Thumb failure test initially reused id `job-1`, whose module
  cache entry was populated by the earlier test; it now uses a unique id
  (`job-59`) and creates the rejected promise inside `invoke`, avoiding an
  unhandled rejection before the component called it.
- A compact-screenshot trial showed a blank preview thumbnail briefly after
  metadata arrived; waiting longer showed it loaded and was a timing issue,
  not the oEmbed path.

## Evidence

- Live oEmbed probe on 2026-12-16 for
  `https://www.youtube.com/watch?v=z_NSw3aLWwk` returned
  `title: "ChatGPT Skydive is truly a game changer!"`,
  `author_name: "Maximilian Schwarzmüller"`,
  `thumbnail_url: "https://i.ytimg.com/vi/z_NSw3aLWwk/hqdefault.jpg"` — the
  exact shape the parser test pins.
- `cargo test` 286 passed; `npx vitest run` 160 passed (including the new
  queue/History thumbnail failure tests and filename test).
- The oEmbed parser/URL/reject tests are unit-level; the full branch AppImage
  was not rebuilt and live-downloaded for this iteration (the v0.1.1
  AppImage lacks the fallback). PR/CI evidence is on the PR.

## How to work with it

Keep the fallback inside `Host::probe_metadata`; if a new YouTube URL shape
is needed, extend `fetch_youtube_oembed` and its parser tests. Do not widen
the thumbnail CSP: thumbnails still load only through `fetch_thumbnail` and
its host allowlist. New queue regressions belong in `queue/tests.rs` with a
scripted `Meta`, never the real engine.

## Left open

Live verification of the branch AppImage against a YouTube link that hits
the bot-check is still a manual check; Windows/macOS live tests remain for
the next manual round. Link-preview `fetch_metadata` still uses yt-dlp
directly (owner reported previews working; a bot-checked preview shows the
normal error rather than an oEmbed-only card).
