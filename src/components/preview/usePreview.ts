import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useStrings } from "../../i18n";

// The wire shapes of `fetch_metadata` (M-2/M-3) — camelCase, straight from
// `MetadataInfo`/`PlaylistInfo` in src-tauri/src/metadata.rs.
export interface PreviewEntry {
  id: string;
  title: string;
  durationSecs: number | null;
}

export interface PreviewPlaylist {
  total: number;
  entries: PreviewEntry[];
}

export interface PreviewInfo {
  platform: string;
  title: string;
  channel: string | null;
  durationSecs: number | null;
  thumbnail: string | null;
  kind: "video" | "audio" | "playlist" | "live";
  isLive: boolean;
  heights: number[];
  playlist: PreviewPlaylist | null;
  estimatedBytes: number | null;
  uploadDate: string | null;
  videoId: string | null;
}

export interface PreviewError {
  class: string;
  sentence: string;
  message: string;
}

export type PreviewState = "idle" | "loading" | "ready" | "error";

// M-1: exactly 500 ms of debounce after a typed link.
export const PREVIEW_DEBOUNCE_MS = 500;

// Client-side safety net for #61: the backend bounds metadata probes at 25 s,
// so a request still pending after this is cancelled and surfaced as an error
// instead of leaving the card stuck in "Fetching…" forever.
export const PREVIEW_WATCHDOG_MS = 30_000;

// M-9: the last 50 links live in memory for the session — never on disk.
const CACHE_LIMIT = 50;
const cache = new Map<string, PreviewInfo>();

function cacheGet(url: string): PreviewInfo | undefined {
  const hit = cache.get(url);
  if (hit) {
    cache.delete(url);
    cache.set(url, hit); // refresh recency
  }
  return hit;
}

function cachePut(url: string, info: PreviewInfo) {
  cache.delete(url);
  cache.set(url, info);
  while (cache.size > CACHE_LIMIT) {
    const oldest = cache.keys().next().value;
    if (oldest === undefined) break;
    cache.delete(oldest);
  }
}

/** Test seam: the session cache is module state; clear it between tests. */
export function clearPreviewCache() {
  cache.clear();
}

// The shape the backend hands back on failure (MetadataError) — but the
// dev/no-backend double and a cancelled run hand back plain strings.
function toError(raw: unknown): PreviewError {
  if (raw && typeof raw === "object" && "sentence" in raw) {
    const e = raw as Partial<PreviewError>;
    return {
      class: e.class ?? "unknown",
      sentence: e.sentence ?? String(raw),
      message: e.message ?? "",
    };
  }
  const text = typeof raw === "string" ? raw : "Preview failed";
  return { class: "unknown", sentence: text, message: "" };
}

export function usePreview() {
  const { PREVIEW } = useStrings();
  const [state, setState] = useState<PreviewState>("idle");
  const [info, setInfo] = useState<PreviewInfo | null>(null);
  const [error, setError] = useState<PreviewError | null>(null);

  const timer = useRef<number | null>(null);
  const watchdog = useRef<number | null>(null);
  // the link the newest request is for — anything older is stale (M-1)
  const current = useRef("");
  // the requestId of the in-flight fetch_metadata, for cancel_metadata
  const inflight = useRef<string | null>(null);
  const seqRef = useRef(0);

  const clearTimer = () => {
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
  };

  const clearWatchdog = () => {
    if (watchdog.current !== null) {
      window.clearTimeout(watchdog.current);
      watchdog.current = null;
    }
  };

  useEffect(() => {
    return () => {
      clearTimer();
      clearWatchdog();
    };
  }, []);

  // A newer link makes an older in-flight result irrelevant — cancel it
  // server-side too (M-1).
  const cancelInflight = useCallback(() => {
    clearWatchdog();
    const id = inflight.current;
    if (id) {
      inflight.current = null;
      invoke("cancel_metadata", { requestId: id }).catch(() => {});
    }
  }, []);

  const run = useCallback(
    (link: string) => {
      clearTimer();
      cancelInflight();
      current.current = link;
      const cached = cacheGet(link);
      if (cached) {
        setInfo(cached);
        setError(null);
        setState("ready");
        return;
      }
      const requestId = `preview-${++seqRef.current}`;
      inflight.current = requestId;
      setState("loading");
      clearWatchdog();
      watchdog.current = window.setTimeout(() => {
        watchdog.current = null;
        if (current.current !== link || inflight.current !== requestId) return;
        inflight.current = null;
        invoke("cancel_metadata", { requestId }).catch(() => {});
        setError({ class: "timeout", sentence: PREVIEW.timeout, message: "" });
        setInfo(null);
        setState("error");
      }, PREVIEW_WATCHDOG_MS);
      invoke<PreviewInfo>("fetch_metadata", { url: link, requestId })
        .then((meta) => {
          if (current.current !== link || inflight.current !== requestId) {
            return; // stale — a newer link won
          }
          inflight.current = null;
          clearWatchdog();
          if (!meta) {
            return; // dev/no-backend double resolves to nothing
          }
          cachePut(link, meta);
          setInfo(meta);
          setError(null);
          setState("ready");
        })
        .catch((raw) => {
          if (current.current !== link || inflight.current !== requestId) {
            return;
          }
          inflight.current = null;
          clearWatchdog();
          setError(toError(raw));
          setInfo(null);
          setState("error");
        });
    },
    [cancelInflight],
  );

  /** Typed link: debounce 500 ms, then fetch (M-1). Empty input → idle. */
  const request = useCallback(
    (link: string) => {
      clearTimer();
      const t = link.trim();
      if (!t) {
        cancelInflight();
        current.current = "";
        setState("idle");
        setInfo(null);
        setError(null);
        return;
      }
      timer.current = window.setTimeout(() => {
        timer.current = null;
        run(t);
      }, PREVIEW_DEBOUNCE_MS);
    },
    [run, cancelInflight],
  );

  /** Paste or the Fetch button: skip the debounce (M-1). */
  const fetchNow = useCallback(
    (link: string) => {
      const t = link.trim();
      if (t) run(t);
    },
    [run],
  );

  /** U-6: Esc cancels the preview — the timer and the in-flight request. */
  const cancel = useCallback(() => {
    clearTimer();
    cancelInflight();
    current.current = "";
    setState("idle");
    setInfo(null);
    setError(null);
  }, [cancelInflight]);

  return { state, info, error, request, fetchNow, cancel };
}
