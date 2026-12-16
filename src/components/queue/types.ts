// Frontend mirror of queue::Job (src-tauri/src/queue/mod.rs, serde camelCase).
// The preview PR fills the thumbnail; everything here already exists on the
// Rust struct.

export interface JobBatch {
  id: string;
  title: string;
  total: number;
  index: number;
}

// JobBlock serializes with `tag = "kind"`, snake_case variants; the space
// fields keep their Rust snake_case names (no rename_all_fields on the enum).
export interface JobBlock {
  kind: "folder_not_writable" | "needs_space";
  reason?: string;
  required_bytes?: number;
  free_bytes?: number;
}

export type JobState =
  | "queued"
  | "preparing"
  | "downloading"
  | "postprocessing"
  | "paused"
  | "completed"
  | "failed"
  | "cancelled";

export interface Job {
  id: string;
  url: string;
  mode: string;
  platform: string;
  title: string;
  thumbnailUrl?: string | null;
  batch?: JobBatch | null;
  state: JobState;
  held: boolean;
  holdReason?: string | null;
  block?: JobBlock | null;
  pct?: number | null;
  bytesDone?: number | null;
  bytesTotal?: number | null;
  speed?: string | null;
  eta?: string | null;
  phase?: string | null;
  errorClass?: string | null;
  errorSentence?: string | null;
  errorTail?: string | null;
  offerUpdateEngine?: boolean;
  note?: string | null;
  filePath?: string | null;
  retriesUsed?: number;
  retryAttempt?: number | null;
  retryTotal?: number | null;
  retryInSecs?: number | null;
  spaceBypassed?: boolean;
  createdAtMs?: number;
}

export function isTerminal(job: Job): boolean {
  return job.state === "completed" || job.state === "failed" || job.state === "cancelled";
}

// An active job runs (or is about to run) a child process — the states a
// cancel asks for confirmation on (Q-6).
export function isActive(job: Job): boolean {
  return (
    job.state === "preparing" ||
    job.state === "downloading" ||
    job.state === "postprocessing"
  );
}
