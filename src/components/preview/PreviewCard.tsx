import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useStrings } from "../../i18n";
import type { PreviewError, PreviewInfo, PreviewState } from "./usePreview";

// Remote thumbnails only ever load through the fetch_thumbnail command
// (V-2 / rule 17) — it validates the host, caps the size and answers with a
// data: URL. They are cached per session alongside the preview itself.
const thumbCache = new Map<string, string>();

/** Test seam: the thumbnail cache is module state; clear it between tests. */
export function clearPreviewThumbCache() {
  thumbCache.clear();
}

function loadThumb(url: string): Promise<string> {
  const hit = thumbCache.get(url);
  if (hit) return Promise.resolve(hit);
  return invoke<string>("fetch_thumbnail", { url }).then((data) => {
    if (data) thumbCache.set(url, data);
    return data;
  });
}

function secs(n: number): string {
  const h = Math.floor(n / 3600);
  const m = Math.floor((n % 3600) / 60);
  const s = Math.floor(n % 60);
  const mm = h > 0 ? String(m).padStart(2, "0") : String(m);
  const ss = String(s).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

interface AuthRow {
  platform: string;
  displayName: string;
  loginExpected: boolean;
  chip: string;
}

export default function PreviewCard({
  preview,
  selected,
  onSelectedChange,
  onRetry,
}: {
  preview: { state: PreviewState; info: PreviewInfo | null; error: PreviewError | null };
  selected: Set<string>;
  onSelectedChange: (ids: Set<string>) => void;
  onRetry: () => void;
}) {
  const { state, info, error } = preview;
  const { PLATFORM_NAMES, PREVIEW, TECHNICAL_DETAILS } = useStrings();
  const [thumb, setThumb] = useState<string | null>(null);
  const [loginWarn, setLoginWarn] = useState<string | null>(null);
  const infoRef = useRef<PreviewInfo | null>(null);
  infoRef.current = info;

  // thumbnail → data: URL through the one allowed door (V-2)
  useEffect(() => {
    setThumb(null);
    const url = info?.thumbnail;
    if (!url) return;
    let alive = true;
    loadThumb(url)
      .then((data) => {
        if (alive && data) setThumb(data);
      })
      .catch(() => {}); // the card works without the picture
    return () => {
      alive = false;
    };
  }, [info]);

  // A-11: warn proactively when the platform expects a login and no cookie
  // source is configured for it (auth_status computes that per platform).
  useEffect(() => {
    setLoginWarn(null);
    const platform = info?.platform;
    if (!platform) return;
    let alive = true;
    invoke<AuthRow[]>("auth_status")
      .then((rows) => {
        if (!alive || !rows || !infoRef.current || infoRef.current.platform !== platform) {
          return;
        }
        const row = rows.find((r) => r.platform === platform);
        if (row && row.loginExpected && row.chip === "login_expected") {
          setLoginWarn(PREVIEW.loginWarning(PLATFORM_NAMES[row.platform] ?? row.displayName));
        }
      })
      .catch(() => {}); // no backend: no warning
    return () => {
      alive = false;
    };
  }, [info]);

  // (The "every loaded entry selected" default for a new playlist is set by
  // the owner of the selection, during its render — never in an effect that
  // could overwrite a click made after the checklist appeared.)

  if (state === "idle") return null;

  if (state === "loading") {
    return (
      <div
        className="card preview-skeleton"
        data-testid="preview-skeleton"
        role="status"
        aria-label={PREVIEW.skeleton}
      >
        <div className="sk-thumb" aria-hidden />
        <div className="sk-lines" aria-hidden>
          <div className="sk-line" />
          <div className="sk-line short" />
        </div>
      </div>
    );
  }

  if (state === "error" && error) {
    // M-4/E-1: the classifier's sentence, one primary action, the raw
    // engine line collapsed under Technical details.
    return (
      <div className="card preview-error" data-testid="preview-error" role="alert">
        <p className="row-error">{error.sentence}</p>
        <button className="primary" onClick={onRetry}>
          {PREVIEW.retryFetch}
        </button>
        {error.message && (
          <details>
            <summary>{TECHNICAL_DETAILS}</summary>
            <pre>{error.message}</pre>
          </details>
        )}
      </div>
    );
  }

  if (!info) return null;

  const live = info.isLive || info.kind === "live";
  const playlist = info.playlist;
  const big = playlist !== null && playlist.total > 200;

  return (
    <div className="card preview-card" data-testid="preview-card">
      <div className="preview-media">
        {thumb ? (
          <img className="preview-thumb" src={thumb} alt={PREVIEW.thumbAlt} />
        ) : (
          <div className="preview-thumb empty" aria-hidden />
        )}
        <div className="preview-body">
          <p className="preview-title" data-testid="preview-title">
            {info.title}
          </p>
          <div className="url-meta">
            <span className="platform-badge">{info.platform}</span>
            <span className="meta-chip">{PREVIEW.kindLabels[info.kind] ?? info.kind}</span>
            {info.channel && <span className="hint">{info.channel}</span>}
            {info.durationSecs !== null && (
              <span className="hint">
                {PREVIEW.duration} {secs(info.durationSecs)}
              </span>
            )}
          </div>
          {info.heights.length > 0 && (
            <p className="hint" data-testid="preview-heights">
              {info.heights.map((h) => `${h}p`).join(" · ")}
            </p>
          )}
        </div>
      </div>

      {live && (
        <p className="warn-line" data-testid="live-refusal">
          {PREVIEW.liveRefusal}
        </p>
      )}
      {loginWarn && (
        <p className="warn-line" data-testid="login-warning">
          {loginWarn}
        </p>
      )}

      {playlist && (
        <div className="playlist-picker" data-testid="playlist-picker">
          <p className="hint">
            {PREVIEW.playlistLoaded(playlist.entries.length, playlist.total)}
          </p>
          <div className="row-actions">
            <button
              className="pill"
              onClick={() => onSelectedChange(new Set(playlist.entries.map((e) => e.id)))}
            >
              {PREVIEW.selectAll}
            </button>
            <button className="pill" onClick={() => onSelectedChange(new Set())}>
              {PREVIEW.selectNone}
            </button>
            <span data-testid="selected-count">
              {PREVIEW.selectedCount(selected.size, playlist.total)}
            </span>
          </div>
          {big && (
            <p className="warn-line" data-testid="big-playlist-warning">
              {PREVIEW.bigPlaylist}
            </p>
          )}
          <ul className="playlist-entries">
            {playlist.entries.map((e) => (
              <li key={e.id} className="check-row">
                <label>
                  <input
                    type="checkbox"
                    checked={selected.has(e.id)}
                    onChange={(ev) => {
                      const next = new Set(selected);
                      if (ev.target.checked) next.add(e.id);
                      else next.delete(e.id);
                      onSelectedChange(next);
                    }}
                  />
                  {e.title}
                  {e.durationSecs !== null && <span className="hint"> {secs(e.durationSecs)}</span>}
                </label>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
