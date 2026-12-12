import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  AUTH_LABELS,
  COOKIE_REASONS,
  NETWORK_LABELS,
  PLATFORM_NAMES,
  PROXY_REASONS,
  SECTIONS,
  SETTINGS_LABELS,
  type Theme,
} from "../strings";

type CookieMode = "default" | "browser" | "file" | "none";
type PlatformId = "youtube" | "instagram" | "vk" | "rutube" | "other";
type SectionId = keyof typeof SECTIONS;

// Schema v2 key set; the source of truth for names and defaults is the
// backend (src-tauri/src/settings.rs, asserted by s3_defaults_table).
interface CookieSource {
  mode: CookieMode;
  path: string | null;
}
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
  proxy_overrides: Record<PlatformId, string>;
  theme: Theme | null;
  auth: Record<PlatformId, CookieSource>;
  cookie_file: string | null;
  cookie_mode: CookieMode | null;
  engine_path: string | null;
}

// A-9: the locally-computed status chip per platform (no network probing
// on the frontend side; the backend only reads the cookie file).
interface PlatformAuthStatus {
  platform: PlatformId;
  displayName: string;
  guideAnchor: string;
  loginExpected: boolean;
  chip: string;
  resolved: string;
  reason: string | null;
  warnings: string[];
}

interface ProxyTestResult {
  ok: boolean;
  ms: number;
  class: string;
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
  proxy_overrides: { youtube: "", instagram: "", vk: "", rutube: "", other: "" },
  theme: "system",
  auth: {
    youtube: { mode: "default", path: null },
    instagram: { mode: "default", path: null },
    vk: { mode: "default", path: null },
    rutube: { mode: "default", path: null },
    other: { mode: "browser", path: null },
  },
  cookie_file: null,
  cookie_mode: "browser",
  engine_path: null,
};

// The keys each section owns; "Reset to defaults" restores exactly these
// (S-2). Sections render only what works today; later PRs add the controls.
const SECTION_DEFAULTS: Record<SectionId, Partial<Settings>> = {
  downloads: { save_path: null, filename_template: FALLBACK.filename_template, subfolders: true },
  output: { preset: FALLBACK.preset, resolution: FALLBACK.resolution },
  authorization: { auth: FALLBACK.auth, cookie_mode: null, cookie_file: null },
  network: { proxy: "", proxy_overrides: FALLBACK.proxy_overrides },
  interface: { theme: "system" },
  engine: { engine_path: null },
  advanced: { keep_partial: false },
};

// Backend refusal keys (A-5/X-2) → prose; anything else is shown as-is.
function describeSaveError(error: string): string {
  const key = error.trim();
  if (COOKIE_REASONS[key]) {
    return `${AUTH_LABELS.chipFileBad(COOKIE_REASONS[key])}`;
  }
  if (PROXY_REASONS[key]) {
    return NETWORK_LABELS.invalid(PROXY_REASONS[key]);
  }
  return error;
}

interface EngineInfo {
  version: string | null;
  origin: string;
}

