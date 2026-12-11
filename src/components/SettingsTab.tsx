import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { SECTIONS, SETTINGS_LABELS, type Theme } from "../strings";

type CookieMode = "chrome" | "none" | "file";
type SectionId = keyof typeof SECTIONS;

// Schema v2 key set; the source of truth for names and defaults is the
// backend (src-tauri/src/settings.rs, asserted by s3_defaults_table).
interface Settings {
  schema_version: number;
  save_path: string | null;
  filename_template: string;
  subfolders: boolean;
  preset: string;
  resolution: number;
  parallel_downloads: number;
  parallel_per_platform: number;
  retries: number;
  stall_timeout_secs: number;
  keep_partial: boolean;
  embed_metadata: boolean;
  embed_chapters: boolean;
  embed_cover: boolean;
  proxy: string;
  theme: Theme | null;
  cookie_file: string | null;
  cookie_mode: CookieMode | null;
  engine_path: string | null;
}

// Render-time fallback (dev/no-backend); real defaults live in the backend.
const FALLBACK: Settings = {
  schema_version: 2,
  save_path: null,
  filename_template: "{title}",
  subfolders: true,
  preset: "video-mp4",
  resolution: 1080,
  parallel_downloads: 2,
  parallel_per_platform: 1,
  retries: 2,
  stall_timeout_secs: 180,
  keep_partial: false,
  embed_metadata: true,
  embed_chapters: true,
  embed_cover: false,
  proxy: "",
  theme: "system",
  cookie_file: null,
  cookie_mode: "chrome",
  engine_path: null,
};

function normalize(s: Partial<Settings>): Settings {
  return {
    ...FALLBACK,
    ...s,
    // a stored cookie file means file mode, even on legacy settings files
    cookie_mode: s.cookie_mode ?? (s.cookie_file ? "file" : "chrome"),
  };
}

// The keys each section owns; "Reset to defaults" restores exactly these
// (S-2). Sections render only what works today; later PRs add the controls.
const SECTION_DEFAULTS: Record<SectionId, Partial<Settings>> = {
  downloads: { save_path: null, filename_template: FALLBACK.filename_template, subfolders: true },
  output: { preset: FALLBACK.preset, resolution: FALLBACK.resolution },
  authorization: { cookie_mode: "chrome", cookie_file: null },
  network: { proxy: "" },
  interface: { theme: "system" },
  engine: { engine_path: null },
  advanced: { keep_partial: false },
};

interface EngineInfo {
  version: string | null;
  origin: string;
}

