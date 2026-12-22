// User-visible strings of the app shell (S-5: components carry no prose;
// later PRs move the remaining strings in here). scripts/check-brand.sh
// verifies the brand values against brand/brand.json — change them together.

export const BRAND_NAME = "Winch";
export const TAGLINE = "Pull videos in. Keep them.";
export const FOOTER = "Winch · Powered by yt-dlp";

// One-time banner after importing a 0.0.x install's settings and history.
export function migrationBanner(downloads: number): string {
  return `Imported your settings and ${downloads} downloads from yt-ui`;
}

// Download tab (PR 3: platform badge and invalid-link hint, P-4).
export const URL_PLACEHOLDER =
  "Paste a link — YouTube, Instagram, VK, Rutube or any other site";
export const NOT_A_LINK_HINT = "That doesn't look like a link";

// Settings sections (S-3).
export const SECTIONS = {
  downloads: "Downloads",
  output: "Output",
  authorization: "Authorization",
  network: "Network",
  interface: "Interface",
  engine: "Engine",
  advanced: "Advanced",
} as const;

export const SETTINGS_LABELS = {
  savePath: "Save path",
  browse: "Browse…",
  theme: "Theme",
  themeSystem: "System",
  themeLight: "Light",
  themeDark: "Dark",
  engine: "Engine",
  enginePlaceholder: "auto — bundled or nightly-updated",
  engineClear: "Clear",
  updateEngine: "Update engine",
  updatingEngine: "Updating…",
  reset: "Reset to defaults",
  resetConfirm: (section: string) => `Reset the ${section} settings to their defaults?`,
  laterHint: "More options arrive in a later update.",
  language: "Language",
  languageSystem: "System",
  languageEnglish: "English",
  languageRussian: "Русский",
  clipboardWatcher: "Watch clipboard for links",
  clipboardWatcherHint:
    "When Winch is open, a copied link offers a quick preview — nothing downloads by itself.",
} as const;

// --- Downloads section (N-1…N-2, PR 5) ----------------------------------------

export const TEMPLATE_LABELS = {
  template: "Filename template",
  quickChoices: "One-click templates",
  example: (name: string) => `Example: ${name}`,
  invalidToken: (valid: string) => `Unknown token — valid tokens: ${valid}`,
  subfolders: "Sort into platform subfolders",
};

// N-1: the eight valid template tokens.
export const TEMPLATE_TOKENS = [
  "title",
  "channel",
  "platform",
  "quality",
  "year",
  "date",
  "index",
  "id",
] as const;

// N-1: the three one-click choices ({title} is the default).
export const TEMPLATE_PRESETS = [
  { id: "title", label: "Title", template: "{title}" },
  { id: "title-quality", label: "Title [quality]", template: "{title} [{quality}]" },
  { id: "channel-title", label: "Channel — Title", template: "{channel} - {title}" },
] as const;

// Sample values for the live template example (N-1). Rendered in TS
// token-for-token like the backend's filenames::render.
export const TEMPLATE_SAMPLE: Record<(typeof TEMPLATE_TOKENS)[number], string> = {
  title: "Big jump over the creek",
  channel: "Outdoors Lab",
  platform: "YouTube",
  quality: "1080p",
  year: "2026",
  date: "2026-12-12",
  index: "1",
  id: "dQw4w9WgXcQ",
};

// Substitute every known {token}; unknown ones stay so the error hint can
// point at them.
export function renderTemplateExample(template: string): string {
  return template.replace(/\{[^{}]*\}/g, (token) => {
    const name = token.slice(1, -1) as (typeof TEMPLATE_TOKENS)[number];
    return TEMPLATE_SAMPLE[name] ?? token;
  });
}

// The unknown tokens in a template (N-1: an error listing the valid ones).
export function unknownTemplateTokens(template: string): string[] {
  const known = new Set<string>(TEMPLATE_TOKENS);
  const found = template.match(/\{[^{}]*\}/g) ?? [];
  return found
    .map((t) => t.slice(1, -1))
    .filter((name) => !known.has(name));
}

