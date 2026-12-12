import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  COOKIE_BANNER,
  ERROR_ACTIONS,
  FOLDER_PROMPT,
  NOT_A_LINK_HINT,
  PHASE_LABELS,
  SPACE_PROMPT,
  STALE_ENGINE_HINT,
  TECHNICAL_DETAILS,
  URL_PLACEHOLDER,
} from "../strings";

type Mode = "audio" | "video";

interface Progress {
  pct: number;
  speed: string | null;
  eta: string | null;
}

type Status = "idle" | "running" | "done" | "error";

interface StartPayload {
  type: "started";
  url: string;
}
// phase (F-9): download | merge | convert — additive since PR 5 core
interface ProgressPayload {
  type: "progress";
  pct: number;
  speed: string | null;
  eta: string | null;
  phase?: string;
}
interface FinishedPayload {
  type: "finished";
  ok: boolean;
  message: string;
  // E-1/E-4: the classifier's sentence and class (absent in old payloads)
  sentence?: string;
  errorClass?: string;
  // E-3: the engine build is older than 14 days and the class qualifies
  offerUpdateEngine?: boolean;
  // F-3: the one-time "Saved as MKV" note (absent in old payloads)
  note?: string;
  stderrTail: string;
}
interface LogPayload {
  type: "log";
  line: string;
  phase?: string;
}

// The typed Ok outcomes of start_download (N-6/N-7): the folder probe and
// the space gate answer before anything runs; force re-invokes past the gate.
type StartOutcome =
  | { type: "started"; platform: string }
  | { type: "folderNotWritable"; reason: string }
  | { type: "needSpace"; requiredBytes: number; freeBytes: number; message: string };

type Payload = StartPayload | ProgressPayload | FinishedPayload | LogPayload;

// yt-dlp emits a progress line per chunk. Cap React updates to ~10/s so a
// fast download cannot starve the UI thread.
const PROGRESS_THROTTLE_MS = 100;

const LOG_LIMIT = 60;

// E-1: at most ONE primary action per class (the classifier owns the table;
// this only maps the class to its label + handler).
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

interface ErrorState {
  message: string;
  sentence: string;
  errorClass: string;
  offerUpdateEngine: boolean;
  stderrTail: string;
}

