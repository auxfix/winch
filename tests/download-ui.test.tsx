import { describe, expect, it, vi, beforeEach, afterEach } from "vitest";
import { render, screen, fireEvent, waitFor, act } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

const invokeMock = vi.fn();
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
  open: vi.fn(),
}));

import DownloadTab from "../src/components/DownloadTab";
import { clearPreviewThumbCache } from "../src/components/preview/PreviewCard";
import {
  clearPreviewCache,
  PREVIEW_WATCHDOG_MS,
  type PreviewInfo,
} from "../src/components/preview/usePreview";

const CLIP = "https://rutube.ru/video/a";

const VIDEO: PreviewInfo = {
  platform: "rutube",
  title: "A clip",
  channel: "Chan",
  durationSecs: 61,
  thumbnail: "https://thumb/x.png",
  kind: "video",
  isLive: false,
  heights: [720, 480, 360],
  playlist: null,
  estimatedBytes: 1000,
  uploadDate: "20240101",
  videoId: "abc",
};

const LIVE: PreviewInfo = { ...VIDEO, title: "Stream", kind: "live", isLive: true };

const PLAYLIST: PreviewInfo = {
  ...VIDEO,
  title: "A list",
  kind: "playlist",
  heights: [],
  playlist: {
    total: 4,
    entries: [
      { id: "e1", title: "One", durationSecs: 10 },
      { id: "e2", title: "Two", durationSecs: 20 },
      { id: "e3", title: "Three", durationSecs: 30 },
      { id: "e4", title: "Four", durationSecs: 40 },
    ],
  },
};

const BIG: PreviewInfo = {
  ...PLAYLIST,
  title: "A big list",
  playlist: {
    total: 250,
    entries: Array.from({ length: 100 }, (_, i) => ({
      id: `b${i}`,
      title: `Item ${i}`,
      durationSecs: 5,
    })),
  },
};

let authRows: Array<Record<string, unknown>> = [];
let metadata: PreviewInfo = VIDEO;
let cap = 1080;

const metaCalls = () => invokeMock.mock.calls.filter(([c]) => c === "fetch_metadata");
const cancelCalls = () => invokeMock.mock.calls.filter(([c]) => c === "cancel_metadata");

function deferred<T>() {
  let resolve!: (v: T) => void;
  let reject!: (e: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

async function flush() {
  await act(async () => {});
}

function paste(link: string) {
  Object.assign(navigator, { clipboard: { readText: () => Promise.resolve(link) } });
  fireEvent.keyDown(screen.getByTestId("download-root"), {
    key: "v",
    ctrlKey: true,
    target: screen.getByTestId("download-root"),
  });
}

beforeEach(() => {
  vi.useRealTimers();
  invokeMock.mockReset();
  handlers.length = 0;
  clearPreviewCache();
  clearPreviewThumbCache();
  metadata = VIDEO;
  authRows = [];
  cap = 1080;
  invokeMock.mockImplementation((cmd: string) => {
    switch (cmd) {
      case "classify_link":
        return Promise.resolve({ normalized: CLIP, displayName: "Rutube" });
      case "fetch_metadata":
        return Promise.resolve({ ...metadata });
      case "fetch_thumbnail":
        return Promise.resolve("data:image/png;base64,AA");
      case "get_settings":
        return Promise.resolve({ settings: { resolution: cap } });
      case "auth_status":
        return Promise.resolve(authRows);
      case "get_queue":
      case "add_to_queue":
      case "add_playlist":
        return Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null });
      case "cancel_metadata":
        return Promise.resolve(undefined);
      default:
        return Promise.resolve(undefined);
    }
  });
});

afterEach(() => {
  vi.useRealTimers();
});