// --- Output section (F-1…F-6, PR 5) ---------------------------------------------

// Mirrors presets::Preset::label in src-tauri (F-8 stores these verbatim).
export const PRESET_OPTIONS = [
  { id: "audio-mp3", label: "Audio · MP3" },
  { id: "audio-m4a", label: "Audio · M4A" },
  { id: "audio-original", label: "Audio · original" },
  { id: "video-mp4", label: "Video · Universal MP4" },
  { id: "video-best", label: "Video · Best quality" },
  { id: "custom", label: "Custom" },
] as const;

// F-5: exactly the presets that convert (and take --audio-quality).
export const AUDIO_QUALITY_PRESETS = ["audio-mp3", "audio-m4a"];

// F-1 defaults: Universal MP4 at 1080p, Best quality at 2160p. Applied
// when the remembered preset changes; other presets keep the choice.
export const PRESET_DEFAULT_RESOLUTION: Record<string, number> = {
  "video-mp4": 1080,
  "video-best": 2160,
};

export const RESOLUTION_OPTIONS = [
  { value: 0, label: "Best available" },
  { value: 360, label: "360p" },
  { value: 480, label: "480p" },
  { value: 720, label: "720p" },
  { value: 1080, label: "1080p" },
  { value: 2160, label: "2160p (4K)" },
  { value: 4320, label: "4320p (8K)" },
] as const;

export const CONTAINER_OPTIONS = [
  { value: "mp4", label: "MP4" },
  { value: "webm", label: "WebM" },
  { value: "mkv", label: "MKV" },
] as const;

export const VIDEO_CODEC_OPTIONS = [
  { value: "", label: "Best available" },
  { value: "h264", label: "H.264" },
  { value: "vp9", label: "VP9" },
  { value: "av1", label: "AV1" },
] as const;

export const AUDIO_CODEC_OPTIONS = [
  { value: "", label: "Best available" },
  { value: "aac", label: "AAC" },
  { value: "mp3", label: "MP3" },
  { value: "opus", label: "Opus" },
] as const;

export const FPS_CAP_OPTIONS = [
  { value: 0, label: "No cap" },
  { value: 24, label: "24 fps" },
  { value: 30, label: "30 fps" },
  { value: 60, label: "60 fps" },
] as const;

export const OUTPUT_LABELS = {
  preset: "Preset",
  resolution: "Resolution",
  audioQuality: "Audio quality",
  audioAuto: "Auto",
  audioKbps: (kbps: number) => `${kbps} kbps`,
  embedMetadata: "Embed metadata",
  embedChapters: "Embed chapters",
  embedCover: "Embed cover",
  customHint: "Applied when the Custom preset is selected.",
  container: "Container",
  videoCodec: "Video codec",
  audioCodec: "Audio codec",
  fpsCap: "Frame-rate cap",
  sdrOnly: "SDR only (no HDR)",
} as const;

// --- Download outcomes (N-6, N-7, F-9, M-6; PR 5) -------------------------------

// F-9: the engine phases the backend tags every progress/log line with.
export const PHASE_LABELS: Record<string, string> = {
  download: "Downloading",
  merge: "Merging",
  convert: "Converting",
};

// N-6: the folder check refused to start the job.
export const FOLDER_PROMPT = {
  message: "The download folder is missing or not writable.",
  action: "Choose a download folder",
} as const;

// N-7: the disk-space gate. The message itself ("Needs about 2.1 GB,
// 1.4 GB free") comes from the backend, formatted there.
export const SPACE_PROMPT = {
  continueAnyway: "Continue anyway",
  cancel: "Cancel",
} as const;

// --- Authorization (A-1…A-11) -------------------------------------------------

