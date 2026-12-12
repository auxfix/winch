import { memo } from "react";
import { HISTORY, PLATFORM_NAMES, TECHNICAL_DETAILS, formatBytes } from "../../strings";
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
  actions?: HistoryRowActions;
  flag?: string;
}

// One history row (H-4). Memoized and keyed by entry id (Q-13 pattern):
// one file-check or selection change re-renders exactly the affected rows,
// so 1,000 entries stay smooth. The failure line is the classifier's plain
// sentence stored at download time — never the raw engine text (E-1),
// which sits behind the Technical details expander instead.
function HistoryRowInner({ entry, index, checked, missing, flag }: Props) {
  const failed = statusOf(entry) === "failed";
  const mode = entry.mode === "audio" ? "audio" : "video";
  const hasFile = !!entry.filePath;
  const gone = missing && hasFile;
  const platform = PLATFORM_NAMES[entry.platform ?? "other"] ?? entry.platform ?? "";
  const meta = [entry.preset, entry.quality, entry.container].filter(Boolean).join(" · ");
  const size = entry.fileSize != null ? formatBytes(entry.fileSize) : "";
  const dur = formatDuration(entry.durationSecs);

  return (
    <li
      className={`history-row ${failed ? "failed" : "ok"} ${checked ? "selected" : ""} ${
        gone ? "is-missing" : ""
      }`}
      data-testid={`entry-${index}`}
    >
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
            {entry.engineOutput && (
              <details className="row-log">
                <summary>{TECHNICAL_DETAILS}</summary>
                <pre>{entry.engineOutput}</pre>
              </details>
            )}
          </div>
        )}
      </div>
      <span className="when">{formatWhen(entry.finishedAtMs ?? entry.ts)}</span>
    </li>
  );
}

const HistoryRow = memo(HistoryRowInner);
export default HistoryRow;
