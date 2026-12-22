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
  listen: (_e: string, handler: (e: { payload: unknown }) => void) => {
    handlers.push(handler);
    return Promise.resolve(() => {});
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: (...args: unknown[]) => openMock(...args),
}));

import App from "../src/App";
import { migrationBanner, SETTINGS_NOTICE } from "../src/strings";

function emit(payload: unknown) {
  act(() => {
    handlers.forEach((h) => h({ payload }));
  });
}

// offline classifier double mirroring platform::classify (host shapes only)
function classify(input: string) {
  if (!/\./.test(input.trim())) {
    return { normalized: null, platform: "other", displayName: "Other site" };
  }
  const lower = input.toLowerCase();
  const displayName = lower.includes("youtu")
    ? "YouTube"
    : lower.includes("instagram")
      ? "Instagram"
      : lower.includes("vk.") || lower.includes("vkvideo")
        ? "VK"
        : lower.includes("rutube")
          ? "Rutube"
          : "Other site";
  return { normalized: input, displayName };
}

// stateful backend double: set_cookie_file / set_settings mutate the store
function makeBackend(initial: Record<string, unknown>) {
  const store: Record<string, unknown> = { theme: "system", ...initial };
  invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
    switch (cmd) {
      case "get_settings":
        return Promise.resolve({ settings: { ...store }, notice: null });
      case "get_history":
        return Promise.resolve([]);
      case "set_settings":
        Object.assign(store, (args as { settings: Record<string, unknown> }).settings);
        return Promise.resolve(undefined);
      case "set_cookie_file": {
        // mirrors the real command: the pick lands on YouTube AND the
        // Other-sites default (the A-3 surfaces), plus the legacy field
        const path = (args as { path: string }).path;
        store.cookie_file = path;
        store.auth = {
          ...((store.auth as Record<string, unknown>) ?? {}),
          youtube: { mode: "file", path },
          other: { mode: "file", path },
        };
        return Promise.resolve(undefined);
      }
      case "classify_link":
        return Promise.resolve(classify((args as { input: string }).input));
      case "engine_version":
        return Promise.resolve({ version: "2026.10.10.233141", origin: "user" });
      case "migration_status":
        return Promise.resolve({ imported: false, downloads: 0 });
      case "auth_status":
        return Promise.resolve([]);
      case "test_proxy":
        return Promise.resolve({ ok: true, ms: 240, class: "" });
      case "open_guide":
        return Promise.resolve(undefined);
      case "health_check":
        return Promise.resolve({ ok: true, components: [] });
      case "update_engine":
        store.updatedTag = true;
        return Promise.resolve("2026.10.20.233405");
      default:
        return Promise.resolve(undefined);
    }
  });
  return store;
}

async function renderApp() {
  return render(<App />);
}