export const AUTH_LABELS = {
  source: "Cookie source",
  cookiesFile: "Cookies file",
  sourceDefault: "Same as other sites",
  sourceBrowser: "Chrome cookies",
  sourceFile: "cookies.txt file",
  sourceNone: "None — download without cookies",
  // A-9 chips, computed locally only
  chipNoLogin: "No login needed",
  chipBrowser: (browser: string) => `Browser: ${browser}`,
  chipFileOk: "cookies.txt — valid",
  chipFileBad: (reason: string) => `Check this file (${reason})`,
  // A-11: login expected and nothing configured
  chipLoginExpected: (platform: string) =>
    `${platform} usually needs a login — add a cookies.txt file`,
  // A-6 warnings, non-blocking
  warnWrongFile: "This looks like the wrong file.",
  warnExpired: "Cookies may have expired — export again.",
  // A-10
  howTo: "How do I get cookies.txt?",
  hint:
    "No cookies are used by default. If a site asks you to sign in, choose Chrome cookies (close Chrome first) or a cookies.txt file; if a browser store is locked, downloads retry once without cookies.",
} as const;

// A-5 refusal reasons (backend returns the key, this maps it to prose).
export const COOKIE_REASONS: Record<string, string> = {
  file_missing: "file not found",
  file_not_readable: "file is not readable",
  file_empty: "file is empty",
  file_not_netscape: "not a cookies.txt (Netscape) file",
};

// Display names for the Authorization/Network rows; the backend profile
// table is the source of truth (identical strings), this covers the
// dev/no-backend double where auth_status resolves to nothing.
export const PLATFORM_NAMES: Record<string, string> = {
  youtube: "YouTube",
  instagram: "Instagram",
  vk: "VK",
  rutube: "Rutube",
  other: "Other site",
};

// --- Network (X-1…X-6) ----------------------------------------------------------

export const NETWORK_LABELS = {
  proxy: "Proxy",
  proxyPlaceholder: "empty = direct · http(s):// or socks5(h)://host:port",
  override: (platform: string) => `${platform} proxy override`,
  overridePlaceholder: "uses the global proxy",
  masked: (masked: string) => `Will be used as ${masked}`,
  testConnection: "Test connection",
  testing: "Testing…",
  works: (ms: number) => `Proxy works (${ms} ms)`,
  directWorks: (ms: number) => `Direct connection works (${ms} ms)`,
  checkProxy: "The proxy isn't reachable. Check proxy settings.",
  networkProblem: "Network problem — the proxy answered or the target refused.",
  invalid: (reason: string) => `That proxy address was refused: ${reason}`,
};

export const PROXY_REASONS: Record<string, string> = {
  proxy_bad_scheme: "the scheme must be http, https, socks5 or socks5h",
  proxy_bad_host: "a host is missing",
  proxy_bad_port: "the port must be a number from 1 to 65535",
};

// --- Error classification (E-1…E-3) ---------------------------------------------

// The plain sentences come from the Rust classifier (business logic, stored
// in history verbatim); this table carries the at-most-one primary action
// label per class. "update_engine" doubles as the E-3 extra offer.
export const ERROR_ACTIONS: Record<string, string> = {
  choose_folder: "Choose another folder",
  shorten_name: "Shorten the name template",
  check_proxy: "Check proxy settings",
  add_cookies: "Add cookies.txt",
  setup_proxy: "Set up a proxy",
  update_engine: "Update engine",
  open_settings: "Open settings",
  retry: "Retry",
};

// A-4: the failure banner for cookie-shaped failures.
export const COOKIE_BANNER = {
  text: "Cookies didn't work for this download. Close Chrome and retry, or pick your cookies.txt (exported once, stored and reused).",
  pick: "Pick cookies.txt",
};

// E-1: the raw engine output sits collapsed under this heading.
export const TECHNICAL_DETAILS = "Technical details";

// E-3: the Update-engine offer for old engines (shown next to the primary
// action when the engine build is older than 14 days).
export const STALE_ENGINE_HINT = "Your engine is older than 14 days — updating may fix this.";

// One-time, non-blocking notice when a settings value was invalid and fell
// back to its default (S-1).
export const SETTINGS_NOTICE = "Some settings had invalid values and were reset to their defaults.";

