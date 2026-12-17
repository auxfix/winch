import { useState } from "react";
import type { Job, JobBatch } from "./types";
import JobRow, { type RowActions } from "./JobRow";
import { useStrings } from "../../i18n";

interface Props {
  jobs: Job[];
  recoveredPaused: number;
  hold: string | null;
  logs: Record<string, string[]>;
  actions: RowActions & { resumeAll(): void };
  chooseFolder: () => void;
  onOpenSettings?: () => void;
  pickCookieFile?: () => void;
  updateEngine?: () => void;
  renderThumbnail?: (job: Job) => React.ReactNode;
}

// Consecutive jobs of one playlist form a collapsible batch (Q-2); jobs
// outside a playlist render directly.
interface Block {
  batch: JobBatch | null;
  jobs: Job[];
}

function group(jobs: Job[]): Block[] {
  const blocks: Block[] = [];
  for (const j of jobs) {
    const key = j.batch?.id ?? null;
    const last = blocks[blocks.length - 1];
    if (last && key !== null && (last.batch?.id ?? null) === key) {
      last.jobs.push(j);
    } else {
      blocks.push({ batch: j.batch ?? null, jobs: [j] });
    }
  }
  return blocks;
}

export default function QueueList({
  jobs,
  recoveredPaused,
  hold,
  logs,
  actions,
  chooseFolder,
  onOpenSettings,
  pickCookieFile,
  updateEngine,
  renderThumbnail,
}: Props) {
  const { FOLDER_PROMPT, QUEUE } = useStrings();
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
  // #45: newest first visually — a freshly added block lands at the top.
  // Display order only: the Rust scheduler keeps its FIFO order, and jobs
  // inside one playlist batch keep their playlist order.
  const blocks = group(jobs).reverse();

  return (
    <div className="queue-area">
      {/* Q-11: after a restart nothing starts by itself — the banner resumes */}
      {recoveredPaused > 0 && (
        <div className="card banner-card" role="status" data-testid="restart-banner">
          <p>{QUEUE.restartBanner(recoveredPaused)}</p>
          <button className="primary" onClick={() => actions.resumeAll()}>
            {QUEUE.resumeAll}
          </button>
        </div>
      )}
      {/* N-6: the queue-wide folder hold lifts itself once the folder works */}
      {hold === "folder_not_writable" && (
        <div className="card prompt-card" role="alert" data-testid="queue-folder-hold">
          <p className="error-line">{QUEUE.holdFolder}</p>
          <button data-testid="folder-action" onClick={chooseFolder}>
            {FOLDER_PROMPT.action}
          </button>
        </div>
      )}
      {blocks.map((block) => {
        if (!block.batch) {
          return block.jobs.map((job) => (
            <JobRow
              key={job.id}
              job={job}
              actions={actions}
              logLines={logs[job.id]}
              renderThumbnail={renderThumbnail}
              onOpenSettings={onOpenSettings}
              pickCookieFile={pickCookieFile}
              updateEngine={updateEngine}
            />
          ));
        }
        const b = block.batch;
        const done = block.jobs.filter((j) => j.state === "completed").length;
        const open = !collapsed[b.id];
        return (
          <section key={b.id} className="batch" data-testid="batch">
            <button
              className="batch-header"
              aria-expanded={open}
              onClick={() => setCollapsed((c) => ({ ...c, [b.id]: !c[b.id] }))}
            >
              <span aria-hidden>{open ? "▾" : "▸"}</span>{" "}
              {QUEUE.batchHeader(b.title, done, b.total)}
            </button>
            {open && (
              <div className="queue-list">
                {block.jobs.map((job) => (
                  <JobRow
                    key={job.id}
                    job={job}
                    actions={actions}
                    logLines={logs[job.id]}
                    renderThumbnail={renderThumbnail}
                    onOpenSettings={onOpenSettings}
                    pickCookieFile={pickCookieFile}
                    updateEngine={updateEngine}
                  />
                ))}
              </div>
            )}
          </section>
        );
      })}
    </div>
  );
}
