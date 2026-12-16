//! Output presets (F-1…F-9) and P-7's impersonate wiring support: six
//! presets as data, a pure preset+options → yt-dlp argv function, the
//! toggle-capability table (F-6), the engine-line → phase classifier
//! (F-9) and the MP4-merge-failure rescue (F-3). Everything here is pure
//! and unit-tested without network; the caller (`lib.rs`) wires the argv
//! into the engine run and the MKV retry into its attempt loop.
//!
//! Format-selector conventions (confirmed against the engine's README
//! behavior, `yt-dlp --help | grep -A2 format-sort`, 2026-12-12):
//! the resolution cap is a *sort* cap (`-S res:N`) plus explicit
//! `[height<=N]` filters with an uncapped last-resort branch, so a lower
//! resolution is always chosen over a higher one (F-1) and a source that
//! only offers above-cap streams still downloads instead of failing.
//! "Best available" (resolution `None`) omits both.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    AudioMp3,
    AudioM4a,
    AudioOriginal,
    VideoMp4,
    VideoBest,
    Custom,
}

impl Preset {
    /// The history/UI label (F-8 stores it verbatim).
    pub fn label(self) -> &'static str {
        match self {
            Preset::AudioMp3 => "Audio · MP3",
            Preset::AudioM4a => "Audio · M4A",
            Preset::AudioOriginal => "Audio · original",
            Preset::VideoMp4 => "Video · Universal MP4",
            Preset::VideoBest => "Video · Best quality",
            Preset::Custom => "Custom",
        }
    }

    /// The nominal file extension the preset aims at. `None` when it
    /// depends on what the site offers (Audio · original).
    pub fn nominal_ext(self) -> Option<&'static str> {
        match self {
            Preset::AudioMp3 => Some("mp3"),
            Preset::AudioM4a => Some("m4a"),
            Preset::AudioOriginal => None,
            Preset::VideoMp4 => Some("mp4"),
            // F-3: the default merge target is MP4 (the engine's final
            // output decides the recorded path; the MKV rescue renames)
            Preset::VideoBest => Some("mp4"),
            Preset::Custom => None,
        }
    }
}

/// F-1: the id strings the settings file and the UI carry.
pub fn parse_preset(id: &str) -> Option<Preset> {
    match id {
        "audio-mp3" => Some(Preset::AudioMp3),
        "audio-m4a" => Some(Preset::AudioM4a),
        "audio-original" => Some(Preset::AudioOriginal),
        "video-mp4" => Some(Preset::VideoMp4),
        "video-best" => Some(Preset::VideoBest),
        "custom" => Some(Preset::Custom),
        _ => None,
    }
}

/// The audio-quality selector (F-5): Auto is the engine's default (the
/// flag is omitted), the numbers are CBR kbps applied only by presets
/// that convert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioBitrate {
    Auto,
    K128,
    K192,
    K320,
}

impl AudioBitrate {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" | "" => Some(AudioBitrate::Auto),
            "128" => Some(AudioBitrate::K128),
            "192" => Some(AudioBitrate::K192),
            "320" => Some(AudioBitrate::K320),
            _ => None,
        }
    }

    fn flag(self) -> Option<&'static str> {
        match self {
            AudioBitrate::Auto => None,
            AudioBitrate::K128 => Some("128K"),
            AudioBitrate::K192 => Some("192K"),
            AudioBitrate::K320 => Some("320K"),
        }
    }
}

/// Custom-preset choices (§6.3 table: container, codec preference,
/// resolution, frame-rate cap, HDR policy). The audio codec lives here
/// too because Custom is the one video preset where the user picks it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomFormat {
    /// "mp4" | "mkv" | "webm"; anything else behaves as mkv (accepts
    /// every codec, never refuses a merge).
    pub container: String,
    /// "" (any) | "h264" | "vp9" | "av1"
    pub video_codec: String,
    /// "" (any) | "aac" | "mp3" | "opus"
    pub audio_codec: String,
    pub fps_cap: Option<u32>,
    /// HDR policy: true = only SDR streams (`[dynamic_range=sdr]`).
    pub sdr_only: bool,
}

