import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";

const invokeMock = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: (...args: unknown[]) => invokeMock("open-dialog", ...args),
}));

import SettingsTab from "../src/components/SettingsTab";
import {
  PRESET_OPTIONS,
  SECTIONS,
  SETTINGS_LABELS,
  TEMPLATE_PRESETS,
} from "../src/strings";

// v2 settings as the backend returns them (through the migration)
const V2_SETTINGS = {
  schema_version: 2,
  save_path: "/home/me/Music",
  cookie_file: null,
  cookie_mode: "chrome",
  engine_path: null,
  theme: "system",
};

beforeEach(() => {
  invokeMock.mockReset();
  invokeMock.mockImplementation((cmd: string) =>
    cmd === "get_settings"
      ? Promise.resolve({ settings: { ...V2_SETTINGS }, notice: null })
      : Promise.resolve(undefined)
  );
  window.confirm = vi.fn(() => false);
});

describe("Settings sections (S-3)", () => {
  it("renders all seven sections, each with its own reset button", () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    for (const section of Object.values(SECTIONS)) {
      expect(screen.getByRole("heading", { name: section })).toBeInTheDocument();
      expect(
        screen.getByRole("button", { name: `Reset ${section} to defaults` })
      ).toBeInTheDocument();
    }
  });

  it("changes apply immediately — no Save button exists", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    fireEvent.change(await screen.findByLabelText("Theme"), {
      target: { value: "light" },
    });
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ theme: "light" }),
        })
      );
    });
    expect(screen.queryByRole("button", { name: "Save" })).not.toBeInTheDocument();
  });

  it("theme changes notify the shell so it re-applies the scheme", async () => {
    const onThemeChanged = vi.fn();
    render(<SettingsTab active onThemeChanged={onThemeChanged} />);
    fireEvent.change(await screen.findByLabelText("Theme"), {
      target: { value: "dark" },
    });
    expect(onThemeChanged).toHaveBeenCalledWith("dark");
  });

  it("reset restores the section's keys after confirmation", async () => {
    window.confirm = vi.fn(() => true);
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Save path");
    fireEvent.click(
      screen.getByRole("button", { name: `Reset Downloads to defaults` })
    );
    expect(window.confirm).toHaveBeenCalledWith(
      SETTINGS_LABELS.resetConfirm(SECTIONS.downloads)
    );
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ save_path: null, subfolders: true }),
        })
      );
    });
  });

  it("reset without confirmation changes nothing", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Save path");
    fireEvent.click(
      screen.getByRole("button", { name: `Reset Downloads to defaults` })
    );
    expect(window.confirm).toHaveBeenCalled();
    expect(invokeMock).not.toHaveBeenCalledWith(
      "set_settings",
      expect.anything()
    );
  });
});

// --- PR 4: Authorization (A-9…A-11) and Network (X-1…X-6) -------------------

const AUTH_ROWS = [
  { platform: "youtube", displayName: "YouTube", guideAnchor: "#youtube", loginExpected: false, chip: "file_ok", resolved: "file", reason: null, warnings: ["expired"] },
  { platform: "instagram", displayName: "Instagram", guideAnchor: "#instagram", loginExpected: true, chip: "login_expected", resolved: "none", reason: null, warnings: [] },
  { platform: "vk", displayName: "VK", guideAnchor: "#vk", loginExpected: true, chip: "browser", resolved: "browser", reason: null, warnings: [] },
  { platform: "rutube", displayName: "Rutube", guideAnchor: "#rutube", loginExpected: false, chip: "no_login", resolved: "none", reason: null, warnings: [] },
  { platform: "other", displayName: "Other site", guideAnchor: "#other", loginExpected: false, chip: "file_bad", resolved: "file", reason: "file_not_netscape", warnings: [] },
];

