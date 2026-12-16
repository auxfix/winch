import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor, within } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

const invokeMock = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

import HistoryTab from "../src/components/HistoryTab";

const ENTRY_OK = {
  url: "https://youtu.be/a",
  title: "Song One",
  mode: "audio",
  ok: true,
  ts: 1_760_800_000_000,
  filePath: "/music/Song One.mp3",
};

const ENTRY_FAIL = {
  url: "https://youtu.be/b",
  title: "https://youtu.be/b",
  mode: "video",
  ok: false,
  ts: 1_760_810_000_000,
  filePath: null,
};

// H-2/H-10: the full new shape (what the Rust store answers for a PR-9
// download) and a 0.0.x-shaped entry with every new field missing.
const NEW_COMPLETED = {
  id: "job-1",
  url: "https://youtu.be/watch?v=1",
  platform: "youtube",
  title: "A day in the mountains",
  channel: "Outdoors Lab",
  mode: "video",
  durationSecs: 245,
  thumbnailUrl: "https://i.ytimg.com/vi/1/hq.jpg",
  thumbPath: "/app-data/thumbnails/job-1",
  preset: "Video · Universal MP4",
  container: "mp4",
  quality: "1080p",
  fileSize: 41_943_040,
  status: "completed",
  ok: true,
  ts: 1_760_800_000_000,
  finishedAtMs: 1_760_800_024_500,
  filePath: "/videos/A day in the mountains.mp4",
};

const NEW_FAILED = {
  id: "job-2",
  url: "https://youtu.be/watch?v=2",
  platform: "vk",
  title: "River crossing",
  mode: "video",
  status: "failed",
  ok: false,
  errorClass: "auth_required",
  errorMessage: "VK wants a login — add a cookies.txt file.",
  engineOutput: "ERROR: Sign in to confirm your age",
  ts: 1_760_810_000_000,
  filePath: null,
};

function byCommand(handlers: Record<string, unknown>): unknown {
  return (cmd: string, _args?: unknown) =>
    Promise.resolve(handlers[cmd] ?? []);
}

function many(n: number) {
  return Array.from({ length: n }, (_, i) => ({
    ...NEW_COMPLETED,
    id: `job-${i}`,
    title: `Video ${i}`,
    thumbPath: null,
  }));
}

const WITH_FILE = {
  ...NEW_COMPLETED,
  id: "job-1",
  filePath: "/videos/A day in the mountains.mp4",
};

// Open a row's ⋯ menu and pick one of its items.
async function menuPick(rowText: string, item: string) {
  const row = screen.getByText(rowText).closest("li") as HTMLElement;
  fireEvent.click(within(row).getByLabelText("More actions"));
  fireEvent.click(await screen.findByText(item));
}

describe("History tab", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  it("loads and lists entries newest first with mode icon, status and time", async () => {
    invokeMock.mockResolvedValue([ENTRY_OK, ENTRY_FAIL]);
    render(<HistoryTab />);
    await waitFor(async () => {
      expect(await screen.findByText("Song One")).toBeInTheDocument();
    });
    expect(screen.getByText("Song One")).toBeInTheDocument();
    expect(screen.getByText("https://youtu.be/b")).toBeInTheDocument();
    // mode icon contract stays: data-testid icon-<mode>
    expect(screen.getAllByTestId(/icon-/)).toHaveLength(2);
    expect(screen.getByTestId("icon-audio")).toBeInTheDocument();
    expect(screen.getByTestId("icon-video")).toBeInTheDocument();
    expect(screen.getByTestId("status-ok")).toBeInTheDocument();
    expect(screen.getByTestId("status-fail")).toBeInTheDocument();
    // failure row keeps URL context, success rows don't need it
    expect(screen.queryByText("https://youtu.be/a")).not.toBeInTheDocument();
  });

  it("shows empty state when no history", async () => {
    render(<HistoryTab />);
    await waitFor(async () => {
      expect(await screen.findByText(/no downloads yet/i)).toBeInTheDocument();
    });
  });

  it("shows error message on failure rows via title attribute", async () => {
    invokeMock.mockResolvedValue([
      { ...ENTRY_FAIL, title: "bot check hit" },
    ]);
    render(<HistoryTab />);
    await waitFor(async () => {
      expect(await screen.findByText("bot check hit")).toBeInTheDocument();
    });
  });

  it("refetches when the tab becomes active again", async () => {
    // the panel stays mounted between tab switches, so a one-shot mount
    // fetch would never show downloads finished during the session
    const { rerender } = render(<HistoryTab active={false} />);
    await new Promise((r) => setTimeout(r, 10));
    expect(invokeMock).not.toHaveBeenCalled();
    rerender(<HistoryTab active />);
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("get_history")
    );
  });
});