/// One preset invocation's format choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatOptions {
    /// F-1: maximum resolution in p; None = best available. Never an
    /// upscale: the selector prefers at-or-below-cap and only falls
    /// above the cap when the site offers nothing smaller.
    pub resolution: Option<u32>,
    pub audio_bitrate: AudioBitrate,
    pub embed_metadata: bool,
    pub embed_chapters: bool,
    pub embed_cover: bool,
    pub custom: Option<CustomFormat>,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            resolution: None,
            audio_bitrate: AudioBitrate::Auto,
            embed_metadata: true,
            embed_chapters: true,
            embed_cover: false,
            custom: None,
        }
    }
}

fn height_filter(resolution: Option<u32>) -> String {
    resolution.map(|r| format!("[height<={r}]")).unwrap_or_default()
}

fn codec_filter(kind: &str, codec: &str) -> String {
    match codec {
        "h264" => "[vcodec^=avc1]",
        "vp9" => "[vcodec^=vp9]",
        "av1" => "[vcodec^=av01]",
        "aac" => "[acodec^=mp4a]",
        "mp3" => "[acodec^=mp3]",
        "opus" => "[acodec^=opus]",
        _ if kind == "audio" => "[acodec!=none]",
        _ => "",
    }
    .to_string()
}

/// The `-f` value. Video presets chain: natively compatible pair → any
/// pair at/below the cap → any combined file at/below the cap →
/// uncapped fallback (F-1 with F-4's pre-muxed branches; F-2 lives in
/// which branch sorts first, not in re-encoding — there is no
/// re-encoding flag on video presets).
///
/// The height cap filters the VIDEO branch only: yt-dlp format filters
/// reject formats that lack the field, and audio-only formats have no
/// `height` — a `ba[height<=N]` branch matches nothing on YouTube and the
/// selector fell through to the progressive `b[height<=N]` (360p) on every
/// download. Keep `ba` unfiltered (an audio stream has no resolution cap).
pub fn format_selector(preset: Preset, opts: &FormatOptions) -> Option<String> {
    let cap = height_filter(opts.resolution);
    match preset {
        Preset::AudioMp3 | Preset::AudioM4a | Preset::AudioOriginal => None,
        Preset::VideoMp4 => Some(if opts.resolution.is_some() {
            format!("bv*{cap}+ba/b{cap}/bv*{cap}+ba/b")
        } else {
            "bv*+ba/b".to_string()
        }),
        Preset::VideoBest => Some(if opts.resolution.is_some() {
            format!("bv*{cap}+ba/b{cap}/bv*+ba/b")
        } else {
            "bv*+ba/b".to_string()
        }),
        Preset::Custom => {
            let default_custom = CustomFormat::default();
            let c = opts.custom.as_ref().unwrap_or(&default_custom);
            let v = codec_filter("video", &c.video_codec);
            let a = codec_filter("audio", &c.audio_codec);
            let fps = c
                .fps_cap
                .map(|f| format!("[fps<={f}]"))
                .unwrap_or_default();
            let hdr = if c.sdr_only { "[dynamic_range=sdr]" } else { "" };
            // F-2: a preference, not a filter — the compatible branch
            // sorts first and the uncapped tail keeps the download alive
            Some(format!(
                "bv*{v}{cap}{fps}{hdr}+ba{a}/b{v}{cap}{fps}{hdr}/bv*+ba/b"
            ))
        }
    }
}

