import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor, act } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

const invokeMock = vi.fn();
const openMock = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: (...args: unknown[]) => openMock(...args),
}));

const handlers: Array<(e: { payload: unknown }) => void> = [];
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_e: string, handler: (e: { payload: unknown }) => void) => {
    handlers.push(handler);
    return Promise.resolve(() => {});
  },
}));

import DownloadTab from "../src/components/DownloadTab";
import type { Job } from "../src/components/queue/types";

function emit(payload: unknown) {
  act(() => {
    handlers.forEach((h) => h({ payload }));
  });
}

function failed(over: Partial<Job> = {}): Job {
  return {
    id: "j1",
    url: "https://youtu.be/x",
    mode: "audio",
    platform: "youtube",
    title: "A clip",
    state: "failed",
    held: false,
    offerUpdateEngine: false,
    spaceBypassed: false,
    retriesUsed: 0,
    createdAtMs: 0,
    ...over,
  };
}

// The A-4 cookie chain failure, now on a queue row: the plain sentence, the
// close-Chrome guidance, exactly one primary action (Add cookies.txt), the
// raw engine output collapsed.
describe("cookie fallback flow", () => {
  beforeEach(() => {
    invokeMock.mockReset().mockResolvedValue(undefined);
    openMock.mockReset();
    handlers.length = 0;
  });

  it("cookie-issue failure shows the sentence, guidance hint and Add cookies.txt", () => {
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: failed({
        errorClass: "auth_required",
        errorSentence: "YouTube needs you to sign in. Add a cookies.txt file.",
        errorTail: "ERROR: could not copy chrome cookie database: locked",
      }),
    });
    expect(
      screen.getByText(/needs you to sign in. Add a cookies.txt file./i)
    ).toBeInTheDocument();
    expect(screen.getByTestId("cookie-hint")).toHaveTextContent(
      /close chrome and retry/i
    );
    expect(
      screen.getAllByRole("button", { name: "Add cookies.txt" }).length
    ).toBeGreaterThan(0);
  });

  it("non-cookie failure does not show the guidance hint", () => {
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: failed({
        errorClass: "not_found",
        errorSentence: "This video is unavailable.",
        errorTail: "ERROR: HTTP Error 404",
      }),
    });
    expect(screen.queryByTestId("cookie-hint")).not.toBeInTheDocument();
  });

  it("Add cookies.txt opens the dialog and persists the file", async () => {
    openMock.mockResolvedValue("/home/me/cookies.txt");
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: failed({
        errorClass: "auth_required",
        errorSentence: "s",
        errorTail: "ERROR: failed to decrypt",
      }),
    });
    fireEvent.click(screen.getAllByRole("button", { name: "Add cookies.txt" })[0]);
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("set_cookie_file", {
        path: "/home/me/cookies.txt",
      });
    });
  });

  it("a cancelled picker persists nothing", async () => {
    openMock.mockResolvedValue(null);
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: failed({
        errorClass: "auth_required",
        errorSentence: "s",
        errorTail: "ERROR: failed to decrypt",
      }),
    });
    fireEvent.click(screen.getAllByRole("button", { name: "Add cookies.txt" })[0]);
    await waitFor(() => expect(openMock).toHaveBeenCalled());
    expect(invokeMock).not.toHaveBeenCalledWith(
      "set_cookie_file",
      expect.anything()
    );
    expect(screen.getByTestId("cookie-hint")).toBeInTheDocument();
  });

  it("after picking, the raw engine output stays available for post-mortem", async () => {
    openMock.mockResolvedValue("/c.txt");
    render(<DownloadTab />);
    emit({
      type: "queueJob",
      job: failed({
        errorClass: "auth_required",
        errorSentence: "s",
        errorTail: "ERROR: failed to decrypt",
      }),
    });
    fireEvent.click(screen.getAllByRole("button", { name: "Add cookies.txt" })[0]);
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("set_cookie_file", { path: "/c.txt" })
    );
    expect(screen.getByText(/technical details/i)).toBeInTheDocument();
  });
});
