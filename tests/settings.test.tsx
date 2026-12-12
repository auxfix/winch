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
import { SECTIONS, SETTINGS_LABELS } from "../src/strings";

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