/// The `-S` value: the cap (F-1) plus codec preferences so a compatible
/// stream wins ties (Universal MP4's remux-first rule).
pub fn format_sort(preset: Preset, opts: &FormatOptions) -> Option<String> {
    match preset {
        Preset::AudioMp3 | Preset::AudioM4a | Preset::AudioOriginal => None,
        Preset::VideoMp4 => {
            let cap = opts.resolution.map(|r| format!("res:{r},")).unwrap_or_default();
            Some(format!("{cap}vcodec:h264,acodec:aac"))
        }
        Preset::VideoBest => opts.resolution.map(|r| format!("res:{r}")),
        Preset::Custom => {
            let c = opts.custom.as_ref()?;
            let cap = opts.resolution.map(|r| format!("res:{r},")).unwrap_or_default();
            let v = match c.video_codec.as_str() {
                "h264" => "vcodec:h264,",
                "vp9" => "vcodec:vp9,",
                "av1" => "vcodec:av01,",
                _ => "",
            };
            let a = match c.audio_codec.as_str() {
                "aac" => "acodec:aac,",
                "mp3" => "acodec:mp3,",
                "opus" => "acodec:opus,",
                _ => "",
            };
            Some(format!(
                "{cap}{v}{a}{}",
                c.fps_cap.map(|f| format!("fps:{f},")).unwrap_or_default()
            ))
        }
    }
    // a trailing comma from an empty tail section is harmless to yt-dlp,
    // but keep the argv clean anyway
    .map(|s| s.trim_end_matches(',').to_string())
}

/// `--merge-output-format` value; None = leave the engine's default.
fn merge_format(preset: Preset, opts: &FormatOptions) -> Option<&'static str> {
    match preset {
        Preset::VideoMp4 => Some("mp4"),
        // F-3: the default merge target of the video presets is MP4 —
        // Best quality never re-encodes (F-2, stream copy only), so when
        // the streams do not fit MP4 the one-time MKV rescue in
        // `downloader`/`start_download` saves it as MKV with a visible
        // note instead of failing.
        Preset::VideoBest => Some("mp4"),
        Preset::Custom => match opts
            .custom
            .as_ref()
            .map(|c| c.container.as_str())
            .unwrap_or("mkv")
        {
            "mp4" => Some("mp4"),
            "webm" => Some("webm"),
            _ => Some("mkv"),
        },
        _ => None,
    }
}

/// The audio-extraction flags (F-2/F-5). `best` = no conversion ever
/// (Audio · original); m4a remuxes AAC sources and re-encodes only
/// otherwise (engine behavior of `-x --audio-format m4a`).
fn extract_args(preset: Preset, opts: &FormatOptions) -> Vec<String> {
    match preset {
        Preset::AudioMp3 => {
            let mut a = vec!["-x", "--audio-format", "mp3"];
            if let Some(q) = opts.audio_bitrate.flag() {
                // F-5: the bitrate applies only where conversion happens
                a.extend(["--audio-quality", q]);
            }
            a.iter().map(|s| s.to_string()).collect()
        }
        Preset::AudioM4a => {
            let mut a = vec!["-x", "--audio-format", "m4a"];
            if let Some(q) = opts.audio_bitrate.flag() {
                a.extend(["--audio-quality", q]);
            }
            a.iter().map(|s| s.to_string()).collect()
        }
        Preset::AudioOriginal => ["-x", "--audio-format", "best"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        _ => Vec::new(),
    }
}

/// Which post-processing toggles the chosen output cannot honour, each
/// with a one-line reason (F-6). The builder never passes a flag for an
/// unsupported toggle, so a stale remembered setting degrades safely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggle {
    Metadata,
    Chapters,
    Cover,
}

