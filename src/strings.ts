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
  cookieSource: "Cookie source",
  cookiesFile: "Cookies file",
  cookieChrome: "Chrome (recommended)",
  cookieNone: "None — download without cookies",
  cookieFileOption: "cookies.txt file",
  cookieHint:
    "Chrome cookies help with bot checks. If Chrome's cookie store is locked, downloads retry once without cookies.",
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