describe("History rows (H-4, H-10)", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  it("renders new-shape entries with platform badge, channel, quality line and size", async () => {
    invokeMock.mockImplementation(
      byCommand({ get_history: [NEW_COMPLETED, NEW_FAILED] }),
    );
    render(<HistoryTab />);
    expect(await screen.findByText("A day in the mountains")).toBeInTheDocument();
    expect(screen.getByTestId("row-channel")).toHaveTextContent("Outdoors Lab");
    expect(screen.getByTestId("row-meta")).toHaveTextContent("Video · Universal MP4 · 1080p · mp4");
    expect(screen.getByTestId("row-size")).toHaveTextContent("40 MB");
    const row = screen.getByText("A day in the mountains").closest("li");
    expect(row).not.toBeNull();
    expect(within(row as HTMLElement).getByText("YouTube")).toBeInTheDocument();
    // the classified sentence, not the raw engine output
    expect(screen.getByTestId("error-sentence")).toHaveTextContent(
      "VK wants a login — add a cookies.txt file.",
    );
    // the raw engine output sits behind the Technical details expander,
    // never inline as the failure line
    expect(screen.getByTestId("error-sentence").textContent).not.toContain(
      "Sign in to confirm",
    );
    expect(screen.getByText("Technical details")).toBeInTheDocument();
    // #47: the details toggle is a real button that reveals the raw engine
    // output (controlled state — works on Windows/WebView2 too)
    expect(screen.queryByTestId("technical-details-output")).not.toBeInTheDocument();
    const toggle = screen.getByTestId("technical-details");
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    fireEvent.click(toggle);
    expect(toggle).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByTestId("technical-details-output")).toHaveTextContent(
      "ERROR: Sign in to confirm your age",
    );
    fireEvent.click(toggle);
    expect(screen.queryByTestId("technical-details-output")).not.toBeInTheDocument();
  });

  it("renders 0.0.x-shaped entries with sensible defaults instead of crashing", async () => {
    invokeMock.mockResolvedValue([ENTRY_OK]);
    render(<HistoryTab />);
    expect(await screen.findByText("Song One")).toBeInTheDocument();
    expect(screen.getByTestId("icon-audio")).toBeInTheDocument();
    expect(screen.getByTestId("status-ok")).toBeInTheDocument();
    expect(screen.getByTestId("entry-0")).toBeInTheDocument();
    // no channel/quality/size line was recorded for legacy entries
    expect(screen.queryByTestId("row-meta")).not.toBeInTheDocument();
  });
});

describe("History search, filters, sort (H-5)", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  const SEED = [NEW_COMPLETED, NEW_FAILED, ENTRY_OK];

  it("narrows by title as you type", async () => {
    invokeMock.mockResolvedValue(SEED);
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    fireEvent.change(screen.getByTestId("history-search"), {
      target: { value: "mountains" },
    });
    expect(screen.getByText("A day in the mountains")).toBeInTheDocument();
    expect(screen.queryByText("Song One")).not.toBeInTheDocument();
    expect(screen.queryByText("River crossing")).not.toBeInTheDocument();
  });

  it("says so when nothing matches", async () => {
    invokeMock.mockResolvedValue(SEED);
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    fireEvent.change(screen.getByTestId("history-search"), {
      target: { value: "no-such-download" },
    });
    expect(screen.getByTestId("nothing-matches")).toBeInTheDocument();
    expect(screen.queryByTestId("entry-0")).not.toBeInTheDocument();
  });

  it("shows a removable chip for an active platform filter", async () => {
    invokeMock.mockResolvedValue(SEED);
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    fireEvent.change(screen.getByTestId("filter-platform"), {
      target: { value: "youtube" },
    });
    const chips = screen.getByTestId("history-chips");
    expect(within(chips).getByText("YouTube")).toBeInTheDocument();
    expect(screen.queryByText("River crossing")).not.toBeInTheDocument();
    fireEvent.click(within(chips).getByLabelText("Remove the YouTube filter"));
    expect(screen.queryByTestId("history-chips")).not.toBeInTheDocument();
    expect(screen.getByText("River crossing")).toBeInTheDocument();
  });

  it("sorts by size, largest first", async () => {
    const small = { ...NEW_COMPLETED, id: "small", title: "Small", fileSize: 100 };
    const large = { ...NEW_COMPLETED, id: "large", title: "Large", fileSize: 300 };
    const mid = { ...NEW_COMPLETED, id: "mid", title: "Mid", fileSize: 200 };
    invokeMock.mockResolvedValue([small, large, mid]);
    render(<HistoryTab />);
    await screen.findByText("Small");
    fireEvent.change(screen.getByTestId("history-sort"), {
      target: { value: "largest" },
    });
    const rows = screen.getAllByTestId(/^entry-/);
    expect(rows).toHaveLength(3);
    expect(within(rows[0]).getByText("Large")).toBeInTheDocument();
    expect(within(rows[1]).getByText("Mid")).toBeInTheDocument();
    expect(within(rows[2]).getByText("Small")).toBeInTheDocument();
  });
});