impl Toggle {
    pub fn as_str(self) -> &'static str {
        match self {
            Toggle::Metadata => "metadata",
            Toggle::Chapters => "chapters",
            Toggle::Cover => "cover",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedToggle {
    pub toggle: Toggle,
    pub reason: &'static str,
}

pub fn unsupported_toggles(preset: Preset, opts: &FormatOptions) -> Vec<UnsupportedToggle> {
    let mut out = Vec::new();
    // --embed-chapters rides on container chapters: MP3 has no chapter
    // frame the engine writes, and Audio · original's container is
    // whatever the site offers
    let chapters_ok = !matches!(
        preset,
        Preset::AudioMp3 | Preset::AudioOriginal
    );
    if !chapters_ok {
        out.push(UnsupportedToggle {
            toggle: Toggle::Chapters,
            reason: "This output cannot store chapter markers.",
        });
    }
    // --embed-thumbnail needs a container with cover-art support; WebM
    // has none, and Audio · original's container is unknown up front
    let cover_ok = match preset {
        Preset::AudioOriginal => false,
        Preset::Custom => opts
            .custom
            .as_ref()
            .map(|c| c.container != "webm")
            .unwrap_or(true),
        _ => true,
    };
    if !cover_ok {
        out.push(UnsupportedToggle {
            toggle: Toggle::Cover,
            reason: "WebM cannot store embedded cover art.",
        });
    }
    out
}

fn supported_embed_flags(preset: Preset, opts: &FormatOptions) -> Vec<&'static str> {
    let mut flags = Vec::new();
    let unsupported: Vec<Toggle> = unsupported_toggles(preset, opts)
        .iter()
        .map(|u| u.toggle)
        .collect();
    if opts.embed_metadata && !unsupported.contains(&Toggle::Metadata) {
        flags.push("--embed-metadata");
    }
    if opts.embed_chapters && !unsupported.contains(&Toggle::Chapters) {
        flags.push("--embed-chapters");
    }
    if opts.embed_cover && !unsupported.contains(&Toggle::Cover) {
        flags.push("--embed-thumbnail");
    }
    flags
}

/// The full preset-derived argv block (selector, sort, merge, extract,
/// embed flags) — everything between the connection flags and the URL.
/// Empty for the legacy audio/video modes so `build_args` keeps
/// emitting exactly today's argv when no preset is given.
pub fn build_format_args(preset: Preset, opts: &FormatOptions) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(f) = format_selector(preset, opts) {
        args.extend(["-f".to_string(), f]);
    }
    if let Some(s) = format_sort(preset, opts) {
        args.extend(["-S".to_string(), s]);
    }
    if let Some(m) = merge_format(preset, opts) {
        args.extend(["--merge-output-format".to_string(), m.to_string()]);
    }
    args.extend(extract_args(preset, opts));
    args.extend(
        supported_embed_flags(preset, opts)
            .iter()
            .map(|s| s.to_string()),
    );
    args
}

/// F-8: the exact selector string to store with a history entry — the
/// -f value for video presets, the extraction flags for audio ones.
pub fn selector_string(preset: Preset, opts: &FormatOptions) -> String {
    match format_selector(preset, opts) {
        Some(f) => format!("-f {f}"),
        None => extract_args(preset, opts).join(" "),
    }
}

/// N-7 input: does this preset ever run a conversion? (1.5× vs 1.1×
/// free-space factor.) Universal MP4 can convert when no compatible
/// stream exists, the MP3/M4A presets convert, the rest merge with
/// stream copy or extract without re-encoding.
pub fn preset_converts(preset: Preset) -> bool {
    match preset {
        Preset::AudioMp3 | Preset::AudioM4a | Preset::VideoMp4 => true,
        Preset::AudioOriginal | Preset::VideoBest | Preset::Custom => false,
    }
}

/// F-9: which phase an engine line belongs to — download, merge
/// (`[Merger]`), or converting (every other post-processing tag). The
/// UI renders "Converting" as its own phase from this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobPhase {
    Download,
    Merge,
    Convert,
}

impl JobPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            JobPhase::Download => "download",
            JobPhase::Merge => "merge",
            JobPhase::Convert => "convert",
        }
    }
}

