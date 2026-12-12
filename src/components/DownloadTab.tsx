import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import QueueList from "./queue/QueueList";
import { useQueue } from "./queue/useQueue";
import { NOT_A_LINK_HINT, QUEUE, URL_PLACEHOLDER } from "../strings";

type Mode = "audio" | "video";

// The tab: link field → "Add to queue" → the queue list (U-2). The single-
// download path is gone; every download is a queue job (Q-1).
export default function DownloadTab({
  blocked = false,
  onOpenSettings,
  onLinkPasted,
  onCancelPreview,
}: {
  blocked?: boolean;
  onOpenSettings?: () => void;
  // U-6 hooks the preview PR fills in: a paste previews the link, Esc
  // cancels that preview. No-ops until then.
  onLinkPasted?: (url: string) => void;
  onCancelPreview?: () => void;
}) {
  const [url, setUrl] = useState("");
  const [mode, setMode] = useState<Mode>("audio");
  // platform badge / invalid-link hint from the offline classifier (P-3…P-5)
  const [platform, setPlatform] = useState<string | null>(null);
  const [linkHint, setLinkHint] = useState<string | null>(null);
  const { jobs, recoveredPaused, hold, logs, actions } = useQueue();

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

  // Q-1: Enter in the field or the primary button adds immediately
  const add = () => {
    const link = url.trim();
    if (!link || blocked) {
      return;
    }
    actions.add(link, mode);
    setUrl("");
    setPlatform(null);
    setLinkHint(null);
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
  // the link field and calls the preview hook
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
    navigator.clipboard
      .readText()
      .then((text) => {
        const link = text.trim();
        if (!link) {
          return;
        }
        setUrl(link);
        classify(link);
        onLinkPasted?.(link);
      })
      .catch(() => {}); // clipboard unavailable in this environment
  };

  return (
    <div className="download" data-testid="download-root" onKeyDown={onKeyDown}>
      <div className="card">
        <input
          className="url-input"
          aria-label="URL"
          value={url}
          onChange={(e) => {
            setUrl(e.target.value);
            classify(e.target.value);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              add();
            } else if (e.key === "Escape") {
              onCancelPreview?.();
            }
          }}
          placeholder={URL_PLACEHOLDER}
          spellCheck={false}
        />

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

        <div className="mode-toggle" role="radiogroup" aria-label="Mode">
          <button
            className={mode === "audio" ? "pill active" : "pill"}
            aria-label="mp3"
            aria-pressed={mode === "audio"}
            onClick={() => setMode("audio")}
          >
            🎵 mp3
          </button>
          <button
            className={mode === "video" ? "pill active" : "pill"}
            aria-label="video"
            aria-pressed={mode === "video"}
            onClick={() => setMode("video")}
          >
            🎬 video
          </button>
        </div>

        <button
          className="primary download-btn"
          onClick={add}
          disabled={!url.trim() || blocked}
        >
          <span aria-hidden>⬇</span> {QUEUE.addBtn}
        </button>
        {blocked && (
          <p className="hint">Fix the missing components above to enable downloading.</p>
        )}
      </div>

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