describe("Download tab preview (M-1, M-7)", () => {
  it("debounces a typed link by 500 ms before fetching", async () => {
    vi.useFakeTimers();
    render(<DownloadTab />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: CLIP },
    });
    expect(metaCalls()).toHaveLength(0);
    act(() => {
      vi.advanceTimersByTime(499);
    });
    expect(metaCalls()).toHaveLength(0);
    act(() => {
      vi.advanceTimersByTime(1);
    });
    await flush();
    expect(metaCalls()).toHaveLength(1);
  });

  it("paste previews immediately and the card renders the metadata", async () => {
    render(<DownloadTab />);
    paste(CLIP);
    await waitFor(() => expect(metaCalls()).toHaveLength(1));
    expect(await screen.findByTestId("preview-card")).toBeInTheDocument();
    expect(screen.getByTestId("preview-title")).toHaveTextContent("A clip");
    expect(screen.getByText("Chan")).toBeInTheDocument();
    expect(screen.getByText("Rutube")).toBeInTheDocument();
  });

  it("loads the preview thumbnail through fetch_thumbnail and renders its data URL", async () => {
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
    await waitFor(() =>
      expect(screen.getByAltText("Thumbnail")).toHaveAttribute(
        "src",
        "data:image/png;base64,AA",
      ),
    );
    expect(invokeMock).toHaveBeenCalledWith("fetch_thumbnail", { url: VIDEO.thumbnail });
  });

  it("Enter adds immediately without waiting for the preview (M-7)", async () => {
    vi.useFakeTimers();
    render(<DownloadTab />);
    const field = screen.getByLabelText(/url/i);
    fireEvent.change(field, { target: { value: CLIP } });
    fireEvent.keyDown(field, { key: "Enter" });
    await flush();
    expect(invokeMock).toHaveBeenCalledWith(
      "add_to_queue",
      expect.objectContaining({ url: CLIP }),
    );
    expect(metaCalls()).toHaveLength(0);
  });

  it("only one request in flight: a newer link cancels the older one and its stale result is ignored", async () => {
    const first = deferred<PreviewInfo>();
    let call = 0;
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "fetch_metadata") {
        call += 1;
        return call === 1 ? first.promise : Promise.resolve({ ...VIDEO, title: "New" });
      }
      if (cmd === "classify_link") {
        return Promise.resolve({ normalized: CLIP, displayName: "Rutube" });
      }
      if (cmd === "get_settings") {
        return Promise.resolve({ settings: { resolution: 1080 } });
      }
      if (cmd === "get_queue") {
        return Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null });
      }
      return Promise.resolve(undefined);
    });
    render(<DownloadTab />);
    paste(CLIP);
    await waitFor(() => expect(metaCalls()).toHaveLength(1));
    paste("https://rutube.ru/video/b");
    await waitFor(() => expect(metaCalls()).toHaveLength(2));
    expect(cancelCalls()).toHaveLength(1);
    expect(cancelCalls()[0][1]).toEqual({ requestId: "preview-1" });
    first.resolve({ ...VIDEO, title: "OLD" }); // the stale result arrives late
    await flush();
    expect(screen.getByTestId("preview-title")).toHaveTextContent("New");
  });

  it("a stuck fetch_metadata is cancelled by the watchdog and shown as a timeout error", async () => {
    vi.useFakeTimers();
    const pending = deferred<PreviewInfo>();
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "fetch_metadata") return pending.promise;
      if (cmd === "classify_link") {
        return Promise.resolve({ normalized: CLIP, displayName: "Rutube" });
      }
      if (cmd === "get_settings") {
        return Promise.resolve({ settings: { resolution: 1080 } });
      }
      if (cmd === "get_queue") {
        return Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null });
      }
      return Promise.resolve(undefined);
    });
    render(<DownloadTab />);
    paste(CLIP);
    await act(async () => {});
    expect(screen.getByTestId("preview-skeleton")).toBeInTheDocument();
    await act(async () => {
      vi.advanceTimersByTime(PREVIEW_WATCHDOG_MS);
    });
    const err = screen.getByTestId("preview-error");
    expect(err).toHaveTextContent("The link took too long to preview.");
    expect(cancelCalls()).toHaveLength(1);
    expect(cancelCalls()[0][1]).toEqual({ requestId: "preview-1" });
    // a late answer must not resurrect the card
    pending.resolve({ ...VIDEO });
    await act(async () => {});
    expect(screen.queryByTestId("preview-card")).not.toBeInTheDocument();
  });

  it("Esc cancels the preview: cancel_metadata fires and no card appears", async () => {
    const pending = deferred<PreviewInfo>();
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "fetch_metadata") return pending.promise;
      if (cmd === "classify_link") {
        return Promise.resolve({ normalized: CLIP, displayName: "Rutube" });
      }
      if (cmd === "get_settings") {
        return Promise.resolve({ settings: { resolution: 1080 } });
      }
      if (cmd === "get_queue") {
        return Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null });
      }
      return Promise.resolve(undefined);
    });
    render(<DownloadTab />);
    paste(CLIP);
    await waitFor(() => expect(screen.getByTestId("preview-skeleton")).toBeInTheDocument());
    fireEvent.keyDown(screen.getByLabelText(/url/i), { key: "Escape" });
    expect(screen.queryByTestId("preview-skeleton")).not.toBeInTheDocument();
    expect(cancelCalls()).toHaveLength(1);
    pending.resolve({ ...VIDEO });
    await flush();
    expect(screen.queryByTestId("preview-card")).not.toBeInTheDocument();
  });
});