// Render-time normalization: real defaults live in the backend, this fills
// the dev/no-backend gaps and keeps legacy cookie fields coherent.
function normalize(s: Partial<Settings>): Settings {
  return {
    ...FALLBACK,
    ...s,
    proxy_overrides: { ...FALLBACK.proxy_overrides, ...(s.proxy_overrides ?? {}) },
    auth: {
      youtube: s.auth?.youtube ?? FALLBACK.auth.youtube,
      instagram: s.auth?.instagram ?? FALLBACK.auth.instagram,
      vk: s.auth?.vk ?? FALLBACK.auth.vk,
      rutube: s.auth?.rutube ?? FALLBACK.auth.rutube,
      other: s.auth?.other ?? FALLBACK.auth.other,
    },
    // legacy cookie_mode: "chrome"/absent behaves as browser; a stored
    // cookie file means file mode
    cookie_mode:
      s.cookie_mode === "file" || s.cookie_mode === "none"
        ? s.cookie_mode
        : s.cookie_file
          ? "file"
          : "browser",
  };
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
  const [authStatus, setAuthStatus] = useState<PlatformAuthStatus[]>([]);
  const [proxyTest, setProxyTest] = useState<ProxyTestResult | null>(null);
  const [proxyTesting, setProxyTesting] = useState(false);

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
    refetchAuthStatus();
  }, [active]);

  // A-9: chips are recomputed locally after every persisted change.
  const refetchAuthStatus = () => {
    invoke<PlatformAuthStatus[]>("auth_status")
      .then((rows) => setAuthStatus(Array.isArray(rows) ? rows : []))
      .catch(() => setAuthStatus([]));
  };

  // S-2: changes apply immediately — every edit persists at once
  const apply = (next: Settings) => {
    setDraft(next);
    setSaveError(null);
    invoke("set_settings", { settings: next })
      .then(() => refetchAuthStatus())
      .catch((e) => setSaveError(describeSaveError(String(e))));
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

  const changeAuth = (platform: PlatformId, patch: Partial<CookieSource>) => {
    change({ auth: { ...draft.auth, [platform]: { ...draft.auth[platform], ...patch } } });
  };

  // A-5: the file is validated by the backend on save; an invalid file is
  // refused with the reason (surfaced via saveError).
  const browseCookies = async (platform: PlatformId) => {
    const picked = await open({
      multiple: false,
      filters: [{ name: "cookies", extensions: ["txt"] }],
    });
    if (typeof picked === "string") {
      changeAuth(platform, { mode: "file", path: picked });
    }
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

  // X-4: the bounded connectivity probe (10 s, any HTTP status counts).
  const testProxy = async () => {
    if (proxyTesting) {
      return;
    }
    setProxyTesting(true);
    setProxyTest(null);
    try {
      setProxyTest(await invoke<ProxyTestResult>("test_proxy"));
    } catch (e) {
      setProxyTest({ ok: false, ms: 0, class: String(e) });
    } finally {
      setProxyTesting(false);
    }
  };

  const chipFor = (status: PlatformAuthStatus | undefined, mode: CookieMode): string => {
    if (!status) {
      // no backend double: derive a coarse chip from the stored mode alone
      switch (mode) {
        case "browser":
          return AUTH_LABELS.chipBrowser("Chrome");
        case "file":
          return AUTH_LABELS.chipFileOk;
        default:
          return AUTH_LABELS.chipNoLogin;
      }
    }
    switch (status.chip) {
      case "browser":
        return AUTH_LABELS.chipBrowser("Chrome");
      case "file_ok":
        return AUTH_LABELS.chipFileOk;
      case "file_bad":
        return AUTH_LABELS.chipFileBad(COOKIE_REASONS[status.reason ?? ""] ?? status.reason ?? "?");
      case "login_expected":
        return AUTH_LABELS.chipLoginExpected(status.displayName);
      default:
        return AUTH_LABELS.chipNoLogin;
    }
  };

  const warnFor = (key: string): string =>
    key === "wrong_file" ? AUTH_LABELS.warnWrongFile : AUTH_LABELS.warnExpired;

  const proxyTestLine = (): string => {
    if (!proxyTest) {
      return "";
    }
    if (proxyTest.ok) {
      return draft.proxy.trim()
        ? NETWORK_LABELS.works(proxyTest.ms)
        : NETWORK_LABELS.directWorks(proxyTest.ms);
    }
    return proxyTest.class === "proxy_error"
      ? NETWORK_LABELS.checkProxy
      : NETWORK_LABELS.networkProblem;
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

  const sourceOptions = (platform: PlatformId) => {
    const common = [
      <option key="browser" value="browser">{AUTH_LABELS.sourceBrowser}</option>,
      <option key="file" value="file">{AUTH_LABELS.sourceFile}</option>,
      <option key="none" value="none">{AUTH_LABELS.sourceNone}</option>,
    ];
    return platform === "other"
      ? common
      : [<option key="default" value="default">{AUTH_LABELS.sourceDefault}</option>, ...common];
  };

  const authRow = (platform: PlatformId) => {
    const status = authStatus.find((s) => s.platform === platform);
    const name = status?.displayName ?? PLATFORM_NAMES[platform] ?? platform;
    const source = draft.auth[platform];
    return (
      <section key={platform} className="auth-row" data-platform={platform}>
        <div className="auth-row-head">
          <span className="auth-platform">{name}</span>
          <span className="auth-chip" data-testid={`chip-${platform}`}>
            {chipFor(status, source.mode)}
          </span>
        </div>
        <label>
          <span>{AUTH_LABELS.source}</span>
          <select
            aria-label={`${AUTH_LABELS.source} — ${name}`}
            value={source.mode}
            onChange={(e) => changeAuth(platform, { mode: e.target.value as CookieMode })}
          >
            {sourceOptions(platform)}
          </select>
        </label>
        {source.mode === "file" && (
          <label>
            <span>{AUTH_LABELS.cookiesFile}</span>
            <input
              value={source.path ?? ""}
              aria-label={`${AUTH_LABELS.cookiesFile} — ${name}`}
              onChange={(e) => changeAuth(platform, { path: e.target.value })}
            />
            <button
              aria-label={`Browse cookies — ${name}`}
              onClick={() => browseCookies(platform)}
            >
              {SETTINGS_LABELS.browse}
            </button>
          </label>
        )}
        {(status?.warnings ?? []).map((w) => (
          <p key={w} className="hint warn-line">{warnFor(w)}</p>
        ))}
        <button
          className="link-button"
          aria-label={`${AUTH_LABELS.howTo} (${name})`}
          onClick={() =>
            invoke("open_guide", { platform }).catch(() => {})
          }
        >
          {AUTH_LABELS.howTo}
        </button>
      </section>
    );
  };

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
        {(["youtube", "instagram", "vk", "rutube", "other"] as PlatformId[]).map(authRow)}
        <p className="hint">{AUTH_LABELS.hint}</p>
      </div>

      <div className="card">
        {sectionHeader("network")}
        <label>
          <span>{NETWORK_LABELS.proxy}</span>
          <input
            value={draft.proxy}
            aria-label={NETWORK_LABELS.proxy}
            placeholder={NETWORK_LABELS.proxyPlaceholder}
            onChange={(e) => change({ proxy: e.target.value })}
          />
        </label>
        {draft.proxy.includes("@") && (
          <p className="hint" data-testid="proxy-masked">
            {NETWORK_LABELS.masked(maskProxy(draft.proxy))}
          </p>
        )}
        {(["youtube", "instagram", "vk", "rutube", "other"] as PlatformId[]).map((p) => {
          const name =
            authStatus.find((s) => s.platform === p)?.displayName ??
            PLATFORM_NAMES[p] ??
            p;
          return (
            <label key={p}>
              <span>{NETWORK_LABELS.override(name)}</span>
              <input
                value={draft.proxy_overrides[p]}
                aria-label={NETWORK_LABELS.override(name)}
                placeholder={NETWORK_LABELS.overridePlaceholder}
                onChange={(e) =>
                  change({ proxy_overrides: { ...draft.proxy_overrides, [p]: e.target.value } })
                }
              />
            </label>
          );
        })}
        <button onClick={testProxy} disabled={proxyTesting}>
          {proxyTesting ? NETWORK_LABELS.testing : NETWORK_LABELS.testConnection}
        </button>
        {proxyTest && (
          <p className="hint" role="status" data-testid="proxy-test-result">
            {proxyTestLine()}
          </p>
        )}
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

// X-5: credentials are masked everywhere the app shows the address. The
// real value lives only in the input the user is typing into and in the
// settings file; this mirrors the Rust `proxy::mask`.
export function maskProxy(addr: string): string {
  const trimmed = addr.trim();
  const schemeSplit = trimmed.indexOf("://");
  if (schemeSplit < 0) {
    return trimmed;
  }
  const scheme = trimmed.slice(0, schemeSplit);
  const rest = trimmed.slice(schemeSplit + 3);
  const at = rest.lastIndexOf("@");
  if (at < 0) {
    return trimmed;
  }
  const user = rest.slice(0, at).split(":")[0];
  return `${scheme}://${user}:•••@${rest.slice(at + 1)}`;
}