// --- Queue UI (Q-2…Q-14, Q-10/Q-11, U-6; PR 8) ----------------------------------

export const QUEUE = {
  addBtn: "Add to queue",
  stateLabels: {
    queued: "Queued",
    preparing: "Starting",
    downloading: "Downloading",
    postprocessing: "Processing",
    paused: "Paused",
    completed: "Completed",
    failed: "Failed",
    cancelled: "Cancelled",
  },
  // hold reasons → prose (the platform name comes from the job)
  holdWaiting: (platform: string) => `waiting for another ${platform} download`,
  holdRecovered: "will stay paused until you resume it",
  holdFolder: "The download folder is missing or not writable.",
  resume: "Resume",
  pause: "Pause",
  cancel: "Cancel",
  retry: "Retry",
  dismiss: "Dismiss",
  open: "Open",
  restartFromScratch: "Restart from scratch",
  showInFolder: "Show in folder",
  copyPath: "Copy file path",
  jobMenu: "More actions",
  noHandler: "No app is registered to open this file.",
  retryCountdown: (secs: number, attempt: number, total: number) =>
    `Retrying in ${secs} s (${attempt} of ${total})`,
  needsSpace: {
    title: "Not enough space on the disk.",
    continueAnyway: "Continue anyway",
    cancel: "Cancel",
  },
  cancelConfirm: {
    title: "Cancel this download?",
    confirm: "Cancel download",
    keep: "Keep downloading",
  },
  restartBanner: (n: number) =>
    `${n} ${n === 1 ? "download was" : "downloads were"} paused — Resume all`,
  resumeAll: "Resume all",
  batchHeader: (title: string, done: number, total: number) =>
    `Playlist: ${title} (${done} of ${total})`,
  quitDialog: {
    title: (n: number) =>
      `Quit? ${n} ${n === 1 ? "download" : "downloads"} will be paused and can be resumed next time.`,
    quit: "Quit",
    stay: "Stay",
  },
  // U-6: every icon button has an accessible label AND a tooltip
  tip: {
    pause: "Pause this download",
    resume: "Resume this download",
    cancel: "Cancel this download",
    retry: "Retry this download",
    menu: "More actions",
    dismiss: "Remove from the list",
    open: "Open the downloaded file",
  },
  bytesOf: (done: string, total: string | null) =>
    total ? `${done} of ${total}` : done,
  engineLog: "Engine log",
  eta: "ETA",
  starting: "starting…",
} as const;

// --- Download tab layout (U-2) and the link preview (M-1…M-9) --------------
export const DOWNLOAD = {
  urlField: "URL",
  pasteBtn: "Paste",
  pasteTip: "Paste a link from the clipboard",
  fetchBtn: "Fetch",
  fetching: "Fetching…",
  modeLabel: "Format",
  resolutionLabel: "Resolution",
  mp3: "mp3",
  video: "video",
  blockedPreflight: "Fix the missing components above to enable downloading.",
  emptyTitle: "Three steps to a download",
  steps: ["Paste a link.", "Choose a format.", "Add it to the queue."],
} as const;

// The preview card (M-3, M-4, M-5, M-6, M-8, A-11).
export const PREVIEW = {
  thumbAlt: "Thumbnail",
  skeleton: "Loading preview…",
  kindLabels: {
    video: "Video",
    audio: "Audio only",
    playlist: "Playlist",
    live: "Live",
  } as Record<string, string>,
  liveRefusal: "Live streams aren't supported yet",
  bestAvailable: (h: number) => `${h}p — best available`,
  loginWarning: (platform: string) =>
    `${platform} usually requires a login — set up a cookie source in Settings, or the download may fail.`,
  playlistLoaded: (loaded: number, total: number) =>
    `${loaded} of ${total} entries loaded`,
  selectAll: "Select all",
  selectNone: "Select none",
  selectedCount: (n: number, m: number) => `${n} of ${m} selected`,
  bigPlaylist:
    "This playlist has more than 200 entries — adding them all takes a while and fills the queue.",
  addSelected: (n: number) => `Add ${n} to queue`,
  retryFetch: "Try again",
  timeout: "The link took too long to preview.",
  duration: "Duration",
} as const;

