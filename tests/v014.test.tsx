import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

const invokeMock = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
}));

import App from "../src/App";
import { linkFromClipboard } from "../src/clipboard";
import { getStrings } from "../src/i18n";

// stateful backend double for the v0.1.4 features
function makeBackend(initial: Record<string, unknown> = {}, overrides: Record<string, (args?: any) => unknown> = {}) {
  const store: Record<string, unknown> = {
    theme: "system",
    language: "system",
    clipboard_watcher: false,
    ...initial,
  };
  invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
    if (overrides[cmd]) return Promise.resolve(overrides[cmd](args));
    switch (cmd) {
      case "get_settings":
        return Promise.resolve({ settings: { ...store }, notice: null });
      case "set_settings":
        Object.assign(store, (args as { settings: Record<string, unknown> }).settings);
        return Promise.resolve(undefined);
      case "get_history":
        return Promise.resolve([]);
      case "health_check":
        return Promise.resolve({ ok: true, components: [] });
      case "migration_status":
        return Promise.resolve({ imported: false, downloads: 0 });
      case "engine_version":
        return Promise.resolve({ version: "2026.12.17", origin: "bundled" });
      case "classify_link":
        return Promise.resolve({ normalized: "https://youtu.be/pop", platform: "youtube", displayName: "YouTube" });
      case "fetch_metadata":
        return Promise.resolve({
          platform: "youtube",
          title: "Clip",
          channel: "Channel",
          durationSecs: 10,
          thumbnail: null,
          kind: "video",
          isLive: false,
          heights: [1080],
          playlist: null,
          estimatedBytes: null,
          uploadDate: null,
          videoId: "pop",
        });
      case "auth_status":
        return Promise.resolve([]);
      default:
        return Promise.resolve(undefined);
    }
  });
  return store;
}

beforeEach(() => {
  invokeMock.mockReset();
  window.localStorage.clear();
  window.confirm = vi.fn(() => true);
  makeBackend();
});

describe("#22 translated interface (EN/RU)", () => {
  it("has a Russian mirror with the same keys as English", () => {
    const en = getStrings("en") as unknown as Record<string, unknown>;
    const ru = getStrings("ru") as unknown as Record<string, unknown>;
    const walk = (a: unknown, b: unknown, path: string) => {
      if (a && typeof a === "object" && !Array.isArray(a)) {
        expect(b && typeof b === "object", path).toBeTruthy();
        for (const k of Object.keys(a as Record<string, unknown>)) {
          walk((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k], `${path}.${k}`);
        }
      } else if (Array.isArray(a)) {
        expect(Array.isArray(b), path).toBe(true);
        expect((b as unknown[]).length, path).toBe(a.length);
      } else {
        expect(a, path).toBeDefined();
        expect(b, path).toBeDefined();
      }
    };
    walk(en, ru, "strings");
    expect((en.TABS as Record<string, string>).download).toBe("Download");
    expect((ru.TABS as Record<string, string>).download).toBe("Загрузка");
  });

  it("renders Russian when the setting says russian", async () => {
    makeBackend({ language: "russian" });
    render(<App />);
    expect(await screen.findByRole("tab", { name: /Загрузка/ })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /История/ })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /Настройки/ })).toBeInTheDocument();
    expect(screen.getByLabelText("Ссылка")).toBeInTheDocument();
  });

  it("switches language immediately and persists it", async () => {
    render(<App />);
    await screen.findByLabelText("URL");
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    const select = await screen.findByLabelText("Language");
    fireEvent.change(select, { target: { value: "russian" } });
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ language: "russian" }),
        }),
      );
    });
    expect(await screen.findByLabelText("Ссылка")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /Настройки/ })).toBeInTheDocument();
  });
});