export default function SettingsTab({
  active,
  onThemeChanged,
}: {
  active: boolean;
  onThemeChanged: (theme: Theme) => void;
}) {
  const [draft, setDraft] = useState<Settings>(FALLBACK);
  const [engine, setEngine] = useState<EngineInfo | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [updateBusy, setUpdateBusy] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);

  // refetch on every open so backend-written changes (banner cookie picks,
  // engine updates, the theme fold) are never clobbered by a stale draft
  useEffect(() => {
    if (!active) {
      return;
    }
    invoke<{ settings: Partial<Settings>; notice: string | null }>("get_settings")
      .then(({ settings }) => setDraft(normalize(settings)))
      .catch(() => setDraft(FALLBACK));
    invoke<EngineInfo>("engine_version")
      .then(setEngine)
      .catch(() => setEngine(null));
  }, [active]);

  // S-2: changes apply immediately — every edit persists at once
  const apply = (next: Settings) => {
    setDraft(next);
    setSaveError(null);
    invoke("set_settings", { settings: next }).catch((e) => setSaveError(String(e)));
  };

  const change = (patch: Partial<Settings>) => apply({ ...draft, ...patch });

  const resetSection = (section: SectionId) => {
    if (!window.confirm(SETTINGS_LABELS.resetConfirm(SECTIONS[section]))) {
      return;
    }
    change(SECTION_DEFAULTS[section]);
  };

  const browseFolder = async () => {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked === "string") {
      change({ save_path: picked });
    }
  };

  const browseCookies = async () => {
    const picked = await open({
      multiple: false,
      filters: [{ name: "cookies", extensions: ["txt"] }],
    });
    if (typeof picked === "string") {
      try {
        // persist immediately; banner flow depends on it landing even if the
        // settings draft is never saved
        await invoke("set_cookie_file", { path: picked });
        apply({ ...draft, cookie_file: picked, cookie_mode: "file" });
      } catch (e) {
        setSaveError(String(e));
      }
    }
  };

  const changeCookieMode = (mode: CookieMode) => {
    change({
      cookie_mode: mode,
      // file wins over mode on the backend; clear it so the choice is honest
      cookie_file: mode === "file" ? draft.cookie_file : null,
    });
  };

  const browseEngine = async () => {
    const picked = await open({ multiple: false });
    if (typeof picked === "string") {
      change({ engine_path: picked });
    }
  };

  const changeTheme = (theme: Theme) => {
    change({ theme });
    onThemeChanged(theme);
  };

  const updateEngine = async () => {
    if (updateBusy) {
      return;
    }
    setUpdateBusy(true);
    setUpdateError(null);
    try {
      await invoke("update_engine");
      invoke<EngineInfo>("engine_version")
        .then(setEngine)
        .catch(() => setEngine(null));
    } catch (e) {
      setUpdateError(String(e));
    } finally {
      setUpdateBusy(false);
    }
  };

  const sectionHeader = (id: SectionId) => (
    <div className="section-head">
      <h2>{SECTIONS[id]}</h2>
      <button
        aria-label={`Reset ${SECTIONS[id]} to defaults`}
        onClick={() => resetSection(id)}
      >
        {SETTINGS_LABELS.reset}
      </button>
    </div>
  );

  return (
    <div className="settings" hidden={!active}>
      <div className="card">
        {sectionHeader("downloads")}
        <label>
          <span>{SETTINGS_LABELS.savePath}</span>
          <input
            value={draft.save_path ?? ""}
            onChange={(e) => change({ save_path: e.target.value })}
          />
          <button aria-label="Browse save path" onClick={browseFolder}>
            {SETTINGS_LABELS.browse}
          </button>
        </label>
      </div>

      <div className="card">
        {sectionHeader("output")}
        <p className="hint">{SETTINGS_LABELS.laterHint}</p>
      </div>

      <div className="card">
        {sectionHeader("authorization")}
        <label>
          <span>{SETTINGS_LABELS.cookieSource}</span>
          <select
            aria-label={SETTINGS_LABELS.cookieSource}
            value={draft.cookie_mode ?? "chrome"}
            onChange={(e) => changeCookieMode(e.target.value as CookieMode)}
          >
            <option value="chrome">{SETTINGS_LABELS.cookieChrome}</option>
            <option value="none">{SETTINGS_LABELS.cookieNone}</option>
            <option value="file">{SETTINGS_LABELS.cookieFileOption}</option>
          </select>
        </label>
        {draft.cookie_mode === "file" && (
          <label>
            <span>{SETTINGS_LABELS.cookiesFile}</span>
            <input
              value={draft.cookie_file ?? ""}
              onChange={(e) => change({ cookie_file: e.target.value })}
            />
            <button aria-label="Browse cookies" onClick={browseCookies}>
              {SETTINGS_LABELS.browse}
            </button>
          </label>
        )}
        <p className="hint">{SETTINGS_LABELS.cookieHint}</p>
      </div>

      <div className="card">
        {sectionHeader("network")}
        <p className="hint">{SETTINGS_LABELS.laterHint}</p>
      </div>

      <div className="card">
        {sectionHeader("interface")}
        <label>
          <span>{SETTINGS_LABELS.theme}</span>
          <select
            aria-label={SETTINGS_LABELS.theme}
            value={draft.theme ?? "system"}
            onChange={(e) => changeTheme(e.target.value as Theme)}
          >
            <option value="system">{SETTINGS_LABELS.themeSystem}</option>
            <option value="light">{SETTINGS_LABELS.themeLight}</option>
            <option value="dark">{SETTINGS_LABELS.themeDark}</option>
          </select>
        </label>
      </div>

      <div className="card">
        {sectionHeader("engine")}
        <label>
          <span>{SETTINGS_LABELS.engine}</span>
          <input
            value={draft.engine_path ?? ""}
            placeholder={SETTINGS_LABELS.enginePlaceholder}
            onChange={(e) => change({ engine_path: e.target.value })}
          />
          <button aria-label="Browse engine" onClick={browseEngine}>
            {SETTINGS_LABELS.browse}
          </button>
          <button
            aria-label="Clear engine"
            onClick={() => change({ engine_path: null })}
          >
            {SETTINGS_LABELS.engineClear}
          </button>
        </label>
        <section data-testid="engine-info" className="engine-row">
          <span>
            Engine: {engine?.version ?? "unknown"} ({engine?.origin ?? "?"})
          </span>
          <button onClick={updateEngine} disabled={updateBusy}>
            {updateBusy ? SETTINGS_LABELS.updatingEngine : SETTINGS_LABELS.updateEngine}
          </button>
        </section>
        {updateError && (
          <p className="error-line" role="alert">
            Engine update failed: {updateError}
          </p>
        )}
      </div>

      <div className="card">
        {sectionHeader("advanced")}
        <p className="hint">{SETTINGS_LABELS.laterHint}</p>
      </div>

      {saveError && (
        <div className="settings-actions">
          <p className="error-line" role="alert">
            Save failed: {saveError}
          </p>
        </div>
      )}
    </div>
  );
}
