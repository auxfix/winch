import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import ConfirmDialog from "./ConfirmDialog";
import { useStrings } from "../i18n";
import HistoryRow from "./history/HistoryRow";
import {
  downloadOptionsFor,
  fileNameOf,
  statusOf,
  whenOf,
  type HistoryEntry,
} from "./history/types";

const PAGE = 50;

const PLATFORMS = ["youtube", "instagram", "vk", "rutube", "other"] as const;

// The pending confirmation (H-8/H-9: every removal asks first).
type Pending =
  | { kind: "remove"; ids: string[] }
  | { kind: "removeFailed" }
  | { kind: "clear" }
  | { kind: "deleteFile"; entry: HistoryEntry }
  | { kind: "deletePermanent"; entry: HistoryEntry };

export default function HistoryTab({ active = true }: { active?: boolean }) {
  const { HISTORY, HISTORY_CONFIRM, HISTORY_DELETE_ERRORS, HISTORY_EMPTY, PLATFORM_NAMES, QUEUE, SHELL } = useStrings();
  const [entries, setEntries] = useState<HistoryEntry[] | null>(null);
  const [query, setQuery] = useState("");
  const [platform, setPlatform] = useState("all");
  const [status, setStatus] = useState("all");
  const [kind, setKind] = useState("all");
  const [sort, setSort] = useState("newest");
  const [shown, setShown] = useState(PAGE);
  // H-6: per-entry file existence, one batched answer for the page
  const [missing, setMissing] = useState<Record<string, boolean>>({});
  // H-9 selection + row flags (L-1 noHandler) + the open dialog
  const [checked, setChecked] = useState<Set<string>>(new Set());
  const [flags, setFlags] = useState<Record<string, string>>({});
  const [pending, setPending] = useState<Pending | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // refetch on every activation: the panel stays mounted (hidden) between
  // tab switches, so a one-shot mount fetch would never show downloads
  // that finished during this session (rule 3)
  const refresh = useCallback(() => {
    invoke<HistoryEntry[]>("get_history")
      .then((list) => setEntries(list))
      .catch(() => setEntries([]));
  }, []);

  useEffect(() => {
    if (!active) {
      return;
    }
    refresh();
  }, [active, refresh]);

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
  const pageKey = page.map((e) => e.id).join("\n");

  // H-6: ONE batched request for the visible rows only — runs on
  // activation (via the entries change) and after any file action
  // (the refreshes above change entries). A `false` marks the row.
  useEffect(() => {
    if (!active || entries === null || page.length === 0) {
      return;
    }
    let alive = true;
    invoke<{ id: string; exists: boolean }[]>("check_history_files", {
      ids: pageKey.split("\n"),
    })
      .then((res) => {
        if (!alive) return;
        setMissing((m) => {
          const next = { ...m };
          for (const r of res) next[r.id] = r.exists;
          return next;
        });
      })
      .catch(() => {}); // an unchecked file beats a dead tab
    return () => {
      alive = false;
    };
  }, [active, entries, pageKey]);

  // --- row actions (stable identity, the rows are memoized) --------------

  const toggle = useCallback((id: string) => {
    setChecked((c) => {
      const next = new Set(c);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }, []);

  // L-1: Open — "noHandler" says so on the row; the menu still offers
  // Show in folder, as the queue does.
  const open = useCallback((id: string, path: string) => {
    invoke<string>("open_file", { path })
      .then((outcome) => {
        if (outcome === "noHandler") {
          setFlags((f) => ({ ...f, [id]: "noHandler" }));
        }
      })
      .catch(() => setFlags((f) => ({ ...f, [id]: "noHandler" })));
  }, []);

  const menu = useCallback((entry: HistoryEntry, action: string) => {
    switch (action) {
      case "show":
        if (entry.filePath) {
          invoke("show_in_folder", { path: entry.filePath }).catch(() => {});
        }
        break;
      case "copyLink":
        invoke("plugin:clipboard-manager|write_text", { value: entry.url }).catch(
          () => {},
        );
        break;
      case "copyPath":
        if (entry.filePath) {
          invoke("copy_file_path", { path: entry.filePath }).catch(() => {});
        }
        break;
      // H-7: same link, same settings, a new file under N-4
      case "again":
        invoke("add_to_queue", {
          url: entry.url,
          options: downloadOptionsFor(entry),
        }).catch(() => {});
        break;
      case "remove":
        setPending({ kind: "remove", ids: [entry.id] });
        break;
      case "deleteFile":
        setPending({ kind: "deleteFile", entry });
        break;
    }
  }, []);

  const actions = useMemo(
    () => ({ open, toggle, menu }),
    [open, toggle, menu],
  );

  // --- H-8: the delete flow ----------------------------------------------
  // trash = the safe first choice; permanent is gated behind the second
  // dialog that names the file, and only THAT passes confirmed: true.

  const doDelete = useCallback(
    (entry: HistoryEntry, mode: "trash" | "permanent", confirmed: boolean) => {
      invoke("delete_history_file", { id: entry.id, mode, confirmed })
        .then(() => refresh())
        .catch((e: unknown) => {
          const key = (e as { error?: string } | null)?.error ?? "";
          setNotice(HISTORY_DELETE_ERRORS[key] ?? HISTORY_DELETE_ERRORS.deleteFailed);
          if (key === "fileMissing") {
            setMissing((m) => ({ ...m, [entry.id]: false }));
          }
          refresh();
        });
    },
    [refresh],
  );

  const confirmPending = () => {
    const p = pending;
    setPending(null);
    if (!p) return;
    switch (p.kind) {
      case "remove":
        invoke<number>("remove_history_entries", { ids: p.ids })
          .then(() => {
            setChecked((c) => {
              const next = new Set(c);
              p.ids.forEach((id) => next.delete(id));
              return next;
            });
            refresh();
          })
          .catch(() => {});
        break;
      case "removeFailed": {
        const ids = (entries ?? [])
          .filter((e) => statusOf(e) === "failed")
          .map((e) => e.id);
        invoke<number>("remove_history_entries", { ids })
          .then(refresh)
          .catch(() => {});
        break;
      }
      case "clear":
        invoke<number>("clear_history")
          .then(() => {
            setChecked(new Set());
            refresh();
          })
          .catch(() => {});
        break;
      case "deleteFile":
        doDelete(p.entry, "trash", false);
        break;
      case "deletePermanent":
        doDelete(p.entry, "permanent", true);
        break;
    }
  };

  // --- toolbar -------------------------------------------------------------

  const allChecked = page.length > 0 && page.every((e) => checked.has(e.id));
  const toggleAll = () =>
    setChecked((c) => {
      const next = new Set(c);
      if (allChecked) page.forEach((e) => next.delete(e.id));
      else page.forEach((e) => next.add(e.id));
      return next;
    });

  const chips: { key: string; label: string; clear(): void }[] = [];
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

  const dialogSpec = (p: Pending) => {
    switch (p.kind) {
      case "remove":
        return {
          title: HISTORY_CONFIRM.removeSelected(p.ids.length),
          confirmLabel: HISTORY_CONFIRM.removeOne.confirm,
          cancelLabel: HISTORY_CONFIRM.removeOne.cancel,
        };
      case "removeFailed":
        return {
          title: HISTORY_CONFIRM.removeFailed.title,
          confirmLabel: HISTORY_CONFIRM.removeFailed.confirm,
          cancelLabel: HISTORY_CONFIRM.removeFailed.cancel,
        };
      case "clear":
        return {
          title: HISTORY_CONFIRM.clear(entries?.length ?? 0),
          confirmLabel: HISTORY_CONFIRM.clearConfirm,
          cancelLabel: HISTORY_CONFIRM.removeOne.cancel,
        };
      case "deleteFile":
        return {
          title: HISTORY_CONFIRM.deleteFile.title,
          confirmLabel: HISTORY_CONFIRM.deleteFile.trash,
          cancelLabel: HISTORY_CONFIRM.deleteFile.cancel,
        };
      case "deletePermanent":
        return {
          title: HISTORY_CONFIRM.deletePermanent(fileNameOf(p.entry)),
          confirmLabel: HISTORY_CONFIRM.deletePermanentConfirm,
          cancelLabel: HISTORY_CONFIRM.deleteFile.cancel,
        };
    }
  };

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
      <div className="history-bulk" data-testid="history-bulk">
        <label>
          <input
            type="checkbox"
            data-testid="select-all"
            aria-label={HISTORY.selectAll}
            checked={allChecked}
            onChange={toggleAll}
          />{" "}
          {HISTORY.selectAll}
        </label>
        {checked.size > 0 && (
          <span data-testid="selected-count">{HISTORY.selected(checked.size)}</span>
        )}
        <button
          data-testid="remove-selected"
          disabled={checked.size === 0}
          onClick={() => setPending({ kind: "remove", ids: [...checked] })}
        >
          {HISTORY.removeSelected}
        </button>
        <button data-testid="remove-failed" onClick={() => setPending({ kind: "removeFailed" })}>
          {HISTORY.removeFailed}
        </button>
        <button data-testid="clear-history" onClick={() => setPending({ kind: "clear" })}>
          {HISTORY.clear}
        </button>
      </div>
      {notice && (
        <div className="history-notice" role="alert" data-testid="history-notice">
          <span>{notice}</span>
          <button aria-label={SHELL.dismiss} onClick={() => setNotice(null)}>
            ×
          </button>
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
            <HistoryRow
              key={e.id || `idx-${i}`}
              entry={e}
              index={i}
              checked={checked.has(e.id)}
              missing={missing[e.id] === false}
              actions={actions}
              flag={flags[e.id]}
            />
          ))}
        </ul>
      )}
      {filtered.length > shown && (
        <button
          className="history-more"
          data-testid="show-more"
          onClick={() => setShown((s) => s + PAGE)}
        >
          {HISTORY.showMore}
        </button>
      )}
      {pending && (
        <ConfirmDialog
          {...dialogSpec(pending)}
          altLabel={pending.kind === "deleteFile" ? HISTORY_CONFIRM.deleteFile.permanentMore : undefined}
          onAlt={
            pending.kind === "deleteFile"
              ? () => setPending({ kind: "deletePermanent", entry: pending.entry })
              : undefined
          }
          onConfirm={confirmPending}
          onCancel={() => setPending(null)}
        />
      )}
    </div>
  );
}
