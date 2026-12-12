import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor, act } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

const invokeMock = vi.fn();
const emitMock = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (
    _event: string,
    handler: (e: { payload: unknown }) => void
  ) => {
    emitMock.mockImplementation(emitMock);
    handlers.push(handler);
    return Promise.resolve(() => {});
  },
}));

const handlers: Array<(e: { payload: unknown }) => void> = [];

import DownloadTab from "../src/components/DownloadTab";

function emit(payload: unknown) {
  act(() => {
    handlers.forEach((h) => h({ payload }));
  });
}

describe("Download tab", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockResolvedValue(undefined);
    emitMock.mockReset();
    handlers.length = 0;
  });

  it("renders URL field, mp3/video toggle and Download button", () => {
    render(<DownloadTab />);
    expect(screen.getByLabelText(/url/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/mp3/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/video/i)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /download/i })
    ).toBeInTheDocument();
  });

  it("button starts with mp3 pressed and passes mode to start_download", async () => {
    render(<DownloadTab />);
    const url = screen.getByLabelText(/url/i);
    fireEvent.change(url, { target: { value: "https://youtu.be/x" } });
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("start_download", {
        url: "https://youtu.be/x",
        mode: "audio",
      })
    );
  });

  it("button switches to video mode", async () => {
    render(<DownloadTab />);
    fireEvent.click(screen.getByLabelText(/video/i));
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("start_download", {
        url: "https://youtu.be/x",
        mode: "video",
      })
    );
  });

  it("does not invoke with empty URL", async () => {
    render(<DownloadTab />);
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
    await new Promise((r) => setTimeout(r, 10));
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it("switches to running immediately on click, before any event", () => {
    render(<DownloadTab />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
    expect(screen.getByTestId("run-status")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /download/i })).toBeDisabled();
  });

  it("streams engine log lines while running", () => {
    render(<DownloadTab />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
    emit({ type: "started", url: "https://youtu.be/x" });
    emit({ type: "log", line: "WARNING: Read timed out, retrying" });
    expect(screen.getByTestId("engine-log")).toHaveTextContent(
      "Read timed out"
    );
  });

  it("blocked preflight disables Download", () => {
    render(<DownloadTab blocked />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    expect(screen.getByRole("button", { name: /download/i })).toBeDisabled();
  });

  it("shows live percent and disables button while running", () => {    render(<DownloadTab />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
    emit({ type: "started", url: "https://youtu.be/x" });
    emit({ type: "progress", pct: 45.2, speed: "5.60MiB/s", eta: "00:02" });
    expect(screen.getByText(/45.2%/)).toBeInTheDocument();
    const button = screen.getByRole("button", { name: /download/i });
    expect(button).toBeDisabled();
  });

  it("re-enables button and marks done on finished event", () => {
    render(<DownloadTab />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
    emit({ type: "finished", ok: true, message: "", stderrTail: "" });
    expect(
      screen.getByRole("button", { name: /download/i })
    ).not.toBeDisabled();
    expect(screen.getByText(/done/i)).toBeInTheDocument();
  });

  it("shows the classified sentence and raw stderr under Technical details", () => {
    render(<DownloadTab />);
    emit({
      type: "finished",
      ok: false,
      message: "Sign in to confirm you're not a bot",
      sentence: "YouTube needs you to sign in. Add a cookies.txt file.",
      errorClass: "auth_required",
      offerUpdateEngine: false,
      stderrTail: "ERROR: Sign in to confirm...",
    });
    expect(
      screen.getByText("YouTube needs you to sign in. Add a cookies.txt file.")
    ).toBeInTheDocument();
    const details = screen.getByText(/technical details/i);
    fireEvent.click(details);
    expect(screen.getByText("ERROR: Sign in to confirm...")).toBeInTheDocument();
  });

  it("offers at most one primary action per class and handles it", () => {
    render(<DownloadTab onOpenSettings={() => {}} />);
    emit({
      type: "finished",
      ok: false,
      message: "No space left on device",
      sentence: "The disk is full.",
      errorClass: "disk_full",
      stderrTail: "x",
    });
    const actions = screen.getAllByTestId("error-action");
    expect(actions).toHaveLength(1);
    expect(screen.getByRole("button", { name: "Choose another folder" }))
      .toBeInTheDocument();
  });

  it("retry is the primary action for network failures", () => {
    render(<DownloadTab />);
    emit({
      type: "finished",
      ok: false,
      message: "timed out",
      sentence: "Network problem. Check your connection, proxy or VPN.",
      errorClass: "network",
      stderrTail: "x",
    });
    expect(
      screen.getByRole("button", { name: "Retry" })
    ).toBeInTheDocument();
  });

  it("E-3: a stale-engine auth failure also offers Update engine", () => {
    render(<DownloadTab onOpenSettings={() => {}} />);
    emit({
      type: "finished",
      ok: false,
      message: "bot check",
      sentence: "YouTube needs you to sign in. Add a cookies.txt file.",
      errorClass: "auth_required",
      offerUpdateEngine: true,
      stderrTail: "x",
    });
    expect(
      screen.getByRole("button", { name: "Update engine" })
    ).toBeInTheDocument();
    expect(screen.getByText(/older than 14 days/i)).toBeInTheDocument();
  });

  it("E-3: no Update-engine offer when the flag is false", () => {
    render(<DownloadTab />);
    emit({
      type: "finished",
      ok: false,
      message: "x",
      sentence: "s",
      errorClass: "auth_required",
      offerUpdateEngine: false,
      stderrTail: "x",
    });
    expect(
      screen.queryByRole("button", { name: "Update engine" })
    ).not.toBeInTheDocument();
  });
});

// --- PR 5: outcome prompts, phases, notes (M-6, N-6, N-7, F-3, F-9) ----------

describe("PR 5 download outcomes", () => {
  const URL = "https://youtu.be/x";

  const typeAndStart = async () => {
    fireEvent.change(screen.getByLabelText(/url/i), { target: { value: URL } });
    fireEvent.click(screen.getByRole("button", { name: /download/i }));
  };

  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockResolvedValue({ type: "started", platform: "YouTube" });
    emitMock.mockReset();
    handlers.length = 0;
  });

  it("M-6: the live-stream refusal is shown verbatim with no action (E-1)", async () => {
    invokeMock.mockRejectedValue("Live streams aren't supported yet");
    render(<DownloadTab />);
    await typeAndStart();
    expect(await screen.findByTestId("error-sentence")).toHaveTextContent(
      "Live streams aren't supported yet"
    );
    expect(screen.queryByTestId("error-action")).not.toBeInTheDocument();
  });

  it("N-6: folderNotWritable shows the message with the choose-folder action", async () => {
    invokeMock.mockResolvedValue({
      type: "folderNotWritable",
      reason: "folder_not_writable",
    });
    render(<DownloadTab />);
    await typeAndStart();
    const prompt = await screen.findByTestId("folder-prompt");
    expect(prompt).toHaveTextContent(
      "The download folder is missing or not writable."
    );
    expect(screen.getByTestId("folder-action")).toHaveTextContent(
      "Choose a download folder"
    );
    // E-1: exactly one action on the message
    expect(prompt.querySelectorAll("button")).toHaveLength(1);
  });

  it("N-7: needSpace shows the size prompt; continue re-invokes with force", async () => {
    // stub by command: the keystroke's classify_link must not eat the outcome
    invokeMock.mockImplementation((cmd: string) =>
      cmd === "start_download"
        ? Promise.resolve({
            type: "needSpace",
            requiredBytes: 2254857830,
            freeBytes: 1503238553,
            message: "Needs about 2.1 GB, 1.4 GB free",
          })
        : Promise.resolve(undefined)
    );
    render(<DownloadTab />);
    await typeAndStart();
    const prompt = await screen.findByTestId("space-prompt");
    expect(prompt).toHaveTextContent("Needs about 2.1 GB, 1.4 GB free");
    fireEvent.click(screen.getByTestId("space-continue"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenLastCalledWith("start_download", {
        url: URL,
        mode: "audio",
        force: true,
      })
    );
  });

  it("N-7: cancel clears the prompt and returns to idle", async () => {
    invokeMock.mockImplementation((cmd: string) =>
      cmd === "start_download"
        ? Promise.resolve({
            type: "needSpace",
            requiredBytes: 2254857830,
            freeBytes: 1503238553,
            message: "Needs about 2.1 GB, 1.4 GB free",
          })
        : Promise.resolve(undefined)
    );
    render(<DownloadTab />);
    await typeAndStart();
    await screen.findByTestId("space-prompt");
    fireEvent.click(screen.getByTestId("space-cancel"));
    expect(screen.queryByTestId("space-prompt")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: /download/i })).toBeEnabled();
    // exactly one start attempt happened — no silent retry
    expect(
      invokeMock.mock.calls.filter(([cmd]) => cmd === "start_download")
    ).toHaveLength(1);
  });

  it("F-9: convert is its own phase, never a stall", async () => {
    render(<DownloadTab />);
    await typeAndStart();
    emit({ type: "progress", pct: 55, speed: "1 MiB/s", eta: "0:10", phase: "convert" });
    expect(screen.getByTestId("phase")).toHaveTextContent("Converting");
    // still counted as progress
    expect(screen.getByTestId("run-status").textContent).toContain("55");
    emit({ type: "progress", pct: 56, speed: "1 MiB/s", eta: "0:09", phase: "merge" });
    expect(screen.getByTestId("phase")).toHaveTextContent("Merging");
  });

  it("F-3: the finished note is shown once", async () => {
    render(<DownloadTab />);
    await typeAndStart();
    emit({
      type: "finished",
      ok: true,
      message: "",
      stderrTail: "",
      note: "Saved as MKV — MP4 could not hold these streams.",
    });
    expect(screen.getAllByTestId("finished-note")).toHaveLength(1);
    expect(screen.getByTestId("finished-note")).toHaveTextContent("Saved as MKV");
  });
});
