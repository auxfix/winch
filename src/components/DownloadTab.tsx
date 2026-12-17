import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import QueueList from "./queue/QueueList";
import { useQueue } from "./queue/useQueue";
import PreviewCard from "./preview/PreviewCard";
import { usePreview } from "./preview/usePreview";
import { useStrings } from "../i18n";

type Mode = "audio" | "video";

// U-2, top to bottom: the link field with its paste button; the preview card
// with the format controls on its right; the primary "Add to queue" button;
// the queue list (the live engine log for the selected job is the collapsible
// log inside its row); an empty state explaining the three steps.
export default function DownloadTab({
  blocked = false,
  incomingLink = null,
  onOpenSettings,
  onLinkPasted,
  onCancelPreview,
}: {
  blocked?: boolean;
  incomingLink?: { url: string; seq: number } | null;
  onOpenSettings?: () => void;
  // kept for the U-6 keyboard contract: a paste previews, Esc cancels
  onLinkPasted?: (url: string) => void;
  onCancelPreview?: () => void;
}) {
  const { DOWNLOAD, NOT_A_LINK_HINT, PREVIEW, QUEUE, RESOLUTION_OPTIONS, URL_PLACEHOLDER } = useStrings();
  const [url, setUrl] = useState("");
  const [mode, setMode] = useState<Mode>("audio");
  // platform badge / invalid-link hint from the offline classifier (P-3…P-5)
  const [platform, setPlatform] = useState<string | null>(null);
  const [linkHint, setLinkHint] = useState<string | null>(null);
  const { jobs, recoveredPaused, hold, logs, actions } = useQueue();
  const preview = usePreview();
  // M-5: the playlist checklist selection
  const [selected, setSelected] = useState<Set<string>>(new Set());
  // M-5: a new playlist result starts with every loaded entry selected —
  // set during render, not in an effect: an effect runs after the checklist
  // is already on screen and can overwrite a click made in that window (it
  // did, on a slow CI runner: "Select none" came back as 3 of 4 selected).
  const previewInfo = preview.info;
  const [selectionOwner, setSelectionOwner] = useState<unknown>(undefined);
  if (previewInfo !== selectionOwner) {
    setSelectionOwner(previewInfo);
    setSelected(
      previewInfo?.playlist ? new Set(previewInfo.playlist.entries.map((e) => e.id)) : new Set(),
    );
  }
  // M-8: the remembered video resolution cap, and what the picker picked
  const [cap, setCap] = useState(0);
  const [pickedHeight, setPickedHeight] = useState<number | null>(null);

  useEffect(() => {
    Promise.resolve(
      invoke<{ settings: { resolution?: number } }>("get_settings"),
    )
      .then((r) => {
        if (r?.settings && typeof r.settings.resolution === "number") {
          setCap(r.settings.resolution);
        }
      })
      .catch(() => {}); // dev/no-backend: the picker works with "best"
  }, []);

  // a new preview resets the picker override
  useEffect(() => {
    setPickedHeight(null);
  }, [preview.info]);

  // offline classify per keystroke — a pure command, no network, and the
  // dev/no-backend double may resolve to nothing (guard against that)
  const classify = (value: string) => {
    if (!value.trim()) {
      setPlatform(null);
      setLinkHint(null);
      return;
    }
    invoke<{ normalized: string | null; displayName: string }>("classify_link", {
      input: value,
    })
      .then((outcome) => {
        if (!outcome) {
          return; // no backend in this environment
        }
        setPlatform(outcome.normalized ? outcome.displayName : null);
        setLinkHint(outcome.normalized ? null : NOT_A_LINK_HINT);
      })
      .catch(() => {}); // classifier unavailable: the badge is optional
  };

  const onUrlChange = (value: string) => {
    setUrl(value);
    classify(value);
    preview.request(value); // M-1: debounced 500 ms
  };

  // M-1: a paste previews immediately; Enter keeps adding without waiting
  const pasteLink = (text: string) => {
    const link = text.trim();
    if (!link) return;
    setUrl(link);
    classify(link);
    preview.fetchNow(link);
    onLinkPasted?.(link);
  };

  const pasteFromClipboard = () => {
    navigator.clipboard
      .readText()
      .then(pasteLink)
      .catch(() => {}); // clipboard unavailable in this environment
  };

  // #10: the clipboard popup's Preview button hands the link over here and
  // the Download tab previews it immediately (still user-initiated).
  useEffect(() => {
    if (!incomingLink) return;
    setUrl(incomingLink.url);
    classify(incomingLink.url);
    preview.fetchNow(incomingLink.url);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [incomingLink?.seq]);

  // M-8: the heights the video actually offers; when the remembered preset
  // cap asks for more, the picker shows the real maximum as best available.
  const heights: number[] = preview.info?.heights ?? [];
  const maxHeight = heights.length > 0 ? heights[0] : 0;
  const capped = cap > 0 && maxHeight > 0 && cap > maxHeight;
  const effHeight =
    cap === 0 || pickedHeight !== null
      ? (pickedHeight ?? 0)
      : heights.find((h) => h <= cap) ?? maxHeight;
  const heightOptions = [
    { value: 0, label: RESOLUTION_OPTIONS[0].label },
    ...heights.map((h) => ({
      value: h,
      label: capped && h === maxHeight ? PREVIEW.bestAvailable(h) : `${h}p`,
    })),
  ];

  const live =
    preview.info !== null &&
    (preview.info.isLive || preview.info.kind === "live");
  const playlist =
    preview.state === "ready" ? (preview.info?.playlist ?? null) : null;

  // Q-1 / M-7: Enter in the field or the primary button adds immediately;
  // a ready playlist result goes through add_playlist with the selection.
  const add = () => {
    const link = url.trim();
    if (!link || blocked || live) {
      return;
    }
    if (playlist) {
      if (selected.size > 0) {
        actions.addPlaylist(link, [...selected], mode);
      }
    } else {
      const extra: Record<string, unknown> = {};
      if (mode === "video" && heights.length > 0) {
        const h = pickedHeight ?? effHeight;
        if (h > 0) extra.resolution = h;
      }
      actions.add(link, mode, extra);
    }
    setUrl("");
    setPlatform(null);
    setLinkHint(null);
    setSelected(new Set());
    preview.cancel();
  };

  // N-6: choose a folder right here; the queue hold lifts itself after the
  // settings save
  const pickDownloadFolder = async () => {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked !== "string") {
      return; // user cancelled — the prompt stays
    }
    try {
      const current = await invoke<{ settings: Record<string, unknown> }>("get_settings");
      await invoke("set_settings", {
        settings: { ...current.settings, save_path: picked },
      });
      actions.refresh();
    } catch {
      // persistence failed — keep the prompt so the user can retry
    }
  };

  // A-4/E-1: the row-level cookies.txt action
  const pickCookieFile = async () => {
    const picked = await open({
      multiple: false,
      filters: [{ name: "cookies.txt", extensions: ["txt"] }],
    });
    if (typeof picked !== "string") {
      return; // user cancelled
    }
    try {
      await invoke("set_cookie_file", { path: picked });
    } catch {
      // persistence failed — the failure row stays
    }
  };

  // E-3: the Update-engine offer on a stale build
  const updateEngine = () => {
    invoke("update_engine").catch(() => {}); // the offer is best-effort
  };

  // U-6: Ctrl/Cmd+V anywhere in the tab outside a text field pastes into
  // the link field and previews it
  const onKeyDown = (e: React.KeyboardEvent) => {
    if (!(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== "v") {
      return;
    }
    const el = e.target as HTMLElement;
    const inField =
      el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.isContentEditable;
    if (inField) {
      return;
    }
    e.preventDefault();
    pasteFromClipboard();
  };

  const onSelectedChange = useCallback((ids: Set<string>) => setSelected(ids), []);
  const retryPreview = () => preview.fetchNow(url);

  const showEmpty =
    jobs.length === 0 && preview.state === "idle" && url.trim() === "";

  return (
    <div className="download" data-testid="download-root" onKeyDown={onKeyDown}>
      <div className="card">
        <div className="link-row">
          <input
            className="url-input"
            aria-label={DOWNLOAD.urlField}
            value={url}
            onChange={(e) => onUrlChange(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                add(); // M-7: no waiting for the preview
              } else if (e.key === "Escape") {
                onCancelPreview?.();
                preview.cancel();
              }
            }}
            placeholder={URL_PLACEHOLDER}
            spellCheck={false}
          />
          <button
            className="pill"
            onClick={pasteFromClipboard}
            aria-label={DOWNLOAD.pasteTip}
            title={DOWNLOAD.pasteTip}
          >
            {DOWNLOAD.pasteBtn}
          </button>
          <button
            className="pill"
            onClick={retryPreview}
            disabled={!url.trim()}
            data-testid="fetch-btn"
          >
            {preview.state === "loading" ? DOWNLOAD.fetching : DOWNLOAD.fetchBtn}
          </button>
        </div>

        {(platform || linkHint) && (
          <div className="url-meta" aria-live="polite">
            {platform && (
              <span className="platform-badge" data-testid="platform-badge">
                {platform}
              </span>
            )}
            {linkHint && (
              <span className="hint" data-testid="link-hint">
                {linkHint}
              </span>
            )}
          </div>
        )}
      </div>

      <div className="preview-row">
        <PreviewCard
          preview={preview}
          selected={selected}
          onSelectedChange={onSelectedChange}
          onRetry={retryPreview}
        />

        <div className="card format-controls">
          <p className="hint">{DOWNLOAD.modeLabel}</p>
          <div className="mode-toggle" role="radiogroup" aria-label={DOWNLOAD.modeLabel}>
            <button
              className={mode === "audio" ? "pill active" : "pill"}
              aria-label={DOWNLOAD.mp3}
              aria-pressed={mode === "audio"}
              onClick={() => setMode("audio")}
            >
              {DOWNLOAD.mp3}
            </button>
            <button
              className={mode === "video" ? "pill active" : "pill"}
              aria-label={DOWNLOAD.video}
              aria-pressed={mode === "video"}
              onClick={() => setMode("video")}
            >
              {DOWNLOAD.video}
            </button>
          </div>
          {mode === "video" && heights.length > 0 && (
            <>
              <p className="hint">{DOWNLOAD.resolutionLabel}</p>
              <select
                className="url-input"
                aria-label={DOWNLOAD.resolutionLabel}
                data-testid="resolution-picker"
                value={pickedHeight ?? effHeight}
                onChange={(e) => setPickedHeight(Number(e.target.value))}
              >
                {heightOptions.map((o) => (
                  <option key={o.value} value={o.value}>
                    {o.label}
                  </option>
                ))}
              </select>
            </>
          )}
        </div>
      </div>

      <button
        className="primary download-btn"
        onClick={add}
        disabled={
          !url.trim() ||
          blocked ||
          live ||
          (playlist !== null && selected.size === 0)
        }
        data-testid="add-btn"
      >
        <span aria-hidden>⬇</span>{" "}
        {playlist ? PREVIEW.addSelected(selected.size) : QUEUE.addBtn}
      </button>
      {blocked && <p className="hint">{DOWNLOAD.blockedPreflight}</p>}

      {showEmpty && (
        <div className="card empty-state" data-testid="download-empty">
          <p className="preview-title">{DOWNLOAD.emptyTitle}</p>
          <ol>
            {DOWNLOAD.steps.map((step) => (
              <li key={step}>{step}</li>
            ))}
          </ol>
        </div>
      )}

      <QueueList
        jobs={jobs}
        recoveredPaused={recoveredPaused}
        hold={hold}
        logs={logs}
        actions={actions}
        chooseFolder={pickDownloadFolder}
        onOpenSettings={onOpenSettings}
        pickCookieFile={pickCookieFile}
        updateEngine={updateEngine}
      />
    </div>
  );
}
