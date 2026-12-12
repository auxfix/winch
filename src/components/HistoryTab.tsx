import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  HISTORY,
  HISTORY_EMPTY,
  PLATFORM_NAMES,
  QUEUE,
} from "../strings";
import HistoryRow from "./history/HistoryRow";
import { statusOf, whenOf, type HistoryEntry } from "./history/types";

const PAGE = 50;

const PLATFORMS = ["youtube", "instagram", "vk", "rutube", "other"] as const;

// H-5: search over title/channel/link, combinable platform/status/type
// filters with removable chips, and the four sorts (newest is default).
type Filter = { key: string; label: string; clear(): void };

export default function HistoryTab({ active = true }: { active?: boolean }) {
  const [entries, setEntries] = useState<HistoryEntry[] | null>(null);
  const [query, setQuery] = useState("");
  const [platform, setPlatform] = useState("all");
  const [status, setStatus] = useState("all");
  const [kind, setKind] = useState("all");
  const [sort, setSort] = useState("newest");
  const [shown, setShown] = useState(PAGE);

  // refetch on every activation: the panel stays mounted (hidden) between
  // tab switches, so a one-shot mount fetch would never show downloads
  // that finished during this session (rule 3)
  useEffect(() => {
    if (!active) {
      return;
    }
    invoke<HistoryEntry[]>("get_history")
      .then((list) => setEntries(list))
      .catch(() => setEntries([]));
  }, [active]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = (entries ?? []).filter((e) => {
      if (platform !== "all" && (e.platform ?? "other") !== platform) return false;
      if (status !== "all" && statusOf(e) !== status) return false;
      if (kind !== "all" && (e.mode === "audio" ? "audio" : "video") !== kind) return false;
      if (q) {
        const hay = `${e.title} ${e.channel ?? ""} ${e.url}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
    switch (sort) {
      case "oldest":
        return [...list].sort((a, b) => whenOf(a) - whenOf(b));
      case "largest":
        return [...list].sort((a, b) => (b.fileSize ?? 0) - (a.fileSize ?? 0));
      case "title":
        return [...list].sort((a, b) => (a.title || a.url).localeCompare(b.title || b.url));
      default:
        return [...list].sort((a, b) => whenOf(b) - whenOf(a));
    }
  }, [entries, query, platform, status, kind, sort]);

  // H-11: 50 per page, "Show more" — 1,000 entries never render at once.
  const page = useMemo(() => filtered.slice(0, shown), [filtered, shown]);

  const chips: Filter[] = [];
  if (platform !== "all") {
    chips.push({
      key: "platform",
      label: PLATFORM_NAMES[platform] ?? platform,
      clear: () => setPlatform("all"),
    });
  }
  if (status !== "all") {
    chips.push({
      key: "status",
      label: status === "completed" ? QUEUE.stateLabels.completed : QUEUE.stateLabels.failed,
      clear: () => setStatus("all"),
    });
  }
  if (kind !== "all") {
    chips.push({
      key: "kind",
      label: kind === "audio" ? HISTORY.kindAudio : HISTORY.kindVideo,
      clear: () => setKind("all"),
    });
  }

  return (
    <div className="history">
      <div className="history-toolbar">
        <input
          type="search"
          placeholder={HISTORY.searchPlaceholder}
          aria-label={HISTORY.searchLabel}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          data-testid="history-search"
        />
        <select
          aria-label={HISTORY.platformFilter}
          value={platform}
          onChange={(e) => setPlatform(e.target.value)}
          data-testid="filter-platform"
        >
          <option value="all">{HISTORY.allPlatforms}</option>
          {PLATFORMS.map((p) => (
            <option key={p} value={p}>
              {PLATFORM_NAMES[p]}
            </option>
          ))}
        </select>
        <select
          aria-label={HISTORY.statusFilter}
          value={status}
          onChange={(e) => setStatus(e.target.value)}
          data-testid="filter-status"
        >
          <option value="all">{HISTORY.allStatuses}</option>
          <option value="completed">{QUEUE.stateLabels.completed}</option>
          <option value="failed">{QUEUE.stateLabels.failed}</option>
        </select>
        <select
          aria-label={HISTORY.kindFilter}
          value={kind}
          onChange={(e) => setKind(e.target.value)}
          data-testid="filter-kind"
        >
          <option value="all">{HISTORY.allKinds}</option>
          <option value="audio">{HISTORY.kindAudio}</option>
          <option value="video">{HISTORY.kindVideo}</option>
        </select>
        <select
          aria-label={HISTORY.sortLabel}
          value={sort}
          onChange={(e) => setSort(e.target.value)}
          data-testid="history-sort"
        >
          <option value="newest">{HISTORY.sortNewest}</option>
          <option value="oldest">{HISTORY.sortOldest}</option>
          <option value="largest">{HISTORY.sortLargest}</option>
          <option value="title">{HISTORY.sortTitle}</option>
        </select>
      </div>
      {chips.length > 0 && (
        <div className="history-chips" data-testid="history-chips">
          {chips.map((c) => (
            <span className="history-chip" key={c.key}>
              {c.label}
              <button aria-label={HISTORY.chipRemove(c.label)} onClick={c.clear}>
                ×
              </button>
            </span>
          ))}
        </div>
      )}
      {entries === null && <div className="history-empty">{HISTORY_EMPTY.loading}</div>}
      {entries !== null && entries.length === 0 && (
        <div className="history-empty">{HISTORY_EMPTY.empty}</div>
      )}
      {entries !== null && entries.length > 0 && filtered.length === 0 && (
        <div className="history-empty" data-testid="nothing-matches">
          {HISTORY.nothingMatches}
        </div>
      )}
      {page.length > 0 && (
        <ul className="history-list" data-testid="history-list">
          {page.map((e, i) => (
            <HistoryRow key={e.id || `idx-${i}`} entry={e} index={i} checked={false} missing={false} />
          ))}
        </ul>
      )}
      {filtered.length > shown && (
        <button className="history-more" data-testid="show-more" onClick={() => setShown((s) => s + PAGE)}>
          {HISTORY.showMore}
        </button>
      )}
    </div>
  );
}