describe("History pagination (H-11)", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  function many(n: number) {
    return Array.from({ length: n }, (_, i) => ({
      ...NEW_COMPLETED,
      id: `job-${i}`,
      title: `Video ${i}`,
      thumbPath: null,
    }));
  }

  it("shows the first 50 and reveals the next 50 of 120 on Show more", async () => {
    invokeMock.mockResolvedValue(many(120));
    render(<HistoryTab />);
    await screen.findByText("Video 0");
    expect(screen.getAllByTestId(/^entry-/)).toHaveLength(50);
    expect(screen.queryByText("Video 50")).not.toBeInTheDocument();
    fireEvent.click(screen.getByTestId("show-more"));
    expect(screen.getAllByTestId(/^entry-/)).toHaveLength(100);
    expect(screen.getByText("Video 50")).toBeInTheDocument();
    expect(screen.queryByText("Video 100")).not.toBeInTheDocument();
  });

  it("offers no Show more when everything is visible", async () => {
    invokeMock.mockResolvedValue(many(2));
    render(<HistoryTab />);
    await screen.findByText("Video 0");
    expect(screen.queryByTestId("show-more")).not.toBeInTheDocument();
  });
});

describe("History thumbnails (H-2, rule 17)", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  it("loads the cached copy through load_cached_thumbnail for rows that have one", async () => {
    invokeMock.mockImplementation(
      byCommand({ get_history: [NEW_COMPLETED], load_cached_thumbnail: "data:image/png;base64,AAA" }),
    );
    render(<HistoryTab />);
    expect(await screen.findByText("A day in the mountains")).toBeInTheDocument();
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("load_cached_thumbnail", { id: "job-1" }),
    );
    await waitFor(() =>
      expect(screen.getByTestId("history-thumb")).toHaveAttribute("src", "data:image/png;base64,AAA"),
    );
  });

  it("#59: a failed cached-thumbnail load falls back to the placeholder, never a broken image", async () => {
    const row = {
      ...NEW_COMPLETED,
      id: "job-59",
      thumbPath: "/app-data/thumbnails/job-59",
    };
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_history") return Promise.resolve([row]);
      if (cmd === "load_cached_thumbnail") {
        return Promise.reject(new Error("missing cache file"));
      }
      return Promise.resolve([]);
    });
    render(<HistoryTab />);
    expect(await screen.findByText("A day in the mountains")).toBeInTheDocument();
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("load_cached_thumbnail", { id: "job-59" }),
    );
    await waitFor(() => expect(screen.getByTestId("thumb-fallback")).toBeInTheDocument());
    expect(screen.queryByTestId("history-thumb")).not.toBeInTheDocument();
  });

  it("never fetches for rows without a cached copy and leaves the placeholder", async () => {
    invokeMock.mockResolvedValue([ENTRY_OK, NEW_FAILED]);
    render(<HistoryTab />);
    expect(await screen.findByText("Song One")).toBeInTheDocument();
    await new Promise((r) => setTimeout(r, 10));
    expect(invokeMock).not.toHaveBeenCalledWith(
      "load_cached_thumbnail",
      expect.anything(),
    );
    expect(screen.getAllByTestId("thumb-fallback")).toHaveLength(2);
    expect(screen.queryByTestId("history-thumb")).not.toBeInTheDocument();
  });
});