/// Post-processing tags that count as "Converting" (F-9) — everything
/// after the bytes are on disk. `Merger` is its own phase; `Fixup*`
/// tags are container-level post-processing, not downloads.
const CONVERT_TAGS: [&str; 11] = [
    "ExtractAudio",
    "VideoConvert",
    "VideoConvertor",
    "VideoRemux",
    "RecodeVideo",
    "EmbedThumbnail",
    "EmbedSubtitle",
    "Metadata",
    "Chapters",
    "SponsorBlock",
    "Fixup",
];

pub fn classify_phase(line: &str) -> JobPhase {
    let t = line.trim_start();
    let Some(tag) = t.strip_prefix('[') else {
        return JobPhase::Download;
    };
    let Some(end) = tag.find(']') else {
        return JobPhase::Download;
    };
    let tag = &tag[..end];
    if tag == "Merger" {
        return JobPhase::Merge;
    }
    if CONVERT_TAGS.iter().any(|c| tag.starts_with(c)) {
        return JobPhase::Convert;
    }
    JobPhase::Download
}

/// F-3: an MP4 merge that failed because the streams do not fit the
/// container. Matched on the engine's real phrasing; a plain download
/// error must NOT trigger the MKV retry.
pub fn should_retry_mkv(ok: bool, tail: &str) -> bool {
    const MARKERS: [&str; 5] = [
        "unable to merge",
        "could not merge",
        "codec not currently supported in container",
        "could not find tag for codec",
        "can not be stored in an mp4",
    ];
    !ok && {
        let lower = tail.to_lowercase();
        MARKERS.iter().any(|m| lower.contains(m))
    }
}

/// Swap an existing `--merge-output-format mp4` argv pair to `mkv`
/// (the F-3 retry). No-op when there is no mp4 merge in the argv.
pub fn swap_merge_to_mkv(args: &[String]) -> Vec<String> {
    let mut out = args.to_vec();
    if let Some(pos) = out.iter().position(|a| a == "--merge-output-format")
        && let Some(v) = out.get_mut(pos + 1)
        && v == "mp4"
    {
        *v = "mkv".to_string();
    }
    out
}

