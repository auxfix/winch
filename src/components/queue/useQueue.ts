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

// Rule A: Tauri delivers events and command responses on different channels,
// so arrival order is not guaranteed — a command's snapshot (taken in the
// backend's tick() right after dispatch) can resolve AFTER an instant hold,
// failure or pause that raced past it, and must never overwrite those events.
// Every request therefore records the events that arrived while it was in
// flight; when its snapshot is applied, those events are applied AGAIN in
// arrival order on top of it.
interface InFlightRequest {
  seq: number; // event counter when the request was issued
  log: Payload[]; // queueJob/queueRemoved events since then
}

// Rule B: the queue-wide folder hold can arrive by event. `folderHoldSeq`
// remembers the event counter at which the last folder-hold event was seen,
// so a snapshot requested BEFORE that event cannot clear the hold; a
// snapshot requested after it applies its own hold as usual (how the banner
// lifts once the folder works again).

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
  const eventSeq = useRef(0);
  const inflight = useRef<InFlightRequest[]>([]);
  const folderHoldSeq = useRef<number | null>(null);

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
    (job: Job, force = false) => {
      const cur = jobsRef.current.find((j) => j.id === job.id);
      const structural =
        force ||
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

  // Rule A replay: re-apply one logged event on top of a snapshot. `force`
  // bypasses the progress throttle — a replayed state change must land
  // immediately, progress still rides the normal Q-13 path.
  const replayEvent = useCallback(
    (p: Payload) => {
      if (p.type === "queueJob") {
        onJob(p.job, true);
      } else if (p.type === "queueRemoved") {
        pending.current.delete(p.id);
        setJobs((prev) => prev.filter((j) => j.id !== p.id));
      }
    },
    [onJob],
  );

  // the dev/no-backend double resolves commands to nothing — guard; jobs
  // already applied by events (not in the snapshot) survive the merge, so a
  // slow get_queue can never wipe a row an event just added
  const applySnapshot = useCallback(
    (s?: QueueSnapshot | null, req?: InFlightRequest | null) => {
      if (!s) return;
      const reqSeq = req ? req.seq : eventSeq.current;
      if (s.hold !== null) {
        setHold(s.hold);
      } else if (folderHoldSeq.current !== null && folderHoldSeq.current > reqSeq) {
        // Rule B: the folder hold arrived by event after this request was
        // issued — the stale snapshot must not clear it.
      } else {
        folderHoldSeq.current = null;
        setHold(null);
      }
      setRecoveredPaused(s.recoveredPaused);
      setJobs((prev) => {
        const byId = new Map(prev.map((j) => [j.id, j]));
        for (const j of s.jobs) byId.set(j.id, j);
        return Array.from(byId.values());
      });
      // Rule A: the response is never newer than the events logged while its
      // command was in flight — apply them again, in arrival order, on top.
      if (req) for (const p of req.log) replayEvent(p);
    },
    [replayEvent],
  );

  const beginRequest = useCallback((): InFlightRequest => {
    const r: InFlightRequest = { seq: eventSeq.current, log: [] };
    inflight.current.push(r);
    return r;
  }, []);

  const settleRequest = useCallback(
    (r: InFlightRequest, s: QueueSnapshot | null | undefined) => {
      inflight.current = inflight.current.filter((x) => x !== r);
      applySnapshot(s, r);
    },
    [applySnapshot],
  );

  const dropRequest = useCallback((r: InFlightRequest) => {
    inflight.current = inflight.current.filter((x) => x !== r);
  }, []);

  // live events apply exactly as before (Q-13 untouched) and are appended to
  // the log of every request still in flight
  const handleEvent = useCallback(
    (p: Payload) => {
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
      if (p.type === "queueJob" || p.type === "queueRemoved") {
        eventSeq.current += 1;
        for (const r of inflight.current) r.log.push(p);
        // Rule B: a job held for its folder makes the queue-level hold
        // visible immediately — no snapshot needed to show the banner.
        // folderHoldSeq records the counter AFTER the increment: a request
        // issued at the same count predates the event, one issued later
        // (seq === folderHoldSeq) may clear it.
        if (p.type === "queueJob" && p.job.held && p.job.holdReason === "folder_not_writable") {
          folderHoldSeq.current = eventSeq.current;
          setHold("folder_not_writable");
        }
      }
    },
    [onJob],
  );

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    const initial = beginRequest();
    invoke<QueueSnapshot>("get_queue")
      .then((s) => settleRequest(initial, s))
      .catch(() => {
        dropRequest(initial);
      }); // dev/no-backend: the list stays empty
    listen<Payload>("download-event", (e) => handleEvent(e.payload)).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (flushTimer.current !== null) {
        window.clearTimeout(flushTimer.current);
        flushTimer.current = null;
      }
      unlisten?.();
    };
  }, [beginRequest, settleRequest, dropRequest, handleEvent]);

  const runCommand = useCallback(
    (cmd: string, args: Record<string, unknown> = {}) => {
      const r = beginRequest();
      invoke<QueueSnapshot>(cmd, Object.keys(args).length ? args : undefined)
        .then((s) => settleRequest(r, s))
        .catch(() => {
          // the events keep the row truthful; no dead ends
          dropRequest(r);
        });
    },
    [beginRequest, settleRequest, dropRequest],
  );

  const actions: QueueActions = {
    add: (url, mode, extra) =>
      runCommand("add_to_queue", {
        url,
        options: { ...optionsFor(mode), ...(extra ?? {}) },
      }),
    addPlaylist: (url, entryIds, mode) =>
      runCommand("add_playlist", {
        url,
        entryIds,
        options: optionsFor(mode),
      }),
    pause: (id) => runCommand("pause_job", { id }),
    resume: (id, force) => runCommand("resume_job", force ? { id, force } : { id }),
    cancel: (id) => runCommand("cancel_job", { id }),
    retry: (id) => runCommand("retry_job", { id }),
    restart: (id) => runCommand("restart_job", { id }),
    pauseAll: () => runCommand("pause_all"),
    resumeAll: () => runCommand("resume_all"),
    dismiss: (id) => runCommand("dismiss_job", { id }),
    refresh: () => runCommand("get_queue"),
  };

  return { jobs, recoveredPaused, hold, logs, actions };
}
