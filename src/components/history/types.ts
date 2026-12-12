import { PRESET_OPTIONS } from "../../strings";

// Mirror of the Rust `HistoryEntry` (camelCase serde). Everything beyond
// the 0.0.x core (url/title/mode/ok/ts/filePath) is optional: entries from
// a 0.0.x install load without the new fields and render with defaults
// (H-10) — the backend already derives platform/status/times at load.
export interface HistoryEntry {
  id: string;
  url: string;
  title: string;
  mode?: string | null;
  ok: boolean;
  ts: number;
  filePath?: string | null;
  errorClass?: string | null;
  errorMessage?: string | null;
  engineOutput?: string | null;
  preset?: string | null;
  selector?: string | null;
  batch?: string | null;
  platform?: string | null;
  channel?: string | null;
  durationSecs?: number | null;
  thumbnailUrl?: string | null;
  thumbPath?: string | null;
  quality?: string | null;
  container?: string | null;
  fileSize?: number | null;
  status?: string | null;
  startedAtMs?: number | null;
  finishedAtMs?: number | null;
}

// H-4: status is explicit on new entries, derived from `ok` on legacy ones.
export function statusOf(entry: HistoryEntry): "completed" | "failed" {
  if (entry.status === "completed" || entry.status === "failed") return entry.status;
  return entry.ok ? "completed" : "failed";
}

// H-4: the finish time when present, the legacy `ts` otherwise.
export function whenOf(entry: HistoryEntry): number {
  return entry.finishedAtMs ?? entry.ts;
}

// H-7: enqueue the entry's own link and settings through `add_to_queue`.
// The stored `preset` is the label verbatim — map it back to its id;
// 0.0.x entries carry only the legacy audio/video mode. The resolution
// cap is recomputed from the recorded quality (video presets only).
export function downloadOptionsFor(entry: HistoryEntry): Record<string, unknown> {
  const options: Record<string, unknown> = {};
  const presetId = entry.preset
    ? PRESET_OPTIONS.find((p) => p.label === entry.preset)?.id
    : undefined;
  if (presetId) {
    options.preset = presetId;
  } else if (entry.mode === "audio") {
    options.preset = "audio-mp3";
  }
  const video = !presetId || presetId.startsWith("video-");
  const capped = /^(\d+)p$/.exec(entry.quality ?? "");
  if (video && capped) options.resolution = Number(capped[1]);
  return options;
}

// H-8: the second confirmation dialog names the file being deleted.
export function fileNameOf(entry: HistoryEntry): string {
  return entry.filePath?.split(/[\\/]/).pop() || entry.title || entry.url;
}
