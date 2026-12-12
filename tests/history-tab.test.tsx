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