/// F-3: the one visible note when the rescue fired. Emitted as a Log
/// line and carried on the Finished event as `note`.
pub const MKV_NOTE: &str =
    "Saved as MKV — the requested MP4 container could not hold these streams.";

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(res: Option<u32>) -> FormatOptions {
        FormatOptions {
            resolution: res,
            // the pure-format argv examples run with the toggles off;
            // the toggle argv is asserted by the MP4 example below
            embed_metadata: false,
            embed_chapters: false,
            embed_cover: false,
            ..FormatOptions::default()
        }
    }

    fn mp4_1080() -> FormatOptions {
        FormatOptions {
            resolution: Some(1080),
            embed_metadata: true,
            embed_chapters: true,
            ..FormatOptions::default()
        }
    }

    // --- exact argv for the five required combinations --------------------

    #[test]
    fn argv_audio_mp3_192() {
        let o = FormatOptions { audio_bitrate: AudioBitrate::K192, ..opts(Some(1080)) };
        assert_eq!(
            build_format_args(Preset::AudioMp3, &o),
            ["-x", "--audio-format", "mp3", "--audio-quality", "192K"]
        );
        assert_eq!(selector_string(Preset::AudioMp3, &o), "-x --audio-format mp3 --audio-quality 192K");
        // F-5: Auto omits the flag (engine default)
        let auto = FormatOptions { audio_bitrate: AudioBitrate::Auto, ..opts(None) };
        assert!(!build_format_args(Preset::AudioMp3, &auto).contains(&"--audio-quality".to_string()));
        // F-5 negative: the bitrate never reaches a preset that does not convert
        let best = FormatOptions { audio_bitrate: AudioBitrate::K320, ..opts(None) };
        assert!(!build_format_args(Preset::AudioOriginal, &best).contains(&"192K".to_string()));
    }

    #[test]
    fn argv_audio_original() {
        let o = opts(None);
        assert_eq!(
            build_format_args(Preset::AudioOriginal, &o),
            ["-x", "--audio-format", "best"]
        );
        // no conversion → 1.1× space factor (N-7 input)
        assert!(!preset_converts(Preset::AudioOriginal));
    }

    #[test]
    fn argv_universal_mp4_1080_with_toggles() {
        let args = build_format_args(Preset::VideoMp4, &mp4_1080());
        assert_eq!(
            args,
            [
                "-f",
                "bv*[height<=1080]+ba/b[height<=1080]/bv*[height<=1080]+ba/b",
                "-S",
                "res:1080,vcodec:h264,acodec:aac",
                "--merge-output-format",
                "mp4",
                "--embed-metadata",
                "--embed-chapters",
            ]
        );
        assert_eq!(selector_string(Preset::VideoMp4, &mp4_1080()), "-f bv*[height<=1080]+ba/b[height<=1080]/bv*[height<=1080]+ba/b");
        // F-1: the cap prefers lower, never an upscale — the selector
        // carries explicit height filters and the sort carries the cap
        assert!(args[1].contains("height<=1080"));
        assert!(args[3].starts_with("res:1080"));
    }

    #[test]
    fn capped_selectors_never_height_filter_the_audio_branch() {
        // audio-only formats have no `height`; a filter on `ba` excludes
        // every one of them and drops YouTube downloads to 360p
        for preset in [Preset::VideoMp4, Preset::VideoBest, Preset::Custom] {
            for res in [Some(360), Some(720), Some(1080)] {
                let sel = format_selector(preset, &opts(res)).unwrap();
                assert!(
                    !sel.contains("ba[height"),
                    "{preset:?} {res:?}: {sel}"
                );
            }
        }
    }

    #[test]
    fn argv_best_quality_2160() {
        let args = build_format_args(Preset::VideoBest, &opts(Some(2160)));
        assert_eq!(
            args,
            [
                "-f",
                "bv*[height<=2160]+ba/b[height<=2160]/bv*+ba/b",
                "-S",
                "res:2160",
                // F-3: the video presets' default merge target is MP4;
                // when the streams do not fit, the one-time MKV rescue
                // (swap_merge_to_mkv) saves the download anyway
                "--merge-output-format",
                "mp4",
            ]
        );
        // F-2: Best quality never re-encodes — no conversion flags at all
        assert!(!args.iter().any(|a| a.starts_with('-') && a != "-f" && a != "-S" && a != "--merge-output-format" || a == "-x"));
        assert!(!preset_converts(Preset::VideoBest));
    }

    #[test]
    fn argv_custom_combination() {
        let o = FormatOptions {
            resolution: Some(720),
            audio_bitrate: AudioBitrate::Auto,
            embed_metadata: true,
            embed_chapters: false,
            embed_cover: true,
            custom: Some(CustomFormat {
                container: "webm".into(),
                video_codec: "vp9".into(),
                audio_codec: "opus".into(),
                fps_cap: Some(60),
                sdr_only: true,
            }),
        };
        assert_eq!(
            build_format_args(Preset::Custom, &o),
            [
                "-f",
                "bv*[vcodec^=vp9][height<=720][fps<=60][dynamic_range=sdr]+ba[acodec^=opus]/b[vcodec^=vp9][height<=720][fps<=60][dynamic_range=sdr]/bv*+ba/b",
                "-S",
                "res:720,vcodec:vp9,acodec:opus,fps:60",
                "--merge-output-format",
                "webm",
                "--embed-metadata",
            ]
        );
    }

    // --- F-1: best available and cap-preferred fallbacks ------------------

    #[test]
    fn best_available_omits_cap_and_sort() {
        let args = build_format_args(Preset::VideoBest, &opts(None));
        // F-3: the video presets' default merge target is MP4 (the MKV
        // rescue covers incompatible streams)
        assert_eq!(
            args,
            ["-f", "bv*+ba/b", "--merge-output-format", "mp4"]
        );
        let mp4 = build_format_args(Preset::VideoMp4, &opts(None));
        assert_eq!(mp4[3], "vcodec:h264,acodec:aac");
    }

    #[test]
    fn resolution_is_a_cap_never_an_upscale() {
        // 720p cap on a preset that defaults higher: the filters and the
        // sort both say 720, and there is no upscale anywhere
        let args = build_format_args(Preset::VideoBest, &opts(Some(720)));
        assert!(args[1].contains("height<=720"));
        assert_eq!(args[3], "res:720");
        // F-1 negative: "Best available" carries neither filter nor cap
        assert!(!build_format_args(Preset::VideoBest, &opts(None))[1].contains("height<="));
    }

    // --- F-4: pre-muxed single files --------------------------------------

    #[test]
    fn single_file_fallback_branches_exist() {
        let f = format_selector(Preset::VideoBest, &opts(Some(480))).unwrap();
        // `b…` branches = pre-muxed single files when the site offers
        // nothing else (F-4)
        assert!(f.contains("/b[height<=480]/"));
        let mp4 = format_selector(Preset::VideoMp4, &opts(None)).unwrap();
        // the trailing /b branch = a pre-muxed single file (F-4)
        assert!(mp4.ends_with("/b"));
    }

    // --- F-6: toggle capability -------------------------------------------

    #[test]
    fn unsupported_toggles_carry_reasons() {
        let mut webm = FormatOptions {
            custom: Some(CustomFormat {
                container: "webm".into(),
                ..CustomFormat::default()
            }),
            ..opts(None)
        };
        // F-6 positive: MP4 honors every video toggle
        assert!(unsupported_toggles(Preset::VideoMp4, &mp4_1080()).is_empty());
        // F-6 negative: WebM cannot hold a cover; MP3 cannot hold chapters
        webm.embed_cover = true;
        let unsup = unsupported_toggles(Preset::Custom, &webm);
        assert!(unsup.iter().any(|u| u.toggle == Toggle::Cover));
        // the wire form the UI disables toggles by
        assert_eq!(Toggle::Cover.as_str(), "cover");
        assert_eq!(Toggle::Metadata.as_str(), "metadata");
        assert!(unsupported_toggles(Preset::AudioMp3, &opts(None))
            .iter()
            .any(|u| u.toggle == Toggle::Chapters));
        // the builder drops the flag for an unsupported toggle
        assert!(!build_format_args(Preset::Custom, &webm).contains(&"--embed-thumbnail".to_string()));
        assert!(!build_format_args(Preset::AudioMp3, &opts(None))
            .contains(&"--embed-chapters".to_string()));
    }

    // --- F-3: the MKV rescue ----------------------------------------------

    #[test]
    fn mkv_retry_on_container_refusal_only() {
        let tail = "ERROR: Postprocessing: unable to merge; target container 'mp4' refused the streams";
        assert!(should_retry_mkv(false, tail));
        assert!(should_retry_mkv(
            false,
            "ERROR: Could not find tag for codec vp9 in stream #0, codec not currently supported in container"
        ));
        // negative: a plain network failure must not trigger the rescue
        assert!(!should_retry_mkv(false, "ERROR: unable to download video data: HTTP Error 403"));
        // negative: a successful run is never retried
        assert!(!should_retry_mkv(true, tail));
    }

    #[test]
    fn swap_merge_to_mkv_rewrites_only_the_mp4_pair() {
        let args = build_format_args(Preset::VideoMp4, &mp4_1080());
        let swapped = swap_merge_to_mkv(&args);
        let i = swapped.iter().position(|a| a == "--merge-output-format").unwrap();
        assert_eq!(swapped[i + 1], "mkv");
        // negative: no merge flag → unchanged (an audio preset has none;
        // since F-3 Best quality also carries an mp4 pair and is swappable)
        let audio = build_format_args(Preset::AudioMp3, &opts(None));
        assert_eq!(swap_merge_to_mkv(&audio), audio);
    }

    // --- F-9: phase classification ----------------------------------------

    #[test]
    fn phases_are_classified_from_engine_lines() {
        assert_eq!(classify_phase("[download]  42.1% of 10MiB"), JobPhase::Download);
        assert_eq!(classify_phase("[Merger] Merging formats into \"a.mp4\""), JobPhase::Merge);
        assert_eq!(classify_phase("[ExtractAudio] Destination: a.mp3"), JobPhase::Convert);
        assert_eq!(classify_phase("[VideoConvert] Converting video"), JobPhase::Convert);
        assert_eq!(classify_phase("[EmbedThumbnail] oEmbed"), JobPhase::Convert);
        assert_eq!(classify_phase("[FixupM4a] Correcting container"), JobPhase::Convert);
        // negative: narrative and unknown tags stay download
        assert_eq!(classify_phase("some random line"), JobPhase::Download);
        assert_eq!(classify_phase("[youtube] abc: fetching player"), JobPhase::Download);
    }

    // --- P-7 support surface ----------------------------------------------

    #[test]
    fn every_preset_option_keeps_audio_branches_free_of_height_filters() {
        // #43 invariant across every preset × resolution × bitrate: a cap
        // may filter video branches, never an audio-only branch, and the
        // selector must stay non-empty for every preset.
        let presets = [
            Preset::AudioMp3,
            Preset::AudioM4a,
            Preset::AudioOriginal,
            Preset::VideoMp4,
            Preset::VideoBest,
            Preset::Custom,
        ];
        let resolutions = [None, Some(144), Some(720), Some(1080), Some(2160), Some(4320)];
        let bitrates = [
            AudioBitrate::Auto,
            AudioBitrate::K128,
            AudioBitrate::K192,
            AudioBitrate::K320,
        ];
        let customs = [
            None,
            Some(CustomFormat {
                container: "mp4".into(),
                video_codec: "h264".into(),
                audio_codec: "aac".into(),
                fps_cap: Some(30),
                sdr_only: true,
            }),
            Some(CustomFormat {
                container: "webm".into(),
                video_codec: "av1".into(),
                audio_codec: "opus".into(),
                fps_cap: None,
                sdr_only: false,
            }),
        ];
        for preset in presets {
            for resolution in resolutions {
                for audio_bitrate in bitrates {
                    for custom in &customs {
                        let opts = FormatOptions {
                            resolution,
                            audio_bitrate,
                            embed_metadata: true,
                            embed_chapters: true,
                            embed_cover: true,
                            custom: custom.clone(),
                        };
                        let selector = selector_string(preset, &opts);
                        assert!(!selector.is_empty(), "{preset:?} has a selector");
                        let is_audio = matches!(
                            preset,
                            Preset::AudioMp3 | Preset::AudioM4a | Preset::AudioOriginal
                        );
                        if is_audio {
                            assert!(!selector.contains("[height<="), "{preset:?} never caps audio");
                        }
                        for branch in selector.split('/') {
                            let audio_only = branch.starts_with("ba")
                                || branch.starts_with("bestaudio")
                                || branch.starts_with("a[");
                            if audio_only {
                                assert!(
                                    !branch.contains("[height<="),
                                    "{preset:?} {resolution:?}: audio branch was height-filtered: {selector}"
                                );
                            }
                        }
                        if resolution.is_none() {
                            assert!(
                                !selector.contains("[height<="),
                                "{preset:?}: best-available omits caps: {selector}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_preset_id_parses_and_labels() {
        // the ids the settings UI and the remembered-preset store use
        const IDS: [&str; 6] = [
            "audio-mp3",
            "audio-m4a",
            "audio-original",
            "video-mp4",
            "video-best",
            "custom",
        ];
        for id in IDS {
            let p = parse_preset(id).expect("preset id parses");
            assert!(!p.label().is_empty());
        }
        assert_eq!(parse_preset("nope"), None);
    }
}
