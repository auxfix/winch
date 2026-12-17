import { memo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import Tooltip from "../Tooltip";
import ConfirmDialog from "../ConfirmDialog";
import JobThumb from "./JobThumb";
import { formatBytes } from "../../strings";
import { getStrings, useStrings } from "../../i18n";
import { isActive, isTerminal, type Job } from "./types";

// E-1: at most ONE primary action per class (the Rust classifier owns the
// table; this maps the class to its label + handler).
const ACTION_BY_CLASS: Record<string, string> = {
  disk_full: "choose_folder",
  permission_denied: "choose_folder",
  path_too_long: "shorten_name",
  proxy_error: "check_proxy",
  auth_required: "add_cookies",
  geo_blocked: "setup_proxy",
  unsupported_url: "update_engine",
  engine_broken: "open_settings",
  network: "retry",
  postprocess_failed: "retry",
  unknown: "retry",
};

export interface RowActions {
  pause(id: string): void;
  resume(id: string, force?: boolean): void;
  cancel(id: string): void;
  retry(id: string): void;
  restart(id: string): void;
  dismiss(id: string): void;
}

interface Props {
  job: Job;
  actions: RowActions;
  logLines?: string[];
  // the hook for the real thumbnail — the preview PR fills it
  renderThumbnail?: (job: Job) => React.ReactNode;
  onOpenSettings?: () => void;
  pickCookieFile?: () => void;
  updateEngine?: () => void;
}

function platformName(job: Job): string {
  return getStrings().PLATFORM_NAMES[job.platform] ?? job.platform;
}

function holdProse(job: Job): string | null {
  if (!job.holdReason) return null;
  const { QUEUE, PLATFORM_NAMES } = getStrings();
  switch (job.holdReason) {
    case "waiting_for_platform":
      return QUEUE.holdWaiting(PLATFORM_NAMES[job.platform] ?? job.platform);
    case "recovered":
      return QUEUE.holdRecovered;
    case "folder_not_writable":
      return QUEUE.holdFolder;
    default:
      return null;
  }
}

function phaseLabel(job: Job): string {
  // a finished job is "Completed"/"Failed", never its last engine phase
  // (a converted download used to end labelled "Downloading")
  const { QUEUE, PHASE_LABELS } = getStrings();
  if (isTerminal(job)) return QUEUE.stateLabels[job.state] ?? job.state;
  if (job.phase && PHASE_LABELS[job.phase]) return PHASE_LABELS[job.phase];
  return QUEUE.stateLabels[job.state] ?? job.state;
}

function JobRowInner({
  job,
  actions,
  logLines = [],
  renderThumbnail,
  onOpenSettings,
  pickCookieFile,
  updateEngine,
}: Props) {
  const { COOKIE_BANNER, ERROR_ACTIONS, QUEUE, STALE_ENGINE_HINT, TECHNICAL_DETAILS } = useStrings();
  const [confirmCancel, setConfirmCancel] = useState(false);
  const [openProblem, setOpenProblem] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);

  const terminal = isTerminal(job);
  const active = isActive(job);
  const paused = job.state === "paused";
  // Q-11: a waiting job recovered after a restart is queued and held —
  // "will stay paused until you resume it" — so it offers Resume, not Pause.
  // A row only waiting for a platform slot is released by the scheduler.
  const resumable =
    paused || (job.state === "queued" && job.held && job.holdReason !== "waiting_for_platform");
  const failed = job.state === "failed";
  const completed = job.state === "completed";
  const pct = job.pct ?? null;

  // U-6: Space on a focused row pauses or resumes it
  const onSpace = (e: React.KeyboardEvent) => {
    if (e.key !== " " || e.target !== e.currentTarget) return;
    e.preventDefault();
    if (resumable) actions.resume(job.id);
    else if (!terminal) actions.pause(job.id);
  };

  // Q-6: an active job asks, a waiting or paused one is immediate
  const askCancel = () => {
    if (active) setConfirmCancel(true);
    else actions.cancel(job.id);
  };

  // L-1: Open — "noHandler" says so and the row offers Show in folder
  const openFile = async () => {
    try {
      const outcome = await invoke<string>("open_file", { path: job.filePath });
      setOpenProblem(outcome === "noHandler");
    } catch {
      setOpenProblem(true);
    }
  };

  const primaryAction = failed ? ACTION_BY_CLASS[job.errorClass ?? ""] : undefined;
  // E-3: the extra Update-engine offer when the backend flags a stale build
  const staleEngineOffer =
    failed && job.offerUpdateEngine && primaryAction !== "update_engine";

  const runPrimary = () => {
    switch (primaryAction) {
      case "add_cookies":
        pickCookieFile?.();
        break;
      case "retry":
        actions.retry(job.id);
        break;
      case "update_engine":
        updateEngine?.();
        break;
      default:
        onOpenSettings?.();
    }
  };

  const done = job.bytesDone != null ? formatBytes(job.bytesDone) : null;
  const total = job.bytesTotal != null ? formatBytes(job.bytesTotal) : null;
  const prose = holdProse(job);

  return (
    <div
      className="queue-row"
      data-testid="queue-row"
      data-state={job.state}
      tabIndex={0}
      role="group"
      aria-label={job.title || job.url}
      onKeyDown={onSpace}
    >
      <div className="row-thumb" aria-hidden>
        {renderThumbnail ? renderThumbnail(job) : <JobThumb url={job.thumbnailUrl} />}
      </div>
      <div className="row-main">
        <div className="row-line1">
          <span className="row-title">{job.title || job.url}</span>
          <span className="platform-badge">{platformName(job)}</span>
          <span className="meta-chip" data-testid="row-phase">
            {phaseLabel(job)}
          </span>
        </div>
        {active && (
          <>
            {/* Q-5: indeterminate while the percentage is unknown */}
            <div className="progress-track">
              <div
                className={pct === null ? "progress-fill indeterminate" : "progress-fill"}
                style={pct === null ? undefined : { width: `${Math.min(pct, 100)}%` }}
              />
            </div>
            <div className="row-sub">
              <span className="pct">{pct === null ? QUEUE.starting : `${pct.toFixed(1)}%`}</span>
              {done && <span>{QUEUE.bytesOf(done, total)}</span>}
              {job.speed && <span>{job.speed}</span>}
              {job.eta && <span>{QUEUE.eta} {job.eta}</span>}
            </div>
          </>
        )}
        {paused && (
          <div className="row-sub">
            <span>{QUEUE.stateLabels.paused}</span>
            {done && <span>{QUEUE.bytesOf(done, total)}</span>}
          </div>
        )}
        {prose && (
          <div className="row-sub" data-testid="hold-prose">
            {prose}
          </div>
        )}
        {job.retryInSecs != null && job.retryAttempt != null && job.retryTotal != null && (
          <div className="row-sub" data-testid="retry-countdown">
            {QUEUE.retryCountdown(job.retryInSecs, job.retryAttempt, job.retryTotal)}
          </div>
        )}
        {job.note && <div className="note-line">{job.note}</div>}
        {job.block?.kind === "needs_space" && (
          <div className="row-prompt" role="alert" data-testid="space-prompt">
            <p className="error-line">{job.errorSentence ?? QUEUE.needsSpace.title}</p>
            <div className="prompt-actions">
              {/* N-7: Continue anyway → resume_job(id, force) */}
              <button
                className="primary"
                data-testid="space-continue"
                onClick={() => actions.resume(job.id, true)}
              >
                {QUEUE.needsSpace.continueAnyway}
              </button>
              <button data-testid="space-cancel" onClick={() => actions.cancel(job.id)}>
                {QUEUE.needsSpace.cancel}
              </button>
            </div>
          </div>
        )}
        {failed && (
          <div className="row-error" role="alert">
            {/* E-1: the classifier's plain sentence, not the raw engine text */}
            <p className="error-line" data-testid="error-sentence">
              {job.errorSentence ?? QUEUE.stateLabels.failed}
            </p>
            {primaryAction && (
              <button data-testid="error-action" onClick={runPrimary}>
                {ERROR_ACTIONS[primaryAction]}
              </button>
            )}
            {job.errorClass === "auth_required" && (
              <p className="hint" data-testid="cookie-hint">
                {COOKIE_BANNER.text}
              </p>
            )}
            {staleEngineOffer && (
              <div className="stale-engine-offer">
                <p className="hint">{STALE_ENGINE_HINT}</p>
                <button onClick={updateEngine}>{ERROR_ACTIONS.update_engine}</button>
              </div>
            )}
            {job.errorTail && (
              <details>
                <summary>{TECHNICAL_DETAILS}</summary>
                <pre>{job.errorTail}</pre>
              </details>
            )}
          </div>
        )}
        {completed && openProblem && (
          <div className="row-sub" role="alert" data-testid="no-handler">
            {QUEUE.noHandler}
          </div>
        )}
        {active && logLines.length > 0 && (
          <details className="row-log" open>
            <summary>{QUEUE.engineLog}</summary>
            <pre data-testid={`row-log-${job.id}`}>{logLines.slice(-6).join("\n")}</pre>
          </details>
        )}
      </div>
      {/* Q-14: actions on hover and on keyboard focus */}
      <div className="row-actions">
        {resumable ? (
          <Tooltip label={QUEUE.tip.resume}>
            <button
              className="icon-btn"
              aria-label={QUEUE.tip.resume}
              onClick={() => actions.resume(job.id)}
            >
              ▶
            </button>
          </Tooltip>
        ) : (
          (active || job.state === "queued") && (
            <Tooltip label={QUEUE.tip.pause}>
              <button
                className="icon-btn"
                aria-label={QUEUE.tip.pause}
                onClick={() => actions.pause(job.id)}
              >
                ⏸
              </button>
            </Tooltip>
          )
        )}
        {failed && (
          <Tooltip label={QUEUE.tip.retry}>
            <button
              className="icon-btn"
              aria-label={QUEUE.tip.retry}
              onClick={() => actions.retry(job.id)}
            >
              ↻
            </button>
          </Tooltip>
        )}
        {!terminal && (
          <Tooltip label={QUEUE.tip.cancel}>
            <button className="icon-btn" aria-label={QUEUE.tip.cancel} onClick={askCancel}>
              ✕
            </button>
          </Tooltip>
        )}
        {completed && (
          <>
            <button className="icon-btn" data-testid="open-btn" onClick={openFile}>
              {QUEUE.open}
            </button>
            <Tooltip label={QUEUE.tip.dismiss}>
              <button
                className="icon-btn"
                aria-label={QUEUE.tip.dismiss}
                onClick={() => actions.dismiss(job.id)}
              >
                🗑
              </button>
            </Tooltip>
          </>
        )}
        {failed && (
          <Tooltip label={QUEUE.tip.dismiss}>
            <button
              className="icon-btn"
              aria-label={QUEUE.tip.dismiss}
              onClick={() => actions.dismiss(job.id)}
            >
              🗑
            </button>
          </Tooltip>
        )}
        {(failed || completed) && (
          <div className="job-menu">
            <button
              className="icon-btn"
              aria-label={QUEUE.tip.menu}
              title={QUEUE.tip.menu}
              aria-expanded={menuOpen}
              onClick={() => setMenuOpen((o) => !o)}
            >
              ⋯
            </button>
            {menuOpen && (
              <div className="menu-items">
                {failed && (
                  <button
                    onClick={() => {
                      setMenuOpen(false);
                      actions.restart(job.id);
                    }}
                  >
                    {QUEUE.restartFromScratch}
                  </button>
                )}
                {completed && job.filePath && (
                  <>
                    <button
                      onClick={() => {
                        setMenuOpen(false);
                        invoke("show_in_folder", { path: job.filePath });
                      }}
                    >
                      {QUEUE.showInFolder}
                    </button>
                    <button
                      onClick={() => {
                        setMenuOpen(false);
                        invoke("copy_file_path", { path: job.filePath });
                      }}
                    >
                      {QUEUE.copyPath}
                    </button>
                  </>
                )}
              </div>
            )}
          </div>
        )}
      </div>
      {confirmCancel && (
        <ConfirmDialog
          title={QUEUE.cancelConfirm.title}
          confirmLabel={QUEUE.cancelConfirm.confirm}
          cancelLabel={QUEUE.cancelConfirm.keep}
          onConfirm={() => {
            setConfirmCancel(false);
            actions.cancel(job.id);
          }}
          onCancel={() => setConfirmCancel(false)}
        />
      )}
    </div>
  );
}

// Q-13: the list is keyed by job id and the row is memoized — one snapshot
// event re-renders exactly the affected row.
const JobRow = memo(JobRowInner);
export default JobRow;