describe("Winch tabs shell", () => {
  it("announces a one-time import from a 0.0.x install and dismisses it", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "migration_status")
        return Promise.resolve({ imported: true, downloads: 12 });
      if (cmd === "health_check")
        return Promise.resolve({ ok: true, components: [] });
      if (cmd === "get_history") return Promise.resolve([]);
      return Promise.resolve(undefined);
    });
    await renderApp();
    const banner = await screen.findByTestId("migration");
    expect(banner).toHaveTextContent(migrationBanner(12));
    fireEvent.click(screen.getByRole("button", { name: /dismiss/i }));
    expect(screen.queryByTestId("migration")).not.toBeInTheDocument();
  });

  it("shows no import banner when nothing was imported", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "migration_status")
        return Promise.resolve({ imported: false, downloads: 0 });
      if (cmd === "health_check")
        return Promise.resolve({ ok: true, components: [] });
      if (cmd === "get_history") return Promise.resolve([]);
      return Promise.resolve(undefined);
    });
    await renderApp();
    await screen.findByLabelText("URL");
    expect(screen.queryByTestId("migration")).not.toBeInTheDocument();
  });

  beforeEach(() => {
    invokeMock.mockReset();
    openMock.mockReset();
    openMock.mockResolvedValue(null);
    handlers.length = 0;
    window.localStorage.clear();
    window.confirm = vi.fn(() => false);
    makeBackend({ save_path: null, cookie_file: null, engine_path: null });
  });

  it("shows Download, History and Settings tabs, starting on Download", async () => {
    await renderApp();
    for (const name of ["Download", "History", "Settings"]) {
      expect(screen.getByRole("tab", { name: new RegExp(name) })).toBeInTheDocument();
    }
    expect(screen.getByLabelText("URL")).toBeInTheDocument();
  });

  it("keeps Download state while visiting other tabs", async () => {
    await renderApp();
    fireEvent.change(screen.getByLabelText("URL"), {
      target: { value: "https://youtu.be/keep" },
    });
    fireEvent.click(screen.getByRole("tab", { name: /History/ }));
    fireEvent.click(screen.getByRole("tab", { name: /Download/ }));
    expect(screen.getByLabelText("URL")).toHaveValue("https://youtu.be/keep");
  });

  it("settings tab lists the sections of S-3 with save path, cookies and engine override", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    expect(await screen.findByLabelText("Save path")).toBeInTheDocument();
    // A-1: one cookie source per platform row
    expect(screen.getAllByLabelText(/Cookie source — /)).toHaveLength(5);
    expect(screen.getByLabelText("Cookie source — YouTube")).toBeInTheDocument();
    expect(screen.getByLabelText("Cookie source — Other site")).toBeInTheDocument();
    expect(screen.getByLabelText("Engine")).toBeInTheDocument();
    expect(screen.getByLabelText("Theme")).toBeInTheDocument();
    for (const section of [
      "Downloads",
      "Output",
      "Authorization",
      "Network",
      "Interface",
      "Engine",
      "Advanced",
    ]) {
      expect(screen.getByRole("heading", { name: section })).toBeInTheDocument();
    }
    expect(screen.getByTestId("engine-info")).toHaveTextContent(
      "2026.10.10.233141"
    );
  });

  it("preflight complains about missing components and blocks Download", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "health_check") {
        return Promise.resolve({
          ok: false,
          components: [
            {
              name: "ffmpeg",
              ok: false,
              detail: "missing or not executable: /bundle/engine/ffmpeg",
            },
            { name: "deno", ok: false, detail: "deno not found on PATH" },
          ],
        });
      }
      if (cmd === "get_history") return Promise.resolve([]);
      return Promise.resolve(undefined);
    });
    await renderApp();
    const banner = await screen.findByTestId("preflight");
    expect(banner).toHaveTextContent(/ffmpeg/i);
    expect(banner).toHaveTextContent(/deno/i);
    expect(screen.getByRole("button", { name: /add to queue/i })).toBeDisabled();
  });

  it("preflight Recheck re-runs the health check and clears once healthy", async () => {
    let healthy = false;
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "health_check") {
        return Promise.resolve(
          healthy
            ? { ok: true, components: [] }
            : {
                ok: false,
                components: [
                  { name: "yt-dlp", ok: false, detail: "missing" },
                ],
              }
        );
      }
      if (cmd === "get_history") return Promise.resolve([]);
      return Promise.resolve(undefined);
    });
    await renderApp();
    await screen.findByTestId("preflight");
    healthy = true;
    fireEvent.click(screen.getByRole("button", { name: /recheck/i }));
    await waitFor(() => {
      expect(screen.queryByTestId("preflight")).not.toBeInTheDocument();
    });
  });

  it("cookie source none applies immediately for the chosen platform", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    const select = await screen.findByLabelText("Cookie source — YouTube");
    fireEvent.change(select, { target: { value: "none" } });
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({
            auth: expect.objectContaining({
              youtube: expect.objectContaining({ mode: "none" }),
            }),
          }),
        })
      );
    });
    // no separate Save step exists any more
    expect(screen.queryByRole("button", { name: "Save" })).not.toBeInTheDocument();
  });

  it("settings are refetched when the tab opens, not stale from mount", async () => {
    // row pick lands AFTER app mounted; settings tab must see it
    makeBackend({ save_path: "/some", cookie_file: null, engine_path: null });
    await renderApp();
    emit({
      type: "queueJob",
      job: {
        id: "j1",
        url: "https://youtu.be/x",
        mode: "audio",
        platform: "youtube",
        title: "A clip",
        state: "failed",
        held: false,
        errorClass: "auth_required",
        errorSentence: "YouTube needs you to sign in. Add a cookies.txt file.",
        errorTail: "ERROR: could not copy chrome cookie database",
        offerUpdateEngine: false,
      },
    });
    openMock.mockResolvedValue("/home/me/cookies.txt");
    fireEvent.click(screen.getByRole("button", { name: "Add cookies.txt" }));
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("set_cookie_file", {
        path: "/home/me/cookies.txt",
      });
    });
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    // fresh fetch must show the picked cookie, not the mount-time null
    await waitFor(async () => {
      expect(await screen.findByLabelText("Cookies file — YouTube")).toHaveValue(
        "/home/me/cookies.txt"
      );
    });
  });

  it("a save-path edit persists the full current state immediately", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    const input = await screen.findByLabelText("Save path");
    fireEvent.change(input, { target: { value: "/home/me/Videos" } });
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({
            save_path: "/home/me/Videos",
            cookie_mode: "none",
            theme: "system",
          }),
        })
      );
    });
  });

  it("engine override picker persists engine_path immediately", async () => {
    openMock.mockResolvedValue("/opt/newengine/yt-dlp");
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    fireEvent.click(await screen.findByRole("button", { name: /browse engine/i }));
    await waitFor(() => {
      expect(openMock).toHaveBeenCalled();
    });
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({
            engine_path: "/opt/newengine/yt-dlp",
          }),
        })
      );
    });
  });

  it("clear engine override resets path and persists null", async () => {
    makeBackend({ save_path: null, cookie_file: null, engine_path: "/old/yt-dlp" });
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    fireEvent.click(await screen.findByRole("button", { name: /clear engine/i }));
    await waitFor(() => {
      expect(screen.getByLabelText("Engine")).toHaveValue("");
    });
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ engine_path: null }),
        })
      );
    });
  });

  it("save path browse applies the folder choice immediately", async () => {
    openMock.mockResolvedValue("/home/me/picked_music");
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    fireEvent.click(await screen.findByRole("button", { name: /browse save path/i }));
    expect(await screen.findByLabelText("Save path")).toHaveValue(
      "/home/me/picked_music"
    );
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ save_path: "/home/me/picked_music" }),
        })
      );
    });
  });

  it("cookies file browse persists the platform source immediately", async () => {
    openMock.mockResolvedValue("/home/me/cookies.txt");
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    fireEvent.change(await screen.findByLabelText("Cookie source — YouTube"), {
      target: { value: "file" },
    });
    fireEvent.click(
      await screen.findByRole("button", { name: /browse cookies — youtube/i })
    );
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({
            auth: expect.objectContaining({
              youtube: expect.objectContaining({
                mode: "file",
                path: "/home/me/cookies.txt",
              }),
            }),
          }),
        })
      );
    });
    expect(
      await screen.findByLabelText("Cookies file — YouTube")
    ).toHaveValue("/home/me/cookies.txt");
  });

  it("update engine shows fresh version after update", async () => {
    const store = makeBackend({ save_path: null, cookie_file: null, engine_path: null });
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    await screen.findByTestId("engine-info");
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "engine_version")
        return Promise.resolve({ version: "2026.10.20.233405", origin: "user" });
      if (cmd === "update_engine") return Promise.resolve("2026.10.20.233405");
      if (cmd === "get_history") return Promise.resolve([]);
      if (cmd === "health_check")
        return Promise.resolve({ ok: true, components: [] });
      if (cmd === "get_settings")
        return Promise.resolve({ settings: { ...store }, notice: null });
      return Promise.resolve(undefined);
    });
    fireEvent.click(screen.getByRole("button", { name: /update engine/i }));
    await waitFor(async () => {
      expect((await screen.findByTestId("engine-info")).textContent).toContain(
        "2026.10.20.233405"
      );
    });
  });

  it("disables Update engine while an update is in flight", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    await screen.findByTestId("engine-info");
    let release: (() => void) | undefined;
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "update_engine")
        return new Promise<string>((res) => {
          release = () => res("2026.10.20.233405");
        });
      if (cmd === "engine_version")
        return Promise.resolve({ version: "2026.10.10.233141", origin: "user" });
      if (cmd === "get_history") return Promise.resolve([]);
      if (cmd === "health_check")
        return Promise.resolve({ ok: true, components: [] });
      return Promise.resolve(undefined);
    });
    fireEvent.click(screen.getByRole("button", { name: /update engine/i }));
    expect(screen.getByRole("button", { name: /updating/i })).toBeDisabled();
    release!();
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: /update engine/i })
      ).toBeEnabled()
    );
  });

  it("shows the localized updater failure sentence and re-enables the button", async () => {
    makeBackend({ save_path: null, cookie_file: null, engine_path: null });
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    await screen.findByTestId("engine-info");
    const fallback = invokeMock.getMockImplementation()!;
    let failure: unknown = { error: "timeout" };
    invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "update_engine") return Promise.reject(failure);
      return fallback(cmd, args);
    });

    fireEvent.click(screen.getByRole("button", { name: /update engine/i }));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The update server did not respond in time. Check your connection and try again."
    );
    // #81: the button is usable again after a failure
    expect(screen.getByRole("button", { name: /update engine/i })).toBeEnabled();

    failure = { error: "checksumMismatch", expected: "a", actual: "b" };
    fireEvent.click(screen.getByRole("button", { name: /update engine/i }));
    await waitFor(() =>
      expect(screen.getByRole("alert")).toHaveTextContent(
        "The downloaded engine did not match the published checksum. The previous engine was kept."
      )
    );
    expect(screen.getByRole("button", { name: /update engine/i })).toBeEnabled();

    // an untagged rejection still reaches the user
    failure = "raw backend failure";
    fireEvent.click(screen.getByRole("button", { name: /update engine/i }));
    await waitFor(() =>
      expect(screen.getByRole("alert")).toHaveTextContent("raw backend failure")
    );
  });

  it("surfaces a failed settings save instead of swallowing it", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    await screen.findByLabelText("Save path");
    invokeMock.mockImplementation((cmd: string) =>
      cmd === "set_settings"
        ? Promise.reject("disk full")
        : Promise.resolve(undefined)
    );
    fireEvent.change(screen.getByLabelText("Save path"), {
      target: { value: "/elsewhere" },
    });
    expect(await screen.findByRole("alert")).toHaveTextContent(/save failed/i);
  });

  // --- PR 3: theme in settings (S-3) --------------------------------------

  it("theme toggle cycles system → light → dark → system and persists", async () => {
    await renderApp();
    const toggle = screen.getByRole("button", { name: /color theme/i });
    expect(toggle).toHaveAttribute("aria-label", "Color theme: system");
    // the effect applies the theme one tick after the label rendered
    await waitFor(() => {
      expect(document.documentElement.dataset.theme).toBe("dark"); // jsdom: no light OS preference
    });

    fireEvent.click(toggle);
    expect(toggle).toHaveAttribute("aria-label", "Color theme: light");
    expect(document.documentElement.dataset.theme).toBe("light");
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ theme: "light" }),
        })
      );
    });

    fireEvent.click(toggle);
    expect(toggle).toHaveAttribute("aria-label", "Color theme: dark");
    fireEvent.click(toggle);
    expect(toggle).toHaveAttribute("aria-label", "Color theme: system");
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ theme: "system" }),
        })
      );
    });
  });

  it("theme stored in settings wins over the localStorage mirror", async () => {
    window.localStorage.setItem("winch-theme", "light");
    await renderApp();
    // the mirror applies first, then settings (system) override it — there
    // is no carry-over from a 0.0.x install and the mirror is not a source
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /color theme: system/i })).toBeInTheDocument();
    });
    await waitFor(() => {
      expect(document.documentElement.dataset.theme).toBe("dark"); // jsdom: no light OS preference
    });
  });

  it("Q-10: closing with unfinished jobs asks — Quit calls confirm_quit, Stay stays", async () => {
    await renderApp();
    emit({ type: "quitRequested", unfinished: 2 });
    const dialog = await screen.findByRole("alertdialog");
    expect(dialog).toHaveTextContent(
      "Quit? 2 downloads will be paused and can be resumed next time."
    );
    fireEvent.click(screen.getByRole("button", { name: "Quit" }));
    await waitFor(() => expect(invokeMock).toHaveBeenCalledWith("confirm_quit"));
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    emit({ type: "quitRequested", unfinished: 1 });
    await screen.findByRole("alertdialog");
    fireEvent.click(screen.getByRole("button", { name: "Stay" }));
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
  });

  it("U-6: Ctrl/Cmd+1/2/3 switch tabs", async () => {
    await renderApp();
    fireEvent.keyDown(window, { key: "2", ctrlKey: true });
    expect(screen.getByRole("tab", { name: /History/ })).toHaveAttribute("aria-selected", "true");
    fireEvent.keyDown(window, { key: "1", ctrlKey: true });
    expect(screen.getByRole("tab", { name: /Download/ })).toHaveAttribute("aria-selected", "true");
    fireEvent.keyDown(window, { key: "3", metaKey: true });
    expect(screen.getByRole("tab", { name: /Settings/ })).toHaveAttribute("aria-selected", "true");
  });

  it("a settings file without a theme stays on the system default and persists nothing", async () => {
    makeBackend({ theme: null, save_path: null, cookie_file: null, engine_path: null });
    await renderApp();
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /color theme: system/i })).toBeInTheDocument();
    });
    expect(invokeMock).not.toHaveBeenCalledWith(
      "set_settings",
      expect.objectContaining({ settings: expect.objectContaining({ theme: "light" }) })
    );
  });

  it("shows the settings notice once and dismisses it", async () => {
    makeBackend({ notice: undefined });
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_settings")
        return Promise.resolve({
          settings: { save_path: null, cookie_file: null, engine_path: null, theme: "system" },
          notice: SETTINGS_NOTICE,
        });
      if (cmd === "health_check")
        return Promise.resolve({ ok: true, components: [] });
      if (cmd === "migration_status")
        return Promise.resolve({ imported: false, downloads: 0 });
      if (cmd === "get_history") return Promise.resolve([]);
      return Promise.resolve(undefined);
    });
    await renderApp();
    const notice = await screen.findByTestId("settings-notice");
    expect(notice).toHaveTextContent(SETTINGS_NOTICE);
    fireEvent.click(screen.getByRole("button", { name: /dismiss/i }));
    expect(screen.queryByTestId("settings-notice")).not.toBeInTheDocument();
  });

  // --- PR 3: platform badge and invalid-link hint (P-4) --------------------

  it("shows a platform badge for a recognized link", async () => {
    await renderApp();
    fireEvent.change(screen.getByLabelText("URL"), {
      target: { value: "https://youtu.be/abc" },
    });
    expect(await screen.findByTestId("platform-badge")).toHaveTextContent("YouTube");
    expect(screen.queryByTestId("link-hint")).not.toBeInTheDocument();
  });

  it("shows the not-a-link hint for invalid input and clears both on empty", async () => {
    await renderApp();
    const input = screen.getByLabelText("URL");
    fireEvent.change(input, { target: { value: "not a link" } });
    expect(await screen.findByTestId("link-hint")).toHaveTextContent(
      "That doesn't look like a link"
    );
    expect(screen.queryByTestId("platform-badge")).not.toBeInTheDocument();
    fireEvent.change(input, { target: { value: "" } });
    expect(screen.queryByTestId("link-hint")).not.toBeInTheDocument();
    expect(screen.queryByTestId("platform-badge")).not.toBeInTheDocument();
  });
});