describe("#38 About box (U-8)", () => {
  it("shows app version, yt-dlp attribution, links and disclaimer", async () => {
    makeBackend({}, {
      app_version: () => "0.1.4",
      engine_version: () => ({ version: "2026.12.17", origin: "bundled" }),
    });
    render(<App />);
    await screen.findByLabelText("URL");
    fireEvent.click(screen.getByRole("button", { name: "About Winch" }));
    const dialog = await screen.findByTestId("about-dialog");
    await waitFor(() => expect(screen.getByTestId("about-version")).toHaveTextContent("Version 0.1.4"));
    expect(screen.getByTestId("about-powered")).toHaveTextContent(
      "Powered by yt-dlp 2026.12.17, FFmpeg, deno",
    );
    expect(dialog).toHaveTextContent("Not affiliated with or endorsed by YouTube, Instagram, Meta, VK or Rutube.");
    fireEvent.click(screen.getByRole("button", { name: "Website" }));
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("open_link", {
        url: "https://auxfix.github.io/winch-site/",
      });
    });
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByTestId("about-dialog")).not.toBeInTheDocument();
  });
});

describe("#24 Check for updates (never automatic)", () => {
  it("only calls the manifest when the button is clicked and opens the landing", async () => {
    makeBackend({}, {
      check_for_update: () => ({
        current: "0.1.4",
        latest: "0.1.5",
        updateAvailable: true,
        url: "https://auxfix.github.io/winch-site/",
      }),
    });
    render(<App />);
    await screen.findByLabelText("URL");
    expect(invokeMock).not.toHaveBeenCalledWith("check_for_update", expect.anything());
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Check for updates" }));
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("check_for_update");
    });
    expect(await screen.findByTestId("update-result")).toHaveTextContent("Winch v0.1.5 is available.");
    fireEvent.click(screen.getByRole("button", { name: "Open download page" }));
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("open_link", {
        url: "https://auxfix.github.io/winch-site/",
      });
    });
  });

  it("says up to date when the manifest matches", async () => {
    makeBackend({}, {
      check_for_update: () => ({
        current: "0.1.4",
        latest: "0.1.4",
        updateAvailable: false,
        url: "https://auxfix.github.io/winch-site/",
      }),
    });
    render(<App />);
    await screen.findByLabelText("URL");
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Check for updates" }));
    expect(await screen.findByTestId("update-result")).toHaveTextContent(
      "You have the latest version (v0.1.4).",
    );
  });
});

describe("#10 clipboard watcher", () => {
  it("recognises only single-link clipboard text", () => {
    expect(linkFromClipboard("https://youtu.be/abc")).toBe("https://youtu.be/abc");
    expect(linkFromClipboard("  www.example.com/video  ")).toBe("https://www.example.com/video");
    expect(linkFromClipboard("just some text")).toBeNull();
    expect(linkFromClipboard("two https://a.example links")).toBeNull();
    expect(linkFromClipboard("")).toBeNull();
  });

  it("stays off by default and offers Preview only when enabled", async () => {
    makeBackend();
    render(<App />);
    await screen.findByLabelText("URL");
    expect(invokeMock).not.toHaveBeenCalledWith("read_clipboard_text");
    expect(screen.queryByTestId("clipboard-offer")).not.toBeInTheDocument();
    makeBackend({}, { read_clipboard_text: () => "https://youtu.be/pop" });
    fireEvent.click(screen.getByRole("tab", { name: /Settings/ }));
    const toggle = await screen.findByLabelText("Watch clipboard for links");
    fireEvent.click(toggle);
    const offer = await screen.findByTestId("clipboard-offer");
    expect(offer).toHaveTextContent("https://youtu.be/pop");
    fireEvent.click(screen.getByRole("button", { name: "Preview" }));
    await waitFor(() => {
      expect(screen.getByLabelText("URL")).toHaveValue("https://youtu.be/pop");
    });
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "fetch_metadata",
        expect.objectContaining({ url: "https://youtu.be/pop" }),
      );
    });
    expect(screen.queryByTestId("clipboard-offer")).not.toBeInTheDocument();
  });

  it("Dismiss closes the offer without previewing", async () => {
    makeBackend({ clipboard_watcher: true }, { read_clipboard_text: () => "https://youtu.be/pop" });
    render(<App />);
    const offer = await screen.findByTestId("clipboard-offer");
    fireEvent.click(screen.getByRole("button", { name: "Dismiss" }));
    expect(offer).not.toBeInTheDocument();
    expect(invokeMock).not.toHaveBeenCalledWith("fetch_metadata", expect.anything());
  });
});
