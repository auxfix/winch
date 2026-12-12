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
} as const;

// --- Authorization (A-1…A-11) -------------------------------------------------

export const AUTH_LABELS = {
  source: "Cookie source",
  cookiesFile: "Cookies file",
  sourceDefault: "Same as other sites",
  sourceBrowser: "Chrome (recommended)",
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
    "Chrome cookies help with bot checks. If Chrome's cookie store is locked, downloads retry once without cookies.",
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