export default function DownloadTab({
  blocked = false,
  onOpenSettings,
}: {
  blocked?: boolean;
  onOpenSettings?: () => void;
}) {
  const [url, setUrl] = useState("");
  const [mode, setMode] = useState<Mode>("audio");
  const [status, setStatus] = useState<Status>("idle");
  const [progress, setProgress] = useState<Progress | null>(null);
  const [error, setError] = useState<ErrorState | null>(null);
  const [cookieBanner, setCookieBanner] = useState(false);
  // platform badge / invalid-link hint from the offline classifier (P-3…P-5)
  const [platform, setPlatform] = useState<string | null>(null);
  const [linkHint, setLinkHint] = useState<string | null>(null);
  // F-9 phase label, F-3 one-time note, N-6/N-7 pre-start gates
  const [phase, setPhase] = useState("download");
  const [note, setNote] = useState<string | null>(null);
  const [folderProblem, setFolderProblem] = useState(false);
  const [space, setSpace] = useState<{ message: string } | null>(null);

  const lastProgressAt = useRef(0);
  const pendingProgress = useRef<Progress | null>(null);
  const flushTimer = useRef<number | null>(null);
  const [logLines, setLogLines] = useState<string[]>([]);
  const [updateBusy, setUpdateBusy] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    const clearFlush = () => {
      if (flushTimer.current !== null) {
        window.clearTimeout(flushTimer.current);
        flushTimer.current = null;
      }
    };

    listen<Payload>("download-event", (e) => {
      const p = e.payload;
      switch (p.type) {
        case "started":
          clearFlush();
          pendingProgress.current = null;
          lastProgressAt.current = 0;
          setStatus("running");
          setProgress(null);
          setError(null);
          setCookieBanner(false);
          setLogLines([]);
          setPhase("download");
          setNote(null);
          setFolderProblem(false);
          setSpace(null);
          break;
        case "progress": {
          // leading edge applies immediately; the rest of the burst is
          // coalesced into one trailing update per throttle window
          if (p.phase) {
            setPhase(p.phase);
          }
          const next = { pct: p.pct, speed: p.speed, eta: p.eta };
          pendingProgress.current = next;
          const now = performance.now();
          if (now - lastProgressAt.current >= PROGRESS_THROTTLE_MS) {
            lastProgressAt.current = now;
            setProgress(next);
          } else if (flushTimer.current === null) {
            flushTimer.current = window.setTimeout(() => {
              flushTimer.current = null;
              lastProgressAt.current = performance.now();
              if (pendingProgress.current) {
                setProgress(pendingProgress.current);
              }
            }, PROGRESS_THROTTLE_MS);
          }
          break;
        }
        case "finished":
          clearFlush();
          pendingProgress.current = null;
          setStatus(p.ok ? "done" : "error");
          // F-3: the "Saved as MKV" line — shown once, here
          if (p.ok && p.note) {
            setNote(p.note);
          }
          if (!p.ok) {
            setError({
              message: p.message,
              sentence: p.sentence ?? p.message,
              errorClass: p.errorClass ?? "",
              offerUpdateEngine: p.offerUpdateEngine ?? false,
              stderrTail: p.stderrTail,
            });
            setCookieBanner(p.errorClass === "auth_required");
          }
          break;
        case "log":
          if (p.phase) {
            setPhase(p.phase);
          }
          // keep only the tail so long downloads don't grow unbounded
          setLogLines((lines) => {
            const next = [...lines, p.line];
            return next.length > LOG_LIMIT
              ? next.slice(next.length - LOG_LIMIT)
              : next;
          });
          break;
      }
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      clearFlush();
      unlisten?.();
    };
  }, []);

  // offline classify per keystroke — a pure command, no network, and the
  // dev/no-backend double may resolve to nothing (guard against that)
  const classify = (value: string) => {
    if (!value.trim()) {
      setPlatform(null);
      setLinkHint(null);
      return;
    }
    invoke<{ normalized: string | null; displayName: string }>("classify_link", {
      input: value,
    })
      .then((outcome) => {
        if (!outcome) {
          return; // no backend in this environment
        }
        setPlatform(outcome.normalized ? outcome.displayName : null);
        setLinkHint(outcome.normalized ? null : NOT_A_LINK_HINT);
      })
      .catch(() => {}); // classifier unavailable: the badge is optional
  };

  const start = (force = false) => {
    if (!url.trim() || status === "running" || blocked) {
      return;
    }
    // optimistic: the engine can take a while to say anything at all
    setStatus("running");
    setProgress(null);
    setError(null);
    setLogLines([]);
    setCookieBanner(false);
    setNote(null);
    setFolderProblem(false);
    setSpace(null);
    setPhase("download");
    // N-7: `force` re-invokes past the space gate; without it the call
    // shape stays exactly the legacy one (settings carry the output
    // options — the backend resolves preset/resolution/toggles/template)
    const args: Record<string, unknown> = { url: url.trim(), mode };
    if (force) {
      args.force = true;
    }
    invoke<StartOutcome>("start_download", args)
      .then((outcome) => {
        if (!outcome) {
          return; // no backend in this environment
        }
        switch (outcome.type) {
          case "started":
            break; // the Started event drives the running card
          case "folderNotWritable":
            // N-6: the job did not start
            setStatus("idle");
            setFolderProblem(true);
            break;
          case "needSpace":
            // N-7: the job waits for the user's decision
            setStatus("idle");
            setSpace({ message: outcome.message });
            break;
        }
      })
      .catch((e) => {
        setStatus("error");
        setError({
          message: String(e),
          sentence: String(e),
          errorClass: "",
          offerUpdateEngine: false,
          stderrTail: String(e),
        });
      });
  };

  // N-6: choose a folder right here; the job is retried with it once saved
  const pickDownloadFolder = async () => {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked !== "string") {
      return; // user cancelled — the prompt stays
    }
    try {
      const current = await invoke<{ settings: Record<string, unknown> }>("get_settings");
      await invoke("set_settings", {
        settings: { ...current.settings, save_path: picked },
      });
      setFolderProblem(false);
      start(); // retry with the fresh folder
    } catch {
      // persistence failed — keep the prompt so the user can retry
    }
  };

  const pickCookieFile = async () => {
    const picked = await open({
      multiple: false,
      filters: [{ name: "cookies.txt", extensions: ["txt"] }],
    });
    if (typeof picked !== "string") {
      return; // user cancelled — banner stays
    }
    try {
      await invoke("set_cookie_file", { path: picked });
      setCookieBanner(false);
    } catch {
      // persistence failed — keep the banner so the user can retry
    }
  };

  const updateEngine = async () => {
    if (updateBusy) {
      return;
    }
    setUpdateBusy(true);
    try {
      await invoke("update_engine");
    } catch {
      // the button is an offer; a failed update keeps the error card as-is
    } finally {
      setUpdateBusy(false);
    }
  };

  // E-1: the at-most-one primary action for the classified failure
  const runPrimaryAction = (action: string) => {
    switch (action) {
      case "add_cookies":
        pickCookieFile();
        break;
      case "retry":
        start();
        break;
      case "update_engine":
        updateEngine();
        break;
      default:
        onOpenSettings?.();
    }
  };

  const running = status === "running";
  const pct = progress?.pct ?? null;
  const primaryAction = error ? ACTION_BY_CLASS[error.errorClass] : undefined;
  // E-3: the extra Update-engine offer only when the backend says the build
  // is stale AND the primary action is not already "Update engine"
  const showStaleEngineOffer =
    error?.offerUpdateEngine && primaryAction !== "update_engine";

  return (
    <div className="download">
      <div className="card">
        <input
          className="url-input"
          aria-label="URL"
          value={url}
          onChange={(e) => {
            setUrl(e.target.value);
            classify(e.target.value);
          }}
          placeholder={URL_PLACEHOLDER}
          spellCheck={false}
        />

        {(platform || linkHint) && (
          <div className="url-meta" aria-live="polite">
            {platform && (
              <span className="platform-badge" data-testid="platform-badge">
                {platform}
              </span>
            )}
            {linkHint && (
              <span className="hint" data-testid="link-hint">
                {linkHint}
              </span>
            )}
          </div>
        )}

        <div className="mode-toggle" role="radiogroup" aria-label="Mode">
          <button
            className={mode === "audio" ? "pill active" : "pill"}
            aria-label="mp3"
            aria-pressed={mode === "audio"}
            onClick={() => setMode("audio")}
          >
            🎵 mp3
          </button>
          <button
            className={mode === "video" ? "pill active" : "pill"}
            aria-label="video"
            aria-pressed={mode === "video"}
            onClick={() => setMode("video")}
          >
            🎬 video
          </button>
        </div>

        <button
          className="primary download-btn"
          onClick={() => start()}
          disabled={running || !url.trim() || blocked}
        >
          {running ? (
            <>
              <span className="spin" aria-hidden>⭯</span> Downloading…
            </>
          ) : (
            <>
              <span aria-hidden>⬇</span> Download
            </>
          )}
        </button>
        {blocked && (
          <p className="hint">Fix the missing components above to enable downloading.</p>
        )}
      </div>

      {folderProblem && (
        <div className="card prompt-card" role="alert" data-testid="folder-prompt">
          <p className="error-line">{FOLDER_PROMPT.message}</p>
          <button data-testid="folder-action" onClick={pickDownloadFolder}>
            {FOLDER_PROMPT.action}
          </button>
        </div>
      )}

      {space && (
        <div className="card prompt-card" role="alert" data-testid="space-prompt">
          <p className="error-line">{space.message}</p>
          <div className="prompt-actions">
            {/* N-7/E-1: Continue anyway is the one primary action */}
            <button className="primary" data-testid="space-continue" onClick={() => start(true)}>
              {SPACE_PROMPT.continueAnyway}
            </button>
            <button
              data-testid="space-cancel"
              onClick={() => {
                setSpace(null);
                setStatus("idle");
              }}
            >
              {SPACE_PROMPT.cancel}
            </button>
          </div>
        </div>
      )}

      {running && (
        <div data-testid="run-status" className="card progress-card">
          <div className="progress-track">
            <div
              className={pct === null ? "progress-fill indeterminate" : "progress-fill"}
              style={pct === null ? undefined : { width: `${Math.min(pct, 100)}%` }}
            />
          </div>
          <div className="progress-meta">
            <span className="pct">{pct === null ? "starting…" : `${pct.toFixed(1)}%`}</span>
            {/* F-9: convert/merge are their own phases, never a stall */}
            {phase !== "download" && (
              <span className="meta-chip" data-testid="phase">
                {PHASE_LABELS[phase] ?? phase}
              </span>
            )}
            {progress?.speed && <span className="meta-chip">{progress.speed}</span>}
            {progress?.eta && <span className="meta-chip">ETA {progress.eta}</span>}
          </div>
          {pct === null && (
            <p className="hint">Talking to the site — bot-check retries can take a minute.</p>
          )}
        </div>
      )}

      {status === "done" && (
        <div className="card done-card">
          ✅ <span>Done</span> — saved to your folder
          {note && (
            <p className="note-line" data-testid="finished-note">
              {note}
            </p>
          )}
        </div>
      )}

      {error && (
        <div className="card error-card" role="alert">
          {cookieBanner && (
            <div className="cookie-banner" data-testid="cookie-banner">
              <p>{COOKIE_BANNER.text}</p>
              <button onClick={pickCookieFile}>{COOKIE_BANNER.pick}</button>
            </div>
          )}
          <div className="error-head">
            <span aria-hidden className="error-icon">⚠️</span>
            {/* E-1: the classifier's plain sentence, not the raw engine text */}
            <p className="error-line" data-testid="error-sentence">
              {error.sentence}
            </p>
          </div>
          {primaryAction && (
            <button
              data-testid="error-action"
              onClick={() => runPrimaryAction(primaryAction)}
              disabled={updateBusy && primaryAction === "update_engine"}
            >
              {ERROR_ACTIONS[primaryAction]}
            </button>
          )}
          {showStaleEngineOffer && (
            <div className="stale-engine-offer">
              <p className="hint">{STALE_ENGINE_HINT}</p>
              <button onClick={updateEngine} disabled={updateBusy}>
                {ERROR_ACTIONS.update_engine}
              </button>
            </div>
          )}
          {/* E-1: the raw engine output stays collapsed */}
          <details>
            <summary>{TECHNICAL_DETAILS}</summary>
            <pre>{error.stderrTail}</pre>
          </details>
        </div>
      )}

      {logLines.length > 0 && (
        <details className="card log-card" open>
          <summary>Engine log</summary>
          <pre data-testid="engine-log">{logLines.join("\n")}</pre>
        </details>
      )}
    </div>
  );
}
