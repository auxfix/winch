# Platforms — what was verified, when, with which engine

Per P-8: one row per first-class platform with what was actually verified
against the real engine, plus what could NOT be verified from this network.
No personal data — every probe used a public, well-known link and the
bundled engine **read-only** (`--simulate`, nothing downloaded).

| | |
| --- | --- |
| Engine | yt-dlp nightly `2026.12.10.232943` (bundled, used read-only via `--simulate`) |
| Date | 2026-12-12 |
| Network | YouTube and Instagram reachable ONLY through the local socks5h proxy at `127.0.0.1:10808` (passed as `--proxy`); vk.com and rutube.ru answered directly. No proxy was installed or reconfigured. |
| Method | one `--simulate` run per case; stdout/stderr tail recorded verbatim below |

## YouTube

| Case | Result | Evidence |
| --- | --- | --- |
| anonymous video | **verified, works** | `https://www.youtube.com/watch?v=jNQXAC9IVRw` (Me at the zoo) → `[info] jNQXAC9IVRw: Downloading 1 format(s): 395+251`, exit 0. Bot-check passed anonymously through the proxy; the log showed `[youtube] [jsc:deno] Solving JS challenges using deno` and m3u8 metadata downloads. |
| audio-only | **verified, works** | same link with `-f bestaudio` → `Downloading 1 format(s): 251` (opus), exit 0. |
| best quality | **verified, works** | `-f 'bestvideo+bestaudio/best'` → `Downloading 1 format(s): 395+251` (480p+opus merge set for this 2005 upload), exit 0. |
| playlist / channel tab | **verified, works** | `https://www.youtube.com/@NoCopyrightSounds` with `--flat-playlist` → `[download] Finished downloading playlist: NoCopyrightSounds - Shorts` + the main tab, exit 0. A hand-guessed `playlist?list=…` ID returned `YouTube said: The playlist does not exist.` (a *not_found* failure, correctly classifiable). |
| video needing login | **could not verify from this network** — no stable, well-known age-gated/members-only link was available to probe; the auth phrase table keeps the engine's documented bot-check wording plus the walls captured for Instagram/VK below. |

## Instagram

| Case | Result | Evidence |
| --- | --- | --- |
| anonymous video (public post URL) | **verified: login wall** | `https://www.instagram.com/p/CgxzX0ys6_5/` via proxy → `ERROR: [Instagram] CgxzX0ys6_5: Instagram sent an empty media response. Check if this post is accessible in your browser without being logged-in. If it is not, then use --cookies-from-browser or --cookies for the authentication. …` — confirms A-11's `login_expected`: anonymous downloads fail cookie-shaped. The phrases went into the classifier's `auth_required` bucket. |
| profile pages | not probed (extractor `instagram:user` is marked CURRENTLY BROKEN upstream; see the platform's known-limitations text and PR 3) |
| with cookies | **not verifiable** — no Instagram account was available for this run; the A-4 retry chain and cookie-file path are covered by unit tests with fixture output instead. |

**Update 2026-12-16:** a public Reel ([`https://www.instagram.com/reels/DhAefkaTxkj/`](https://www.instagram.com/reels/DhAefkaTxkj/))
was extracted anonymously in ~3–4 s by local yt-dlp `2026.12.10.232943` and
the AppImage-bundled `2026.12.14.235905`, and previewed/downloaded through the
v0.1.1 Linux AppImage (~4 s preview, ~6 s mp3/video) on 2026-12-16. The
2026-12-12 login-wall probe above remains accurate for the restricted post it
used; login-only content still needs cookies (unverified with an account).

## VK

| Case | Result | Evidence |
| --- | --- | --- |
| anonymous video | **could not verify from this network** — VK serves its video catalogs only after login here; scraping a real public video id from `vk.com`/`m.vk.com` produced none anonymously, and no well-known public VK video URL was available to probe. |
| failure shapes (real) | **verified** | `…/video-22822305_456239851` → `ERROR: [vk] Access restricted` (kept in the `auth_required` bucket); a deleted video → `ERROR: [vk] This video has been deleted and is no longer available.` (added to the `not_found` bucket). |
| unreachable proxy (X-6) | **verified** | same link with `--proxy socks5h://127.0.0.1:9` (dead port) → `ERROR: [vk] …: Unable to download JSON metadata: SocksHTTPSConnection(host='vk.com', port=443): Failed to establish a new connection: [Errno 111] Connection refused (caused by TransportError("SocksHTTPSConnection"))` — classified `proxy_error` (NOT a generic network error) via the `SocksHTTPSConnection` marker; test-added verbatim. |

## Rutube

| Case | Result | Evidence |
| --- | --- | --- |
| anonymous video | **verified, works** | `https://rutube.ru/video/9ae8e8a6dc58bdad66190475f9872ecd/` (scraped from the public rutube.ru front page, no login) → `Downloading m3u8 information … Downloading 1 format(s): hls-5500-1`, exit 0, direct connection. |
| missing video | **verified (failure shape)** | a made-up id → `ERROR: [rutube] c585502c7bb34a8fcdd976b221fca292: Unable to download video JSON: HTTP Error 404: Not Found` → `not_found`. |
| login / playlist / audio-only / best quality | **not separately probed** — Rutube never asked for a login on the anonymous probe (consistent with `login_expected: false`); playlist and format variants still ride the generic engine flags verified on YouTube. |

## Classifier updates that came out of the real runs

- `proxy_error` bucket: added `sockshttpsconnection` / `sockshttpconnection`
  (the socks transport markers in the captured failure) — an unreachable
  proxy now reads "The proxy isn't reachable." with the "Check proxy
  settings" action instead of a generic network error (X-6).
- `auth_required` bucket: added the Instagram wall phrases from the real
  output ("empty media response", "without being logged-in") and VK's
  "access restricted".
- `not_found` bucket: added VK's "has been deleted and is no longer
  available".
- All four are pinned by `errors::tests::real_captured_output_maps_to_its_class`.

## What remains open (honest gaps)

- YouTube: a live age-gated/members-only link was not available; the
  bot-check/auth wording for YouTube is from the engine's documented
  behavior, not a fresh capture.
- Instagram/VK with real cookies: no account was available; the
  cookie-failure chain (A-4) is unit-tested with fixture output.
- VK anonymous video: needs an account-held network to produce a link.