describe("Preview states (M-4)", () => {
  it("idle shows no card, loading shows a skeleton, ready shows the card", async () => {
    const pending = deferred<PreviewInfo>();
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "fetch_metadata") return pending.promise;
      if (cmd === "classify_link") {
        return Promise.resolve({ normalized: CLIP, displayName: "Rutube" });
      }
      if (cmd === "get_settings") {
        return Promise.resolve({ settings: { resolution: 1080 } });
      }
      if (cmd === "get_queue") {
        return Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null });
      }
      return Promise.resolve(undefined);
    });
    render(<DownloadTab />);
    expect(screen.queryByTestId("preview-card")).not.toBeInTheDocument();
    paste(CLIP);
    await waitFor(() => expect(screen.getByTestId("preview-skeleton")).toBeInTheDocument());
    pending.resolve({ ...VIDEO });
    await waitFor(() => expect(screen.getByTestId("preview-card")).toBeInTheDocument());
    expect(screen.getByText("Rutube")).toBeInTheDocument();
    expect(screen.getByText(/1:01/)).toBeInTheDocument();
  });

  it("error shows the classifier sentence, one primary action and collapsed details", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "fetch_metadata") {
        return Promise.reject({
          class: "auth_required",
          sentence: "Rutube wants you to log in.",
          message: "ERROR: Sign in to confirm you are not a bot",
        });
      }
      if (cmd === "classify_link") {
        return Promise.resolve({ normalized: CLIP, displayName: "Rutube" });
      }
      if (cmd === "get_settings") {
        return Promise.resolve({ settings: { resolution: 1080 } });
      }
      if (cmd === "get_queue") {
        return Promise.resolve({ jobs: [], recoveredPaused: 0, hold: null });
      }
      return Promise.resolve(undefined);
    });
    render(<DownloadTab />);
    paste(CLIP);
    const err = await screen.findByTestId("preview-error");
    expect(err).toHaveTextContent("Rutube wants you to log in.");
    const primaries = err.querySelectorAll("button.primary");
    expect(primaries).toHaveLength(1);
    expect(primaries[0]).toHaveTextContent(/try again/i);
    const details = err.querySelector("details");
    expect(details).not.toHaveAttribute("open");
    expect(details).toHaveTextContent("Sign in to confirm");
  });
});

describe("Playlists (M-5)", () => {
  async function ready(info: PreviewInfo) {
    metadata = info;
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
  }

  it("renders the checklist, select all/none and the N of M count", async () => {
    await ready(PLAYLIST);
    expect(screen.getByText("4 of 4 entries loaded")).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByTestId("selected-count")).toHaveTextContent("4 of 4 selected"),
    );
    fireEvent.click(screen.getByRole("button", { name: "Select none" }));
    expect(screen.getByTestId("selected-count")).toHaveTextContent("0 of 4 selected");
    fireEvent.click(screen.getByRole("button", { name: "Select all" }));
    expect(screen.getByTestId("selected-count")).toHaveTextContent("4 of 4 selected");
    fireEvent.click(screen.getByRole("button", { name: "Select none" }));
    fireEvent.click(screen.getByLabelText(/Three/));
    expect(screen.getByTestId("selected-count")).toHaveTextContent("1 of 4 selected");
  });

  it("adds through add_playlist with exactly the selected entries", async () => {
    await ready(PLAYLIST);
    fireEvent.click(screen.getByRole("button", { name: "Select none" }));
    fireEvent.click(screen.getByLabelText(/Two/));
    fireEvent.click(screen.getByRole("button", { name: /add 1 to queue/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "add_playlist",
        expect.objectContaining({ url: CLIP, entryIds: ["e2"] }),
      ),
    );
  });

  it("warns before adding when a playlist has more than 200 entries", async () => {
    await ready(BIG);
    expect(screen.getByTestId("big-playlist-warning")).toHaveTextContent(/more than 200/);
    await waitFor(() =>
      expect(screen.getByTestId("selected-count")).toHaveTextContent("100 of 250 selected"),
    );
  });
});

