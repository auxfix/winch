This directory holds the engine binaries (yt-dlp, ffmpeg, ffprobe, deno),
fetched per build OS by scripts/fetch-engine.sh. They are gitignored — this
README exists so the `engine/*` resource glob in tauri.conf.json always
matches, letting `cargo test` / `tauri dev` / CI run on a fresh clone without
the ~500 MB fetch. Never commit the binaries themselves.
