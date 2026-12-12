import { describe, expect, it, vi, beforeEach } from "vitest";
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

describe("Download tab (queue)", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockResolvedValue(undefined);
    handlers.length = 0;
  });

  it("renders URL field, mp3/video toggle and the Add to queue button", () => {
    render(<DownloadTab />);
    expect(screen.getByLabelText(/url/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/mp3/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/video/i)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /add to queue/i })
    ).toBeInTheDocument();
  });

  it("adds with the mp3 preset when audio is selected", async () => {
    render(<DownloadTab />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    fireEvent.click(screen.getByRole("button", { name: /add to queue/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("add_to_queue", {
        url: "https://youtu.be/x",
        options: { preset: "audio-mp3" },
      })
    );
  });

  it("video mode keeps the backend's remembered video preset", async () => {
    render(<DownloadTab />);
    fireEvent.click(screen.getByLabelText(/video/i));
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    fireEvent.click(screen.getByRole("button", { name: /add to queue/i }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("add_to_queue", {
        url: "https://youtu.be/x",
        options: {},
      })
    );
  });

  it("does not invoke with an empty URL", async () => {
    render(<DownloadTab />);
    fireEvent.click(screen.getByRole("button", { name: /add to queue/i }));
    await new Promise((r) => setTimeout(r, 10));
    expect(
      invokeMock.mock.calls.filter(([cmd]) => cmd === "add_to_queue")
    ).toHaveLength(0);
  });

  it("blocked preflight disables Add to queue", () => {
    render(<DownloadTab blocked />);
    fireEvent.change(screen.getByLabelText(/url/i), {
      target: { value: "https://youtu.be/x" },
    });
    expect(screen.getByRole("button", { name: /add to queue/i })).toBeDisabled();
  });

  it("Q-1: Enter in the link field adds immediately", async () => {
    render(<DownloadTab />);
    const field = screen.getByLabelText(/url/i);
    fireEvent.change(field, { target: { value: "https://youtu.be/x" } });
    fireEvent.keyDown(field, { key: "Enter" });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "add_to_queue",
        expect.objectContaining({ url: "https://youtu.be/x" })
      )
    );
  });

  it("U-6: Ctrl+V outside a text field pastes into the link field and calls the preview hook", async () => {
    const onLinkPasted = vi.fn();
    Object.assign(navigator, {
      clipboard: { readText: () => Promise.resolve("https://youtu.be/pasted") },
    });
    render(<DownloadTab onLinkPasted={onLinkPasted} />);
    fireEvent.keyDown(screen.getByTestId("download-root"), {
      key: "v",
      ctrlKey: true,
      target: screen.getByTestId("download-root"),
    });
    await waitFor(() =>
      expect(screen.getByLabelText(/url/i)).toHaveValue("https://youtu.be/pasted")
    );
    expect(onLinkPasted).toHaveBeenCalledWith("https://youtu.be/pasted");
  });

  it("U-6: Ctrl+V inside the field is left to the field itself", async () => {
    const onLinkPasted = vi.fn();
    Object.assign(navigator, {
      clipboard: { readText: () => Promise.resolve("https://x") },
    });
    render(<DownloadTab onLinkPasted={onLinkPasted} />);
    fireEvent.keyDown(screen.getByLabelText(/url/i), {
      key: "v",
      ctrlKey: true,
    });
    await new Promise((r) => setTimeout(r, 10));
    expect(onLinkPasted).not.toHaveBeenCalled();
  });

  it("U-6: Esc in the link field calls the cancel-preview hook", () => {
    const onCancelPreview = vi.fn();
    render(<DownloadTab onCancelPreview={onCancelPreview} />);
    fireEvent.keyDown(screen.getByLabelText(/url/i), { key: "Escape" });
    expect(onCancelPreview).toHaveBeenCalled();
  });

  it("E-1: a failed row shows the classified sentence and raw stderr under Technical details", () => {
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: job({
        state: "failed",
        errorClass: "auth_required",
        errorSentence: "YouTube needs you to sign in. Add a cookies.txt file.",
        errorTail: "ERROR: Sign in to confirm...",
      }),
    });
    expect(
      screen.getByText("YouTube needs you to sign in. Add a cookies.txt file.")
    ).toBeInTheDocument();
    const details = screen.getByText(/technical details/i);
    fireEvent.click(details);
    expect(screen.getByText("ERROR: Sign in to confirm...")).toBeInTheDocument();
  });

  it("E-1: at most one primary action per class", () => {
    render(<DownloadTab onOpenSettings={() => {}} />);
    emit({
      type: "queueJob",
      job: job({
        state: "failed",
        errorClass: "disk_full",
        errorSentence: "The disk is full.",
        errorTail: "x",
      }),
    });
    const actions = screen.getAllByTestId("error-action");
    expect(actions).toHaveLength(1);
    expect(
      screen.getByRole("button", { name: "Choose another folder" })
    ).toBeInTheDocument();
  });

  it("retry is the primary action for network failures and re-queues via retry_job", async () => {
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: job({
        state: "failed",
        errorClass: "network",
        errorSentence: "Network problem. Check your connection, proxy or VPN.",
        errorTail: "x",
      }),
    });
    fireEvent.click(screen.getByRole("button", { name: "Retry" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("retry_job", { id: "j1" })
    );
  });

  it("E-3: a stale-engine auth failure also offers Update engine", () => {
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: job({
        state: "failed",
        errorClass: "auth_required",
        errorSentence: "YouTube needs you to sign in. Add a cookies.txt file.",
        offerUpdateEngine: true,
        errorTail: "x",
      }),
    });
    expect(
      screen.getByRole("button", { name: "Update engine" })
    ).toBeInTheDocument();
    expect(screen.getByText(/older than 14 days/i)).toBeInTheDocument();
  });

  it("E-3: no Update-engine offer when the flag is false", () => {
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: job({
        state: "failed",
        errorClass: "auth_required",
        errorSentence: "s",
        offerUpdateEngine: false,
        errorTail: "x",
      }),
    });
    expect(
      screen.queryByRole("button", { name: "Update engine" })
    ).not.toBeInTheDocument();
  });

  it("narrative log lines land on the right row's engine log (keyed events)", () => {
    render(<DownloadTab />);
    emit({ type: "queueJob", job: job({ state: "downloading" }) });
    emit({
      type: "jobLog",
      id: "j1",
      line: "WARNING: Read timed out, retrying",
    });
    expect(screen.getByTestId("row-log-j1")).toHaveTextContent(
      "Read timed out"
    );
  });
});
