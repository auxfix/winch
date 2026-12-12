import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { HISTORY_EMPTY } from "../strings";

export interface HistoryEntry {
  url: string;
  title: string;
  mode: "audio" | "video" | string;
  ok: boolean;
  ts: number;
  filePath: string | null;
}

// hoisted: building a formatter per row per render is needless work
const WHEN_FORMATTER = new Intl.DateTimeFormat(undefined, {
  dateStyle: "medium",
  timeStyle: "short",
});

function fmtTime(ts: number): string {
  return WHEN_FORMATTER.format(ts);
}

export default function HistoryTab({ active = true }: { active?: boolean }) {
  const [entries, setEntries] = useState<HistoryEntry[] | null>(null);

  // refetch on every activation: the panel stays mounted (hidden) between
  // tab switches, so a one-shot mount fetch would never show downloads that
  // finished during this session
  useEffect(() => {
    if (!active) {
      return;
    }
    invoke<HistoryEntry[]>("get_history")
      .then((entries) => setEntries(entries))
      .catch(() => setEntries([]));
  }, [active]);

  return (
    <div className={entries !== null && entries.length > 0 ? "history" : undefined}>
      {entries === null && <div className="history-empty">{HISTORY_EMPTY.loading}</div>}
      {entries !== null && entries.length === 0 && (
        <div className="history-empty">{HISTORY_EMPTY.empty}</div>
      )}
      {entries !== null && entries.length > 0 && (
        <ul className="history-list" data-testid="history-list">
          {entries.map((e, i) => (
            <li
              key={i}
              className={`history-row ${e.ok ? "ok" : "failed"}`}
              data-testid={`entry-${i}`}
            >
              <span className="status-dot" data-testid={e.ok ? "status-ok" : "status-fail"} />
              <span aria-hidden data-testid={`icon-${e.mode}`}>
                {e.mode === "audio" ? "🎵" : "🎬"}
              </span>
              <span
                className="title"
                title={`${e.url}${e.filePath ? `\n${e.filePath}` : ""}`}
              >
                {e.title}
              </span>
              <span className="when">{fmtTime(e.ts)}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