describe("Authorization section (A-9…A-11)", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_settings")
        return Promise.resolve({ settings: { ...V2_SETTINGS }, notice: null });
      if (cmd === "auth_status") return Promise.resolve(AUTH_ROWS);
      return Promise.resolve(undefined);
    });
    window.confirm = vi.fn(() => false);
  });

  it("renders one status chip per platform, computed from auth_status", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    expect((await screen.findByTestId("chip-youtube")).textContent).toBe(
      "cookies.txt — valid"
    );
    expect(screen.getByTestId("chip-instagram").textContent).toBe(
      "Instagram usually needs a login — add a cookies.txt file"
    );
    expect(screen.getByTestId("chip-vk").textContent).toBe("Browser: Chrome");
    expect(screen.getByTestId("chip-rutube").textContent).toBe("No login needed");
    expect(screen.getByTestId("chip-other").textContent).toBe(
      "Check this file (not a cookies.txt (Netscape) file)"
    );
  });

  it("shows non-blocking warnings and a how-to button per platform", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    expect(await screen.findByText(/cookies may have expired/i)).toBeInTheDocument();
    expect(
      screen.getByRole("button", {
        name: /How do I get cookies\.txt\? \(YouTube\)/i,
      })
    ).toBeInTheDocument();
    // no network probing happened: only auth_status/get_settings were asked
    expect(invokeMock).not.toHaveBeenCalledWith("test_proxy", expect.anything());
  });
});

describe("Network section (X-1…X-6)", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_settings")
        return Promise.resolve({
          settings: { ...V2_SETTINGS, proxy: "socks5://127.0.0.1:1080" },
          notice: null,
        });
      if (cmd === "auth_status") return Promise.resolve([]);
      if (cmd === "test_proxy")
        return Promise.resolve({ ok: true, ms: 240, class: "" });
      return Promise.resolve(undefined);
    });
    window.confirm = vi.fn(() => false);
  });

  it("shows the proxy field, per-platform overrides and the test result", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Proxy");
    expect(screen.getByLabelText("YouTube proxy override")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /test connection/i }));
    await waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("test_proxy");
    });
    expect(
      await screen.findByTestId("proxy-test-result")
    ).toHaveTextContent("Proxy works (240 ms)");
  });

  it("masks credentials in the shown address (X-5)", async () => {
    const { maskProxy } = await import("../src/components/SettingsTab");
    expect(maskProxy("socks5://alice:secret@host:1080")).toBe(
      "socks5://alice:•••@host:1080"
    );
    expect(maskProxy("http://host:3128")).toBe("http://host:3128");
  });
});

// --- PR 5: Downloads (N-1, N-2) and Output (F-1…F-6) sections ---------------

describe("Downloads section (N-1, N-2)", () => {
  it("offers the three one-click templates and a live example", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Filename template");
    for (const t of TEMPLATE_PRESETS) {
      expect(screen.getByRole("button", { name: t.label })).toBeInTheDocument();
    }
    expect(screen.getByTestId("template-example")).toHaveTextContent(
      "Example: Big jump over the creek"
    );
    fireEvent.click(screen.getByRole("button", { name: "Channel — Title" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({
            filename_template: "{channel} - {title}",
          }),
        })
      )
    );
    expect(screen.getByTestId("template-example")).toHaveTextContent(
      "Outdoors Lab - Big jump over the creek"
    );
  });

  it("refuses unknown tokens with the valid list (N-1)", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    fireEvent.change(await screen.findByLabelText("Filename template"), {
      target: { value: "{title} {bogus}" },
    });
    expect(screen.getByTestId("template-error")).toHaveTextContent(
      "valid tokens: title, channel, platform"
    );
    // no example while the template is invalid
    expect(screen.queryByTestId("template-example")).not.toBeInTheDocument();
  });

  it("sorts into platform subfolders by default and can be turned off (N-2)", async () => {
    render(<SettingsTab active onThemeChanged={() => {}} />);
    const box = (await screen.findByLabelText(
      "Sort into platform subfolders"
    )) as HTMLInputElement;
    expect(box.checked).toBe(true);
    fireEvent.click(box);
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ subfolders: false }),
        })
      )
    );
  });
});

