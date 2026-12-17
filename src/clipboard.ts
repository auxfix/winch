// #10: pure link detection for the optional clipboard watcher.
export function linkFromClipboard(text: string): string | null {
  const trimmed = text.trim();
  if (!trimmed || /\s/.test(trimmed)) return null;
  if (/^https?:\/\/[^\s]+$/i.test(trimmed)) return trimmed;
  if (/^www\.[^\s/]+\.[^\s]+$/i.test(trimmed)) return `https://${trimmed}`;
  return null;
}