// --- S-5: shell, history and engine prose moved out of the components -----
export const SHELL = {
  sections: "Sections",
  dismiss: "Dismiss",
  missingTitle: "Missing components",
  missingHint:
    "Downloads are disabled until this is fixed. Fetch the engine set with",
  missingHintTail:
    ", point Settings → Engine at a working binary, or use Update engine there.",
  recheck: "Recheck",
} as const;

export const HISTORY_EMPTY = {
  loading: "Loading…",
  empty: "No downloads yet",
} as const;

// --- History tab (H-4…H-11, L-1…L-5; PR 9) ---------------------------------------

export const HISTORY = {
  searchPlaceholder: "Search title, channel or link",
  searchLabel: "Search history",
  platformFilter: "Filter by platform",
  statusFilter: "Filter by status",
  kindFilter: "Filter by type",
  sortLabel: "Sort",
  allPlatforms: "All platforms",
  allStatuses: "All statuses",
  allKinds: "Audio and video",
  kindAudio: "Audio",
  kindVideo: "Video",
  sortNewest: "Newest first",
  sortOldest: "Oldest first",
  sortLargest: "Largest first",
  sortTitle: "Title A–Z",
  chipRemove: (label: string) => `Remove the ${label} filter`,
  nothingMatches: "Nothing matches the search and filters",
  showMore: "Show more",
  selectAll: "Select all on this page",
  selectRow: (title: string) => `Select ${title}`,
  selected: (n: number) => `${n} selected`,
  removeSelected: "Remove selected",
  removeFailed: "Remove all failed",
  clear: "Clear history",
  open: "Open",
  showInFolder: "Show in folder",
  copyLink: "Copy link",
  copyPath: "Copy file path",
  downloadAgain: "Download again",
  redownload: "Re-download",
  remove: "Remove from history",
  deleteFile: "Delete file and remove",
  fileMissing: "File missing",
  menu: "More actions",
  noHandler: "No app is registered to open this file.",
} as const;

// H-8: every removal asks first, and the bulk texts say that only the
// records go — the files stay on disk.
export const HISTORY_CONFIRM = {
  removeOne: {
    title: "Remove this entry from history? The file stays on disk.",
    confirm: "Remove",
    cancel: "Keep",
  },
  removeSelected: (n: number) =>
    `Remove ${n} ${n === 1 ? "entry" : "entries"} from history? Only the records go — the files stay on disk.`,
  removeFailed: {
    title:
      "Remove every failed entry from history? Only the records go — the files stay on disk.",
    confirm: "Remove failed",
    cancel: "Keep",
  },
  clear: (n: number) =>
    `Clear the history? All ${n} records are removed from the list — the files stay on disk.`,
  clearConfirm: "Clear history",
  deleteFile: {
    title: "Delete the file and remove this entry from history?",
    trash: "Move to trash",
    permanentMore: "Delete permanently…",
    cancel: "Keep",
  },
  deletePermanent: (name: string) =>
    `Delete “${name}” permanently? This can't be undone.`,
  deletePermanentConfirm: "Delete permanently",
} as const;

// The typed `delete_history_file` outcomes (H-8) → prose. `fileMissing`
// means the file is already gone — the row then offers Remove instead.
export const HISTORY_DELETE_ERRORS: Record<string, string> = {
  entryNotFound: "This entry is no longer in the history.",
  noFile: "This entry has no file to delete.",
  fileMissing: "The file is already gone — remove the record instead.",
  noTrash:
    "This system has no trash. Nothing was deleted — use “Delete permanently” to remove the file for good.",
  confirmationRequired: "The permanent deletion needs its second confirmation.",
  deleteFailed: "Deleting the file failed.",
};