describe("Missing-file check (H-6)", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  it("marks a row whose file is gone and offers Remove, not Open", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_history") return Promise.resolve([WITH_FILE]);
      if (cmd === "check_history_files")
        return Promise.resolve([{ id: "job-1", exists: false }]);
      return Promise.resolve([]);
    });
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    const row = screen.getByText("A day in the mountains").closest("li") as HTMLElement;
    // the mark comes from the file check, which answers after the rows render
    expect(await within(row).findByTestId("file-missing")).toBeInTheDocument();
    expect(within(row).queryByTestId("row-open")).not.toBeInTheDocument();
    expect(within(row).getByTestId("row-redownload")).toBeInTheDocument();
    expect(row.className).toContain("is-missing");
    // the removal way out stays reachable in the menu
    fireEvent.click(within(row).getByLabelText("More actions"));
    expect(screen.getByText("Remove from history")).toBeInTheDocument();
  });

  it("checks the current page's ids only on activation", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_history") return Promise.resolve(many(120));
      return Promise.resolve([]);
    });
    const { rerender } = render(<HistoryTab active={false} />);
    await new Promise((r) => setTimeout(r, 10));
    expect(invokeMock).not.toHaveBeenCalledWith(
      "check_history_files",
      expect.anything(),
    );
    rerender(<HistoryTab active />);
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("get_history"),
    );
    const expectedIds = Array.from({ length: 50 }, (_, i) => `job-${i}`);
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("check_history_files", {
        ids: expectedIds,
      }),
    );
  });
});

describe("File actions (H-7, L-1)", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  it("re-downloads a failed entry through add_to_queue with its settings", async () => {
    const failed = {
      ...NEW_FAILED,
      id: "job-2",
      quality: "720p",
      preset: "Video · Best quality",
    };
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_history") return Promise.resolve([failed]);
      return Promise.resolve([]);
    });
    render(<HistoryTab />);
    await screen.findByText("River crossing");
    fireEvent.click(screen.getByTestId("row-redownload"));
    expect(invokeMock).toHaveBeenCalledWith("add_to_queue", {
      url: "https://youtu.be/watch?v=2",
      options: { preset: "video-best", resolution: 720 },
    });
  });

  it("says so when no app is registered to open the file", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_history") return Promise.resolve([WITH_FILE]);
      if (cmd === "open_file") return Promise.resolve("noHandler");
      return Promise.resolve([]);
    });
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    fireEvent.click(screen.getByTestId("row-open"));
    expect(await screen.findByTestId("no-handler")).toBeInTheDocument();
    // Show in folder stays offered, as the queue does
    const row = screen.getByText("A day in the mountains").closest("li") as HTMLElement;
    fireEvent.click(within(row).getByLabelText("More actions"));
    expect(screen.getByText("Show in folder")).toBeInTheDocument();
  });
});

