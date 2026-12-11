// User-visible strings of the app shell (the start of S-5: later PRs move
// more strings in here). scripts/check-brand.sh verifies the brand values
// against brand/brand.json — change them together.

export const BRAND_NAME = "Winch";
export const TAGLINE = "Pull videos in. Keep them.";
export const FOOTER = "Winch · Powered by yt-dlp";

// One-time banner after importing a 0.0.x install's settings and history.
export function migrationBanner(downloads: number): string {
  return `Imported your settings and ${downloads} downloads from yt-ui`;
}
