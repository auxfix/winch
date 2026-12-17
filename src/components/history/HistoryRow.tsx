import { memo, useState } from "react";
import Tooltip from "../Tooltip";
import { formatBytes } from "../../strings";
import { useStrings } from "../../i18n";
import { formatDuration, formatWhen } from "./format";
import CachedThumb from "./Thumb";
import { statusOf, type HistoryEntry } from "./types";

export interface HistoryRowActions {
  open(id: string, path: string): void;
  toggle(id: string): void;
  menu(entry: HistoryEntry, action: string): void;
}

interface Props {
  entry: HistoryEntry;
  index: number;
  checked: boolean;
  missing: boolean;
  actions: HistoryRowActions;
  flag?: string;
}

// One history row (H-4). Memoized and keyed by entry id (Q-13 pattern):
// one file-check or selection change re-renders exactly the affected rows,
// so 1,000 entries stay smooth. The failure line is the classifier's plain
// sentence stored at download time — never the raw engine text (E-1),
// which sits behind the Technical details expander instead. A row whose
// file is gone (H-6) is dimmed, marked "File missing", loses Open and
// gets Re-download; its removal is the offered way out (H-8).
function HistoryRowInner({ entry, index, checked, missing, actions, flag }: Props) {
  const { HISTORY, PLATFORM_NAMES, QUEUE, TECHNICAL_DETAILS } = useStrings();
  const [menuOpen, setMenuOpen] = useState(false);
  // #47: controlled toggle instead of a native <details> — reliable on
  // WebView2/Windows as well as WebKitGTK and WKWebView.
  const [logOpen, setLogOpen] = useState(false);
  const failed = statusOf(entry) === "failed";
  const mode = entry.mode === "audio" ? "audio" : "video";
  const hasFile = !!entry.filePath;
  const gone = missing && hasFile;
  const platform = PLATFORM_NAMES[entry.platform ?? "other"] ?? entry.platform ?? "";
  const meta = [entry.preset, entry.quality, entry.container].filter(Boolean).join(" · ");
  const size = entry.fileSize != null ? formatBytes(entry.fileSize) : "";
  const dur = formatDuration(entry.durationSecs);
  const close = () => setMenuOpen(false);
  const menu = (action: string) => {
    close();
    actions.menu(entry, action);
  };

  return (
    <li
      className={`history-row ${failed ? "failed" : "ok"} ${checked ? "selected" : ""} ${
        gone ? "is-missing" : ""
      }`}
      data-testid={`entry-${index}`}
    >
      <input
        type="checkbox"
        className="row-check"
        data-testid="row-select"
        aria-label={HISTORY.selectRow(entry.title || entry.url)}
        checked={checked}
        onChange={() => actions.toggle(entry.id)}
      />
      <span className="status-dot" data-testid={failed ? "status-fail" : "status-ok"} />
      <div className="row-thumb" aria-hidden>
        <CachedThumb id={entry.id} cached={!!entry.thumbPath} />
      </div>
      <span aria-hidden data-testid={`icon-${mode}`}>
        {mode === "audio" ? "🎵" : "🎬"}
      </span>
      <div className="row-main">
        <div className="row-line1">
          <span className="title" title={entry.url}>
            {entry.title || entry.url}
          </span>
          {platform && <span className="platform-badge">{platform}</span>}
        </div>
        {(entry.channel || meta || dur || size) && (
          <div className="row-meta">
            {entry.channel && <span data-testid="row-channel">{entry.channel}</span>}
            {meta && <span data-testid="row-meta">{meta}</span>}
            {dur && <span>{dur}</span>}
            {size && <span data-testid="row-size">{size}</span>}
          </div>
        )}
        {flag === "noHandler" && (
          <div className="row-sub" role="alert" data-testid="no-handler">
            {HISTORY.noHandler}
          </div>
        )}
        {gone && (
          <div className="row-sub" data-testid="file-missing">
            {HISTORY.fileMissing}
            <button data-testid="row-redownload" onClick={() => menu("again")}>
              {HISTORY.redownload}
            </button>
          </div>
        )}
        {failed && (
          <div className="row-error" role="alert">
            {/* E-1: the stored sentence; 0.0.x entries keep the URL context
                in the title only, so the link is not rendered twice */}
            {entry.errorMessage && (
              <p className="error-line" data-testid="error-sentence">
                {entry.errorMessage}
              </p>
            )}
            <button data-testid="row-redownload" onClick={() => menu("again")}>
              {HISTORY.redownload}
            </button>
            {entry.engineOutput && (
              <div className="row-log">
                <button
                  type="button"
                  className="row-log-toggle"
                  data-testid="technical-details"
                  aria-expanded={logOpen}
                  onClick={() => setLogOpen((o) => !o)}
                >
                  {TECHNICAL_DETAILS}
                </button>
                {logOpen && <pre data-testid="technical-details-output">{entry.engineOutput}</pre>}
              </div>
            )}
          </div>
        )}
      </div>
      <span className="when">{formatWhen(entry.finishedAtMs ?? entry.ts)}</span>
      {/* Q-14: actions on hover and on keyboard focus */}
      <div className="row-actions">
        {hasFile && !gone && (
          <button
            className="icon-btn"
            data-testid="row-open"
            onClick={() => actions.open(entry.id, entry.filePath as string)}
          >
            {QUEUE.open}
          </button>
        )}
        <div className="job-menu">
          <Tooltip label={HISTORY.menu}>
            <button
              className="icon-btn"
              aria-label={HISTORY.menu}
              aria-expanded={menuOpen}
              onClick={() => setMenuOpen((o) => !o)}
            >
              ⋯
            </button>
          </Tooltip>
          {menuOpen && (
            <div className="menu-items">
              {hasFile && !gone && (
                <button onClick={() => menu("show")}>{HISTORY.showInFolder}</button>
              )}
              <button onClick={() => menu("copyLink")}>{HISTORY.copyLink}</button>
              {hasFile && !gone && (
                <button onClick={() => menu("copyPath")}>{HISTORY.copyPath}</button>
              )}
              <button onClick={() => menu("again")}>
                {failed || gone ? HISTORY.redownload : HISTORY.downloadAgain}
              </button>
              <button onClick={() => menu("remove")}>{HISTORY.remove}</button>
              {hasFile && !gone && (
                <button onClick={() => menu("deleteFile")}>{HISTORY.deleteFile}</button>
              )}
            </div>
          )}
        </div>
      </div>
    </li>
  );
}

const HistoryRow = memo(HistoryRowInner);
export default HistoryRow;