describe("Delete safety (H-8)", () => {
  let deleteArgs: { id: string; mode: string; confirmed: boolean } | null;

  function mockFor(deleteOutcome: () => unknown) {
    deleteArgs = null;
    invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "get_history") return Promise.resolve([WITH_FILE]);
      if (cmd === "check_history_files")
        return Promise.resolve([{ id: "job-1", exists: true }]);
      if (cmd === "delete_history_file") {
        deleteArgs = args as typeof deleteArgs;
        const out = deleteOutcome();
        return out instanceof Error || (out && typeof out === "object" && "error" in (out as object))
          ? Promise.reject(out)
          : Promise.resolve(out);
      }
      return Promise.resolve([]);
    });
  }

  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
    deleteArgs = null;
  });

  it("Move to trash calls the command with mode trash and no confirmed flag", async () => {
    mockFor(() => null);
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    await menuPick("A day in the mountains", "Delete file and remove");
    expect(
      await screen.findByText("Delete the file and remove this entry from history?"),
    ).toBeInTheDocument();
    expect(deleteArgs).toBeNull();
    fireEvent.click(screen.getByText("Move to trash"));
    await waitFor(() =>
      expect(deleteArgs).toEqual({ id: "job-1", mode: "trash", confirmed: false }),
    );
  });

  it("permanent deletion waits for the second confirmation, then passes confirmed: true", async () => {
    mockFor(() => null);
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    await menuPick("A day in the mountains", "Delete file and remove");
    fireEvent.click(screen.getByText("Delete permanently…"));
    // the first dialog only switched to the second one — no command ran
    expect(deleteArgs).toBeNull();
    expect(await screen.findByText(/Delete “A day in the mountains\.mp4” permanently\?/)).toBeInTheDocument();
    fireEvent.click(screen.getByText("Delete permanently"));
    await waitFor(() =>
      expect(deleteArgs).toEqual({ id: "job-1", mode: "permanent", confirmed: true }),
    );
  });

  it("confirmationRequired from the backend never deletes silently", async () => {
    mockFor(() => ({ error: "confirmationRequired" }));
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    await menuPick("A day in the mountains", "Delete file and remove");
    fireEvent.click(screen.getByText("Move to trash"));
    const notice = await screen.findByTestId("history-notice");
    expect(notice).toHaveTextContent("The permanent deletion needs its second confirmation.");
    expect(deleteArgs).toEqual({ id: "job-1", mode: "trash", confirmed: false });
    // no retry happened on its own
    expect(
      invokeMock.mock.calls.filter(([c]) => c === "delete_history_file"),
    ).toHaveLength(1);
  });

  it("noTrash is shown as a sentence and nothing was deleted", async () => {
    mockFor(() => ({ error: "noTrash", path: "/videos/A day.mp4" }));
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    await menuPick("A day in the mountains", "Delete file and remove");
    fireEvent.click(screen.getByText("Move to trash"));
    expect(await screen.findByTestId("history-notice")).toHaveTextContent(
      "This system has no trash. Nothing was deleted — use “Delete permanently” to remove the file for good.",
    );
  });

  it("fileMissing marks the row and offers Remove instead", async () => {
    let deleted = false;
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_history") return Promise.resolve([WITH_FILE]);
      if (cmd === "check_history_files")
        return Promise.resolve([{ id: "job-1", exists: !deleted }]);
      if (cmd === "delete_history_file") {
        deleted = true;
        return Promise.reject({ error: "fileMissing", path: "/videos/A day.mp4" });
      }
      return Promise.resolve([]);
    });
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    await menuPick("A day in the mountains", "Delete file and remove");
    fireEvent.click(screen.getByText("Move to trash"));
    expect(await screen.findByTestId("history-notice")).toHaveTextContent(
      "The file is already gone — remove the record instead.",
    );
    await waitFor(() =>
      expect(screen.getByTestId("file-missing")).toBeInTheDocument(),
    );
  });
});

describe("Bulk removal (H-9)", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue([]);
  });

  function mockThree() {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_history")
        return Promise.resolve([
          WITH_FILE,
          { ...NEW_FAILED, id: "job-2", title: "River crossing" },
          { ...NEW_COMPLETED, id: "job-3", title: "Third video", thumbPath: null },
        ]);
      return Promise.resolve([]);
    });
  }

  it("Remove selected asks first and sends exactly the checked ids", async () => {
    mockThree();
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    // pick rows by content, not page position (the default sort is by date)
    const rowA = screen.getByText("A day in the mountains").closest("li") as HTMLElement;
    const rowC = screen.getByText("Third video").closest("li") as HTMLElement;
    fireEvent.click(within(rowA).getByTestId("row-select"));
    fireEvent.click(within(rowC).getByTestId("row-select"));
    expect(screen.getByTestId("selected-count")).toHaveTextContent("2 selected");
    fireEvent.click(screen.getByTestId("remove-selected"));
    const dlg = await screen.findByRole("alertdialog");
    expect(dlg).toHaveTextContent(
      "Remove 2 entries from history? Only the records go — the files stay on disk.",
    );
    expect(invokeMock).not.toHaveBeenCalledWith(
      "remove_history_entries",
      expect.anything(),
    );
    fireEvent.click(within(dlg).getByText("Remove"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("remove_history_entries", {
        ids: ["job-1", "job-3"],
      }),
    );
  });

  it("Remove all failed sends the failed ids", async () => {
    mockThree();
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    fireEvent.click(screen.getByTestId("remove-failed"));
    fireEvent.click(
      await screen.findByText("Remove failed"),
    );
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("remove_history_entries", {
        ids: ["job-2"],
      }),
    );
  });

  it("Clear history asks first and states that files stay on disk", async () => {
    mockThree();
    render(<HistoryTab />);
    await screen.findByText("A day in the mountains");
    fireEvent.click(screen.getByTestId("clear-history"));
    expect(
      await screen.findByText(
        "Clear the history? All 3 records are removed from the list — the files stay on disk.",
      ),
    ).toBeInTheDocument();
    expect(invokeMock).not.toHaveBeenCalledWith("clear_history");
    fireEvent.click(within(screen.getByRole("alertdialog")).getByText("Clear history"));
    await waitFor(() => expect(invokeMock).toHaveBeenCalledWith("clear_history"));
  });
});
