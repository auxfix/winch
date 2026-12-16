import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor, act } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

const invokeMock = vi.fn();
const openMock = vi.fn();
const handlers: Array<(e: { payload: unknown }) => void> = [];

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (_event: string, handler: (e: { payload: unknown }) => void) => {
    handlers.push(handler);
    return Promise.resolve(() => {});
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: (...args: unknown[]) => openMock(...args),
}));

import DownloadTab from "../src/components/DownloadTab";
import { clearJobThumbCache } from "../src/components/queue/JobThumb";
import type { Job } from "../src/components/queue/types";

function emit(payload: unknown) {
  act(() => {
    handlers.forEach((h) => h({ payload }));
  });
}

function job(over: Partial<Job> = {}): Job {
  return {
    id: "j1",
    url: "https://youtu.be/x",
    mode: "audio",
    platform: "youtube",
    title: "A clip",
    state: "queued",
    held: false,
    offerUpdateEngine: false,
    spaceBypassed: false,
    retriesUsed: 0,
    createdAtMs: 0,
    ...over,
  };
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

describe("Queue UI", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockImplementation((cmd: string) =>
      cmd === "fetch_thumbnail"
        ? Promise.resolve("data:image/png;base64,AA")
        : Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null })
    );
    openMock.mockReset();
    handlers.length = 0;
    clearJobThumbCache();
  });

  const renderTab = () => render(<DownloadTab />);

  it("Q-14: a row shows title, platform badge, phase and state label", () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "queued" }) });
    expect(screen.getByTestId("queue-row")).toHaveTextContent("A clip");
    expect(screen.getByText("YouTube")).toBeInTheDocument();
    expect(screen.getByTestId("row-phase")).toHaveTextContent("Queued");
  });

  it("#45: newly added items appear at the top — newest first", () => {
    renderTab();
    emit({ type: "queueJob", job: job({ id: "old", title: "Older", createdAtMs: 1 }) });
    emit({ type: "queueJob", job: job({ id: "new", title: "Newer", createdAtMs: 2 }) });
    const titles = screen
      .getAllByTestId("queue-row")
      .map((row) => row.querySelector(".row-title")?.textContent);
    expect(titles).toEqual(["Newer", "Older"]);
  });

  it("#46: a queue row loads its thumbnail only through fetch_thumbnail", async () => {
    renderTab();
    emit({
      type: "queueJob",
      job: job({
        id: "thumb-1",
        thumbnailUrl: "https://i.ytimg.com/vi/thumb-1/hq.jpg",
      }),
    });
    await waitFor(() =>
      expect(screen.getByAltText("Thumbnail")).toHaveAttribute("src", "data:image/png;base64,AA")
    );
    expect(invokeMock).toHaveBeenCalledWith("fetch_thumbnail", {
      url: "https://i.ytimg.com/vi/thumb-1/hq.jpg",
    });
  });

  it("#59: a thumbnail failure leaves the row usable with its placeholder", async () => {
    invokeMock.mockImplementation((cmd: string) =>
      cmd === "fetch_thumbnail"
        ? Promise.reject(new Error("remote image unavailable"))
        : Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null })
    );
    renderTab();
    emit({
      type: "queueJob",
      job: job({
        id: "thumb-fail",
        title: "Still visible",
        thumbnailUrl: "https://i.ytimg.com/vi/thumb-fail/hq.jpg",
      }),
    });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("fetch_thumbnail", {
        url: "https://i.ytimg.com/vi/thumb-fail/hq.jpg",
      })
    );
    expect(screen.getByText("Still visible")).toBeInTheDocument();
    expect(screen.queryByAltText("Thumbnail")).not.toBeInTheDocument();
  });

  it("Q-14: a downloading row shows percent, bytes, speed and ETA", () => {
    renderTab();
    emit({
      type: "queueJob",
      job: job({
        state: "downloading",
        pct: 45.2,
        bytesDone: 12897485,
        bytesTotal: 45000000,
        speed: "5.60MiB/s",
        eta: "00:02",
      }),
    });
    expect(screen.getByText("45.2%")).toBeInTheDocument();
    expect(screen.getByText(/12\.3 MB of 42\.9 MB/)).toBeInTheDocument();
    expect(screen.getByText("5.60MiB/s")).toBeInTheDocument();
    expect(screen.getByText("ETA 00:02")).toBeInTheDocument();
    const fill = document.querySelector(".progress-fill") as HTMLElement;
    expect(fill).not.toHaveClass("indeterminate");
    expect(fill.style.width).toBe("45.2%");
  });

  it("Q-5: an unknown percentage is indeterminate and never claimed", () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "downloading", speed: "1 MiB/s" }) });
    expect(document.querySelector(".progress-fill")).toHaveClass("indeterminate");
    expect(screen.getByText("starting…")).toBeInTheDocument();
    expect(screen.queryByText(/%/)).not.toBeInTheDocument();
  });

  it("F-9: a convert phase is its own label on the row", () => {
    renderTab();
    emit({
      type: "queueJob",
      job: job({ state: "postprocessing", phase: "convert", pct: 99 }),
    });
    expect(screen.getByTestId("row-phase")).toHaveTextContent("Converting");
  });

  it("Q-3: a per-platform hold reads as prose with the platform name", () => {
    renderTab();
    emit({
      type: "queueJob",
      job: job({ state: "queued", held: true, holdReason: "waiting_for_platform" }),
    });
    expect(screen.getByTestId("hold-prose")).toHaveTextContent(
      "waiting for another YouTube download"
    );
  });

  it("Q-8: the retry countdown renders from the job's fields", () => {
    renderTab();
    emit({
      type: "queueJob",
      job: job({
        state: "queued",
        held: true,
        holdReason: "retrying",
        retryInSecs: 12,
        retryAttempt: 2,
        retryTotal: 3,
      }),
    });
    expect(screen.getByTestId("retry-countdown")).toHaveTextContent(
      "Retrying in 12 s (2 of 3)"
    );
  });

  it("N-7: a space-waiting row prompts with Continue anyway (resume force) and Cancel", async () => {
    renderTab();
    emit({
      type: "queueJob",
      job: job({
        state: "queued",
        block: { kind: "needs_space", required_bytes: 2254857830, free_bytes: 1503238553 },
        errorSentence: "Needs about 2.1 GB, 1.4 GB free",
      }),
    });
    const prompt = screen.getByTestId("space-prompt");
    expect(prompt).toHaveTextContent("Needs about 2.1 GB, 1.4 GB free");
    fireEvent.click(screen.getByTestId("space-continue"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("resume_job", { id: "j1", force: true })
    );
    emit({
      type: "queueJob",
      job: job({
        state: "queued",
        block: { kind: "needs_space", required_bytes: 1, free_bytes: 1 },
      }),
    });
    fireEvent.click(screen.getByTestId("space-cancel"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("cancel_job", { id: "j1" })
    );
  });

  it("Q-5: a paused row offers Resume; Space on a focused row resumes it", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "paused", bytesDone: 1024 }) });
    expect(
      screen.getByRole("button", { name: /resume/i })
    ).toBeInTheDocument();
    fireEvent.keyDown(screen.getByTestId("queue-row"), { key: " " });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("resume_job", { id: "j1" })
    );
    expect(screen.queryByText(/%/)).not.toBeInTheDocument();
  });

  it("U-6: Space on a focused downloading row pauses it", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "downloading", pct: 10 }) });
    fireEvent.keyDown(screen.getByTestId("queue-row"), { key: " " });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("pause_job", { id: "j1" })
    );
  });

  it("Q-2: a batch shows a collapsible header counting finished of total", () => {
    renderTab();
    const batch = { id: "b1", title: "My list", total: 25, index: 1 };
    emit({ type: "queueJob", job: job({ id: "a", batch, state: "completed", filePath: "/a.mp4" }) });
    emit({ type: "queueJob", job: job({ id: "b", batch }) });
    const header = screen.getByRole("button", { name: /playlist: my list/i });
    expect(header).toHaveTextContent("Playlist: My list (1 of 25)");
    fireEvent.click(header);
    expect(screen.getByRole("button", { name: /playlist/i })).toHaveAttribute(
      "aria-expanded",
      "false"
    );
    expect(screen.queryByTestId("queue-row")).not.toBeInTheDocument();
    fireEvent.click(header);
    expect(screen.getAllByTestId("queue-row")).toHaveLength(2);
  });

  it("Q-6: cancelling an active job asks, then cancels on confirm", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "downloading", pct: 10 }) });
    fireEvent.click(screen.getByRole("button", { name: /cancel this download/i }));
    const dialog = screen.getByRole("alertdialog");
    expect(dialog).toHaveTextContent("Cancel this download?");
    expect(invokeMock).not.toHaveBeenCalledWith("cancel_job", { id: "j1" });
    fireEvent.click(screen.getByRole("button", { name: "Cancel download" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("cancel_job", { id: "j1" })
    );
  });

  it("Q-6: cancelling a waiting job is immediate — no dialog", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "queued" }) });
    fireEvent.click(screen.getByRole("button", { name: /cancel this download/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("cancel_job", { id: "j1" })
    );
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
  });

  it("Q-11: the recovery banner counts and Resume all resumes", async () => {
    renderTab();
    await act(() => sleep(0)); // let get_queue settle so it cannot overwrite the event
    emit({ type: "queueRecovered", paused: 2 });
    const banner = await screen.findByTestId("restart-banner");
    expect(banner).toHaveTextContent("2 downloads were paused — Resume all");
    fireEvent.click(screen.getByRole("button", { name: "Resume all" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("resume_all", undefined)
    );
  });

  it("Q-14: a finished job stays listed with Open; noHandler offers Show in folder", async () => {
    renderTab();
    invokeMock.mockImplementation((cmd: string) =>
      cmd === "open_file" ? Promise.resolve("noHandler") : Promise.resolve(undefined)
    );
    emit({
      type: "queueJob",
      job: job({ state: "completed", filePath: "/downloads/a.mp4" }),
    });
    fireEvent.click(screen.getByTestId("open-btn"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("open_file", { path: "/downloads/a.mp4" })
    );
    expect(await screen.findByTestId("no-handler")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /more actions/i }));
    fireEvent.click(screen.getByRole("button", { name: /show in folder/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("show_in_folder", { path: "/downloads/a.mp4" })
    );
  });

  it("Q-7/L-3: the failed job's menu offers Restart from scratch; completed offers Copy file path", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "failed", errorClass: "network", errorSentence: "s", errorTail: "t" }) });
    fireEvent.click(screen.getByRole("button", { name: /more actions/i }));
    fireEvent.click(screen.getByRole("button", { name: "Restart from scratch" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("restart_job", { id: "j1" })
    );
    emit({ type: "queueRemoved", id: "j1" });
    emit({
      type: "queueJob",
      job: job({ id: "j2", state: "completed", filePath: "/x.mp4" }),
    });
    fireEvent.click(screen.getByRole("button", { name: /more actions/i }));
    fireEvent.click(screen.getByRole("button", { name: "Copy file path" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("copy_file_path", { path: "/x.mp4" })
    );
  });

  it("terminal jobs can be dismissed", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "failed", errorClass: "unknown", errorSentence: "s" }) });
    fireEvent.click(screen.getByRole("button", { name: /remove from the list/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("dismiss_job", { id: "j1" })
    );
  });

  it("Q-13: a removal event takes the row away", () => {
    renderTab();
    emit({ type: "queueJob", job: job() });
    expect(screen.getByTestId("queue-row")).toBeInTheDocument();
    emit({ type: "queueRemoved", id: "j1" });
    expect(screen.queryByTestId("queue-row")).not.toBeInTheDocument();
  });

  it("N-6: the queue-wide folder hold shows the choose-folder banner and action", async () => {
    renderTab();
    openMock.mockResolvedValue("/new/folder");
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_queue")
        return Promise.resolve({ jobs: [], recoveredPaused: 0, hold: "folder_not_writable" });
      if (cmd === "get_settings")
        return Promise.resolve({ settings: { save_path: "/old" } });
      return Promise.resolve(undefined);
    });
    const { rerender } = renderTab();
    const banner = await screen.findByTestId("queue-folder-hold");
    expect(banner).toHaveTextContent(
      "The download folder is missing or not writable."
    );
    fireEvent.click(screen.getByTestId("folder-action"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ save_path: "/new/folder" }),
        })
      )
    );
    rerender(<DownloadTab />);
  });

  it("progress bursts coalesce into one update per window", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "downloading", pct: 10 }) });
    emit({ type: "queueJob", job: job({ state: "downloading", pct: 20 }) });
    emit({ type: "queueJob", job: job({ state: "downloading", pct: 30 }) });
    await act(() => sleep(150));
    expect(screen.getByText("30.0%")).toBeInTheDocument();
  });

  it("U-6: icon buttons carry accessible labels and tooltips", () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "downloading", pct: 10 }) });
    expect(screen.getByRole("button", { name: /pause this download/i })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /cancel this download/i })).toBeInTheDocument();
    expect(screen.getAllByRole("tooltip").length).toBeGreaterThanOrEqual(2);
  });

  it("get_queue fills the list at startup", async () => {
    invokeMock.mockImplementation((cmd: string) =>
      cmd === "get_queue"
        ? Promise.resolve({
            jobs: [job({ id: "seed", title: "Seeded" })],
            recoveredPaused: 0,
            hold: null,
          })
        : Promise.resolve(undefined)
    );
    renderTab();
    expect(await screen.findByText("Seeded")).toBeInTheDocument();
  });

  // Found by the live end-to-end run (2026-12-12): a converted download
  // finished labelled "Downloading" (its last engine phase never cleared)
  it("a finished row is labelled by its state, not by its last engine phase", () => {
    renderTab();
    emit(
      {
        type: "queueJob",
        job: job({ state: "completed", phase: "download", filePath: "/tmp/winch/a.mp3" }),
      }
    );
    expect(screen.getByTestId("row-phase")).toHaveTextContent("Completed");
    emit({ type: "queueJob", job: job({ state: "failed", phase: "convert" }) });
    expect(screen.getByTestId("row-phase")).toHaveTextContent("Failed");
    // control: an active row still shows the engine phase
    emit({ type: "queueJob", job: job({ state: "postprocessing", phase: "merge" }) });
    expect(screen.getByTestId("row-phase")).toHaveTextContent("Merging");
  });

  // Found live: a waiting job recovered after a restart said "will stay
  // paused until you resume it" and offered only Pause and Cancel
  it("Q-11: a recovered waiting row offers Resume (not Pause); Space resumes it", async () => {
    renderTab();
    emit({ type: "queueJob", job: job({ state: "queued", held: true, holdReason: "recovered" }) });
    expect(screen.getByTestId("hold-prose")).toHaveTextContent(/until you resume it/i);
    expect(screen.getByRole("button", { name: /resume/i })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /pause/i })).not.toBeInTheDocument();
    fireEvent.keyDown(screen.getByTestId("queue-row"), { key: " " });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("resume_job", { id: "j1" })
    );
  });

  it("a row only waiting for a platform slot keeps Pause — the scheduler releases it", () => {
    renderTab();
    emit(
      {
        type: "queueJob",
        job: job({ state: "queued", held: true, holdReason: "waiting_for_platform" }),
      }
    );
    expect(screen.getByRole("button", { name: /pause/i })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /resume/i })).not.toBeInTheDocument();
  });
});