describe("Live (M-6)", () => {
  it("refuses a live stream before download", async () => {
    metadata = LIVE;
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
    expect(screen.getByTestId("live-refusal")).toHaveTextContent(
      /Live streams aren't supported yet/,
    );
    expect(screen.getByTestId("add-btn")).toBeDisabled();
  });

  it("a finished live recording downloads normally", async () => {
    metadata = { ...VIDEO, title: "Recording", kind: "video", isLive: false };
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
    expect(screen.queryByTestId("live-refusal")).not.toBeInTheDocument();
    fireEvent.click(screen.getByTestId("add-btn"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "add_to_queue",
        expect.objectContaining({ url: CLIP }),
      ),
    );
  });
});

describe("Resolution picker (M-8)", () => {
  it("shows the real maximum as best available when the remembered cap is higher", async () => {
    cap = 1080; // remembered cap 1080p, but the video only offers 720p
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
    fireEvent.click(screen.getByLabelText("video"));
    const picker = screen.getByTestId("resolution-picker");
    expect(picker).toHaveValue("720");
    expect(screen.getByRole("option", { name: "720p — best available" })).toBeInTheDocument();
    // adding uses the real maximum
    fireEvent.click(screen.getByTestId("add-btn"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "add_to_queue",
        expect.objectContaining({
          url: CLIP,
          options: expect.objectContaining({ resolution: 720 }),
        }),
      ),
    );
  });

  it("a manual pick below the maximum is honoured", async () => {
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
    fireEvent.click(screen.getByLabelText("video"));
    fireEvent.change(screen.getByTestId("resolution-picker"), { target: { value: "480" } });
    fireEvent.click(screen.getByTestId("add-btn"));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "add_to_queue",
        expect.objectContaining({
          url: CLIP,
          options: expect.objectContaining({ resolution: 480 }),
        }),
      ),
    );
  });
});

describe("Preview cache (M-9)", () => {
  it("keeps the last 50 links in memory and never refetches them", async () => {
    vi.useFakeTimers();
    render(<DownloadTab />);
    const field = screen.getByLabelText(/url/i);
    for (let i = 0; i < 51; i += 1) {
      fireEvent.change(field, { target: { value: `https://rutube.ru/video/${i}` } });
      act(() => {
        vi.advanceTimersByTime(500);
      });
      await flush();
    }
    expect(metaCalls()).toHaveLength(51);
    // link 0 was evicted (cache holds 2..50) — it is fetched again
    fireEvent.change(field, { target: { value: "https://rutube.ru/video/0" } });
    act(() => {
      vi.advanceTimersByTime(500);
    });
    await flush();
    expect(metaCalls()).toHaveLength(52);
    // link 50 is still cached — no new request
    fireEvent.change(field, { target: { value: "https://rutube.ru/video/50" } });
    act(() => {
      vi.advanceTimersByTime(500);
    });
    await flush();
    expect(metaCalls()).toHaveLength(52);
    expect(screen.getByTestId("preview-title")).toHaveTextContent("A clip");
  });
});

describe("Proactive login warning (A-11)", () => {
  it("warns when the platform expects a login and no cookie source exists", async () => {
    authRows = [
      { platform: "rutube", displayName: "Rutube", loginExpected: true, chip: "login_expected" },
    ];
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
    await waitFor(() =>
      expect(screen.getByTestId("login-warning")).toBeInTheDocument(),
    );
    expect(screen.getByTestId("login-warning")).toHaveTextContent(/requires a login/);
  });

  it("stays quiet when no login is expected", async () => {
    authRows = [
      { platform: "rutube", displayName: "Rutube", loginExpected: false, chip: "no_login" },
    ];
    render(<DownloadTab />);
    paste(CLIP);
    await screen.findByTestId("preview-card");
    expect(screen.queryByTestId("login-warning")).not.toBeInTheDocument();
  });
});

describe("Empty state (U-2)", () => {
  it("explains the three steps when there is nothing yet", () => {
    render(<DownloadTab />);
    const empty = screen.getByTestId("download-empty");
    expect(empty).toHaveTextContent(/three steps/i);
    expect(empty.querySelectorAll("li")).toHaveLength(3);
    expect(empty).toHaveTextContent(/Paste a link/);
    expect(empty).toHaveTextContent(/Choose a format/);
    expect(empty).toHaveTextContent(/Add it to the queue/);
  });
});
