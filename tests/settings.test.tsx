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
