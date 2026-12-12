import { describe, expect, it, vi, beforeEach, afterEach } from "vitest";
import { render, screen, cleanup, act } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

// Rule A: a command response is never newer than the events that arrived
// while the command was in flight — Tauri delivers events and responses on
// different channels, so the response can resolve AFTER an instant hold or
// failure and must not overwrite it with a stale snapshot.
// Rule B: the queue-wide folder hold can arrive by event, not only by
// snapshot.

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

import QueueList from "../src/components/queue/QueueList";
import { useQueue, type QueueSnapshot } from "../src/components/queue/useQueue";
import type { Job } from "../src/components/queue/types";

interface Deferred<T> {
  promise: Promise<T>;
  resolve: (v: T) => void;
  reject: (e: unknown) => void;
}

function deferred<T>(): Deferred<T> {
  let resolve!: (v: T) => void;
  let reject!: (e: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const calls: Array<{ cmd: string; d: Deferred<QueueSnapshot> }> = [];
let latest: ReturnType<typeof useQueue> | null = null;

function job(over: Partial<Job> = {}): Job {
  return {
    id: "j1",
    url: "https://rutube.ru/video/a",
    mode: "audio",
    platform: "rutube",
    title: "A clip",
    state: "queued",
    held: false,
    ...over,
  };
}

const HELD = job({
  state: "queued",
  held: true,
  holdReason: "folder_not_writable",
  block: { kind: "folder_not_writable", reason: "folder_missing" },
});

const snap = (jobs: Job[], hold: string | null = null): QueueSnapshot => ({
  jobs,
  recoveredPaused: 0,
  hold,
});

function Harness() {
  const q = useQueue();
  latest = q;
  return (
    <QueueList
      jobs={q.jobs}
      recoveredPaused={q.recoveredPaused}
      hold={q.hold}
      logs={q.logs}
      actions={q.actions}
      chooseFolder={() => {}}
    />
  );
}

const lastCall = (cmd: string) => [...calls].reverse().find((c) => c.cmd === cmd)!;

async function flush() {
  await act(async () => {});
}

async function respond(cmd: string, s: QueueSnapshot) {
  await act(async () => {
    lastCall(cmd).d.resolve(s);
  });
  await flush();
}

async function emit(payload: unknown) {
  await act(async () => {
    handlers[0]({ payload });
  });
}

async function mountQueue(initial: QueueSnapshot = snap([])) {
  render(<Harness />);
  await respond("get_queue", initial);
}

beforeEach(() => {
  invokeMock.mockReset();
  handlers.length = 0;
  calls.length = 0;
  latest = null;
  invokeMock.mockImplementation((cmd: string) => {
    const d = deferred<QueueSnapshot>();
    calls.push({ cmd, d });
    return d.promise;
  });
});

afterEach(() => {
  cleanup();
});

describe("queue event/response ordering", () => {
  it("add_to_queue answering after the folder-hold event cannot hide the hold", async () => {
    await mountQueue();
    await act(async () => {
      latest!.actions.add("https://rutube.ru/video/a", "audio");
    });
    // the worker's held event reaches JS before the command's response
    await emit({ type: "queueJob", job: HELD });
    expect(screen.getByTestId("queue-folder-hold")).toBeInTheDocument();

    // the response was snapshotted in tick() right after dispatch: preparing
    await respond("add_to_queue", snap([job({ state: "preparing" })]));

    // the stale "preparing" copy must not turn the held row back into the
    // indeterminate "starting" state, and the banner must stay
    const row = screen.getByTestId("queue-row");
    expect(row.dataset.state).toBe("queued");
    expect(screen.getByTestId("hold-prose")).toBeInTheDocument();
    expect(screen.getByTestId("queue-folder-hold")).toBeInTheDocument();
    expect(screen.queryByText("starting…")).not.toBeInTheDocument();
  });

  it("add_to_queue answering after an instant failure cannot un-fail the row", async () => {
    await mountQueue();
    await act(async () => {
      latest!.actions.add("https://rutube.ru/video/a", "audio");
    });
    await emit({
      type: "queueJob",
      job: job({ state: "failed", errorClass: "not_found", errorSentence: "The link is gone." }),
    });
    await respond("add_to_queue", snap([job({ state: "preparing" })]));
    expect(screen.getByTestId("queue-row").dataset.state).toBe("failed");
    expect(screen.getByTestId("error-sentence")).toHaveTextContent("The link is gone.");
  });

  it("pause_job and dismiss_job responses replay the events that beat them", async () => {
    await mountQueue();
    await emit({ type: "queueJob", job: job({ id: "j1", state: "downloading", pct: 4 }) });
    await act(async () => {
      latest!.actions.pause("j1");
    });
    // events since the request: an old progress copy, then paused
    await emit({ type: "queueJob", job: job({ id: "j1", state: "downloading", pct: 10 }) });
    await emit({ type: "queueJob", job: job({ id: "j1", state: "paused", pct: 40 }) });
    // the response (snapshotted at request time) says paused but is otherwise
    // older — replaying [downloading(10), paused(40)] must leave it paused
    await respond("pause_job", snap([job({ id: "j1", state: "paused", pct: 4 })]));
    expect(screen.getByTestId("queue-row").dataset.state).toBe("paused");

    // same ordering for a removal: the event removes j2, the stale response
    // still lists it — j2 must stay removed
    await emit({ type: "queueJob", job: job({ id: "j2", title: "B clip", state: "downloading" }) });
    await act(async () => {
      latest!.actions.dismiss("j2");
    });
    await emit({ type: "queueRemoved", id: "j2" });
    expect(screen.getAllByTestId("queue-row")).toHaveLength(1);
    await respond(
      "dismiss_job",
      snap([
        job({ id: "j1", state: "paused", pct: 40 }),
        job({ id: "j2", title: "B clip", state: "downloading" }),
      ]),
    );
    expect(screen.getAllByTestId("queue-row")).toHaveLength(1);
    expect(screen.getByTestId("queue-row").dataset.state).toBe("paused");
  });

  it("a later get_queue requested after the hold event lifts the banner", async () => {
    await mountQueue();
    await act(async () => {
      latest!.actions.add("https://rutube.ru/video/a", "audio");
    });
    // Rule B, first half: the hold arrives by event and is visible at once
    await emit({ type: "queueJob", job: HELD });
    expect(screen.getByTestId("queue-folder-hold")).toBeInTheDocument();

    // Rule B, second half: a get_queue requested AFTER the event applies its
    // own hold (null — the folder works again) and clears the banner
    await act(async () => {
      latest!.actions.refresh();
    });
    await respond("get_queue", snap([job({ state: "queued" })]));
    expect(screen.queryByTestId("queue-folder-hold")).not.toBeInTheDocument();
    expect(screen.queryByTestId("hold-prose")).not.toBeInTheDocument();
  });

  it("control: a genuinely newer snapshot is not clobbered by an older event", async () => {
    await mountQueue();
    // this event predates the request — it must NOT be replayed on top
    await emit({ type: "queueJob", job: job({ id: "j1", state: "downloading", pct: 4 }) });
    await act(async () => {
      latest!.actions.pause("j1");
    });
    // no events while pause_job was in flight
    await respond("pause_job", snap([job({ id: "j1", state: "paused" })]));
    expect(screen.getByTestId("queue-row").dataset.state).toBe("paused");
  });
});
