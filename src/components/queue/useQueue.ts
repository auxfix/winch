import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Job } from "./types";

// Progress bursts are coalesced per row (Q-13): the first update of a burst
// applies immediately, the rest fold into one trailing update per 100 ms.
// State changes (pause, failure, block) bypass the throttle — they must
// never wait.
const PROGRESS_THROTTLE_MS = 100;
const LOG_LIMIT = 60;

export interface QueueSnapshot {
  jobs: Job[];
  recoveredPaused: number;
  hold: string | null;
}

type Payload =
  | { type: "queueJob"; job: Job }
  | { type: "queueRemoved"; id: string }
  | { type: "queueRecovered"; paused: number }
  | { type: "quitRequested"; unfinished: number }
  | { type: "jobLog"; id: string; line: string; phase?: string };

export interface QueueActions {
  add(url: string, mode: "audio" | "video", extra?: Record<string, unknown>): void;
  addPlaylist(url: string, entryIds: string[], mode: "audio" | "video"): void;
  pause(id: string): void;
  resume(id: string, force?: boolean): void;
  cancel(id: string): void;
  retry(id: string): void;
  restart(id: string): void;
  pauseAll(): void;
  resumeAll(): void;
  dismiss(id: string): void;
  refresh(): void;
}

// "audio" maps to the mp3 preset; video keeps the remembered video preset
// (derive_mode reads it from the settings — the legacy {url, mode} shapes).
function optionsFor(mode: "audio" | "video"): Record<string, unknown> {
  return mode === "audio" ? { preset: "audio-mp3" } : {};
}

export function useQueue() {
  const [jobs, setJobs] = useState<Job[]>([]);
  const [recoveredPaused, setRecoveredPaused] = useState(0);
  const [hold, setHold] = useState<string | null>(null);
  const [logs, setLogs] = useState<Record<string, string[]>>({});

  const jobsRef = useRef<Job[]>(jobs);
  jobsRef.current = jobs;
  const pending = useRef<Map<string, Job>>(new Map());
  const lastApplied = useRef<Map<string, number>>(new Map());
  const flushTimer = useRef<number | null>(null);

  // the dev/no-backend double resolves commands to nothing — guard; jobs
  // already applied by events (not in the snapshot) survive the merge, so a
  // slow get_queue can never wipe a row an event just added
  const applySnapshot = useCallback((s?: QueueSnapshot | null) => {
    if (!s) return;
    setRecoveredPaused(s.recoveredPaused);
    setHold(s.hold);
    setJobs((prev) => {
      const byId = new Map(prev.map((j) => [j.id, j]));
      for (const j of s.jobs) byId.set(j.id, j);
      return Array.from(byId.values());
    });
  }, []);

  const upsert = useCallback((job: Job) => {
    setJobs((prev) => {
      const i = prev.findIndex((j) => j.id === job.id);
      if (i === -1) return [...prev, job];
      const next = [...prev];
      next[i] = job;
      return next;
    });
  }, []);

  const flushJob = useCallback(
    (id: string) => {
      const job = pending.current.get(id);
      if (job) {
        pending.current.delete(id);
        upsert(job);
      }
      lastApplied.current.set(id, performance.now());
    },
    [upsert],
  );

  const flushAll = useCallback(() => {
    flushTimer.current = null;
    for (const [id, job] of pending.current) {
      upsert(job);
      lastApplied.current.set(id, performance.now());
    }
    pending.current.clear();
  }, [upsert]);

  const onJob = useCallback(
    (job: Job) => {
      const cur = jobsRef.current.find((j) => j.id === job.id);
      const structural =
        !cur ||
        cur.state !== job.state ||
        cur.held !== job.held ||
        (cur.block?.kind ?? null) !== (job.block?.kind ?? null) ||
        cur.errorClass !== job.errorClass ||
        cur.filePath !== job.filePath ||
        cur.retryInSecs !== job.retryInSecs;
      if (structural) {
        pending.current.delete(job.id);
        upsert(job);
        lastApplied.current.set(job.id, performance.now());
        return;
      }
      pending.current.set(job.id, job);
      const now = performance.now();
      if (now - (lastApplied.current.get(job.id) ?? 0) >= PROGRESS_THROTTLE_MS) {
        flushJob(job.id);
      } else if (flushTimer.current === null) {
        flushTimer.current = window.setTimeout(flushAll, PROGRESS_THROTTLE_MS);
      }
    },
    [upsert, flushJob, flushAll],
  );

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    invoke<QueueSnapshot>("get_queue")
      .then(applySnapshot)
      .catch(() => {}); // dev/no-backend: the list stays empty
    listen<Payload>("download-event", (e) => {
      const p = e.payload;
      switch (p.type) {
        case "queueJob":
          onJob(p.job);
          break;
        case "queueRemoved":
          pending.current.delete(p.id);
          setJobs((prev) => prev.filter((j) => j.id !== p.id));
          break;
        case "queueRecovered":
          setRecoveredPaused(p.paused);
          break;
        case "jobLog":
          setLogs((prev) => {
            const lines = [...(prev[p.id] ?? []), p.line];
            return {
              ...prev,
              [p.id]: lines.length > LOG_LIMIT ? lines.slice(lines.length - LOG_LIMIT) : lines,
            };
          });
          break;
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (flushTimer.current !== null) {
        window.clearTimeout(flushTimer.current);
        flushTimer.current = null;
      }
      unlisten?.();
    };
  }, [applySnapshot, onJob]);

  // every mutating command answers with the fresh snapshot — apply it
  const command = useCallback(
    (cmd: string, args: Record<string, unknown> = {}) =>
      invoke<QueueSnapshot>(cmd, Object.keys(args).length ? args : undefined)
        .then(applySnapshot)
        .catch(() => {}), // the events keep the row truthful; no dead ends
    [applySnapshot],
  );

  const actions: QueueActions = {
    add: (url, mode, extra) => {
      invoke<QueueSnapshot>("add_to_queue", {
        url,
        options: { ...optionsFor(mode), ...(extra ?? {}) },
      })
        .then(applySnapshot)
        .catch(() => {});
    },
    addPlaylist: (url, entryIds, mode) => {
      invoke<QueueSnapshot>("add_playlist", {
        url,
        entryIds,
        options: optionsFor(mode),
      })
        .then(applySnapshot)
        .catch(() => {});
    },
    pause: (id) => command("pause_job", { id }),
    resume: (id, force) => command("resume_job", force ? { id, force } : { id }),
    cancel: (id) => command("cancel_job", { id }),
    retry: (id) => command("retry_job", { id }),
    restart: (id) => command("restart_job", { id }),
    pauseAll: () => command("pause_all"),
    resumeAll: () => command("resume_all"),
    dismiss: (id) => command("dismiss_job", { id }),
    refresh: () =>
      invoke<QueueSnapshot>("get_queue").then(applySnapshot).catch(() => {}),
  };

  return { jobs, recoveredPaused, hold, logs, actions };
}