// Relative-time words for the history rows (H-4: fresh entries read
// "12 min ago", older ones an absolute date — see history/format.ts).
export const TIME_REL = {
  justNow: "just now",
  minutes: (n: number) => `${n} min ago`,
  hours: (n: number) => `${n} h ago`,
  yesterday: "yesterday",
  days: (n: number) => `${n} days ago`,
} as const;

export const ENGINE_HINTS = {
  browseSavePath: "Browse save path",
  browseEngine: "Browse engine",
  clearEngine: "Clear engine",
  engineLabel: "Engine:",
  updateFailed: (msg: string) => `Engine update failed: ${msg}`,
  saveFailed: (msg: string) => `Save failed: ${msg}`,
} as const;

// #80/#81: the typed "Update engine" failures (`errors::UpdateError` on the
// Rust side) → prose. Every key is the wire `error` tag; the RU mirror
// lives in src/i18n.tsx with the same key tree.
export const ENGINE_UPDATE_ERRORS: Record<string, string> = {
  timeout:
    "The update server did not respond in time. Check your connection and try again.",
  connection:
    "Could not reach the update server. Check your connection and try again.",
  checksumMismatch:
    "The downloaded engine did not match the published checksum. The previous engine was kept.",
  checksumMissing:
    "The published checksum file has no entry for this engine build. The previous engine was kept.",
  checksumMalformed:
    "The published checksum file could not be read. The previous engine was kept.",
  checksumUnavailable:
    "This engine release publishes no checksum file, so the update was refused.",
  noAsset: "No engine update is available for this system.",
  httpStatus: "The update server refused the request. Try again later.",
  verificationFailed:
    "The downloaded engine failed verification. The previous engine was kept.",
  io: "The engine update could not be saved to disk.",
  other: "The engine update failed.",
};

// bytes → "1.4 GB" (row sizes; the backend formats the N-7 prompt itself)
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = bytes;
  let u = 0;
  while (v >= 1024 && u < units.length - 1) {
    v /= 1024;
    u += 1;
  }
  const rounded = v >= 100 ? Math.round(v) : Math.round(v * 10) / 10;
  return `${rounded} ${units[u]}`;
}

// Theme vocabulary shared by the shell toggle and the settings section.
export type Theme = "system" | "light" | "dark";
export const THEME_ORDER: Theme[] = ["system", "light", "dark"];
export function themeLabel(theme: Theme): string {
  return {
    system: SETTINGS_LABELS.themeSystem,
    light: SETTINGS_LABELS.themeLight,
    dark: SETTINGS_LABELS.themeDark,
  }[theme];
}

// --- v0.1.4: translated shell, clipboard watcher, updates and About ---------
export const TABS = {
  download: "Download",
  history: "History",
  settings: "Settings",
} as const;

export const COLOR_THEME = (theme: Theme): string => `Color theme: ${theme}`;


// Clipboard watcher (#10): optional, off by default, never downloads alone.
export const CLIPBOARD = {
  offer: (link: string) => `Link copied: ${link}`,
  preview: "Preview",
  dismiss: "Dismiss",
} as const;

// Update check (#24): only ever runs on an explicit click.
export const UPDATE = {
  check: "Check for updates",
  checking: "Checking…",
  upToDate: (version: string) => `You have the latest version (v${version}).`,
  available: (version: string) => `Winch v${version} is available.`,
  open: "Open download page",
  failed: "Could not check for updates. Check your connection and try again.",
  heading: "Updates",
} as const;

// About box (U-8).
export const ABOUT = {
  open: "About Winch",
  title: "About Winch",
  version: (version: string) => `Version ${version}`,
  powered: (ytdlp: string) => `Powered by yt-dlp ${ytdlp}, FFmpeg, deno`,
  website: "Website",
  issues: "Issues",
  releases: "Releases",
  licenses: "Third-party licences",
  close: "Close",
  disclaimer:
    "Not affiliated with or endorsed by YouTube, Instagram, Meta, VK or Rutube.",
  attribution: "Powered by yt-dlp",
} as const;