describe("Output section (F-1…F-6)", () => {
  // output-focused mock: settings + (optionally) toggle_support rows
  function withOutput(
    settings: Record<string, unknown> = {},
    rows: Array<{ toggle: string; reason: string }> = []
  ) {
    invokeMock.mockReset();
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_settings") {
        return Promise.resolve({ settings: { ...V2_SETTINGS, ...settings }, notice: null });
      }
      if (cmd === "toggle_support") {
        return Promise.resolve(rows);
      }
      return Promise.resolve(undefined);
    });
    window.confirm = vi.fn(() => false);
  }

  it("lists the six presets and the full resolution list with defaults", async () => {
    withOutput();
    render(<SettingsTab active onThemeChanged={() => {}} />);
    const preset = (await screen.findByLabelText("Preset")) as HTMLSelectElement;
    expect([...preset.options].map((o) => o.value)).toEqual(
      PRESET_OPTIONS.map((p) => p.id)
    );
    const res = screen.getByLabelText("Resolution") as HTMLSelectElement;
    expect([...res.options].map((o) => o.value)).toEqual([
      "0", "360", "480", "720", "1080", "2160", "4320",
    ]);
    expect(preset.value).toBe("video-mp4");
    expect(res.value).toBe("1080");
  });

  it("applies the preset's default resolution (Universal 1080p, Best 2160p)", async () => {
    withOutput();
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Preset");
    fireEvent.change(screen.getByLabelText("Preset"), {
      target: { value: "video-best" },
    });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ preset: "video-best", resolution: 2160 }),
        })
      )
    );
    expect((screen.getByLabelText("Resolution") as HTMLSelectElement).value).toBe("2160");
  });

  it("shows the audio-quality selector only for the presets that convert (F-5)", async () => {
    withOutput();
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Preset");
    expect(screen.queryByLabelText("Audio quality")).not.toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Preset"), {
      target: { value: "audio-mp3" },
    });
    fireEvent.change(await screen.findByLabelText("Audio quality"), {
      target: { value: "192" },
    });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ preset: "audio-mp3", audio_bitrate: "192" }),
        })
      )
    );
    fireEvent.change(screen.getByLabelText("Preset"), {
      target: { value: "video-best" },
    });
    await waitFor(() => {
      expect(screen.queryByLabelText("Audio quality")).not.toBeInTheDocument();
    });
  });

  it("disables a toggle the output cannot honour, with the backend reason (F-6)", async () => {
    withOutput({}, [{ toggle: "cover", reason: "This container cannot hold a cover" }]);
    render(<SettingsTab active onThemeChanged={() => {}} />);
    const cover = (await screen.findByLabelText("Embed cover")) as HTMLInputElement;
    expect(cover).toBeDisabled();
    expect(
      screen.getByText(/Embed cover — This container cannot hold a cover/)
    ).toBeInTheDocument();
    const meta = screen.getByLabelText("Embed metadata") as HTMLInputElement;
    expect(meta).not.toBeDisabled();
  });

  it("edits the Custom preset controls", async () => {
    withOutput();
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Container");
    fireEvent.change(screen.getByLabelText("Container"), { target: { value: "webm" } });
    fireEvent.change(screen.getByLabelText("Video codec"), { target: { value: "vp9" } });
    fireEvent.change(screen.getByLabelText("Frame-rate cap"), { target: { value: "60" } });
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({
            custom_container: "webm",
            custom_video_codec: "vp9",
            custom_fps_cap: 60,
          }),
        })
      )
    );
  });

  it("reset Output restores the format defaults (S-2)", async () => {
    withOutput({ preset: "audio-mp3", resolution: 480, audio_bitrate: "320" });
    window.confirm = vi.fn(() => true);
    render(<SettingsTab active onThemeChanged={() => {}} />);
    await screen.findByLabelText("Preset");
    fireEvent.click(screen.getByRole("button", { name: "Reset Output to defaults" }));
    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith(
        "set_settings",
        expect.objectContaining({
          settings: expect.objectContaining({
            preset: "video-mp4",
            resolution: 1080,
            audio_bitrate: "auto",
            custom_container: "mkv",
            custom_fps_cap: 0,
            custom_sdr_only: true,
          }),
        })
      )
    );
  });
});
