import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  AUDIO_QUALITY_PRESETS,
  PRESET_DEFAULT_RESOLUTION,
  TEMPLATE_TOKENS,
  renderTemplateExample,
  unknownTemplateTokens,
  type Theme,
} from "../strings";
import { getStrings, useStrings, type Language } from "../i18n";

type CookieMode = "default" | "browser" | "file" | "none";
type PlatformId = "youtube" | "instagram" | "vk" | "rutube" | "other";
type SectionId = "downloads" | "output" | "authorization" | "network" | "interface" | "engine" | "advanced";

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
  audio_bitrate: string;
  custom_container: string;
  custom_video_codec: string;
  custom_audio_codec: string;
  custom_fps_cap: number;
  custom_sdr_only: boolean;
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
  language: Language;
  clipboard_watcher: boolean;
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
  schema_version: 3,
  save_path: null,
  filename_template: "{title}",
  subfolders: true,
  preset: "video-mp4",
  resolution: 1080,
  audio_bitrate: "auto",
  custom_container: "mkv",
  custom_video_codec: "",
  custom_audio_codec: "",
  custom_fps_cap: 0,
  custom_sdr_only: true,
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
    other: { mode: "none", path: null },
  },
  cookie_file: null,
  cookie_mode: "none",
  engine_path: null,
  language: "system",
  clipboard_watcher: false,
};

// The keys each section owns; "Reset to defaults" restores exactly these
// (S-2). Sections render only what works today; later PRs add the controls.
const SECTION_DEFAULTS: Record<SectionId, Partial<Settings>> = {
  downloads: { save_path: null, filename_template: FALLBACK.filename_template, subfolders: true },
  output: {
    preset: FALLBACK.preset,
    resolution: FALLBACK.resolution,
    audio_bitrate: FALLBACK.audio_bitrate,
    custom_container: FALLBACK.custom_container,
    custom_video_codec: FALLBACK.custom_video_codec,
    custom_audio_codec: FALLBACK.custom_audio_codec,
    custom_fps_cap: FALLBACK.custom_fps_cap,
    custom_sdr_only: FALLBACK.custom_sdr_only,
  },
  authorization: { auth: FALLBACK.auth, cookie_mode: null, cookie_file: null },
  network: { proxy: "", proxy_overrides: FALLBACK.proxy_overrides },
  interface: { theme: "system", language: "system", clipboard_watcher: false },
  engine: { engine_path: null },
  advanced: { keep_partial: false },
};

// Backend refusal keys (A-5/X-2) → prose; anything else is shown as-is.
function describeSaveError(error: string): string {
  const { AUTH_LABELS, COOKIE_REASONS, NETWORK_LABELS, PROXY_REASONS } = getStrings();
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

const TOGGLE_KEYS = {
  metadata: "embed_metadata",
  chapters: "embed_chapters",
  cover: "embed_cover",
} as const;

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
    // legacy cookie_mode: absent means no cookies (#52); a stored cookie
    // file means file mode
    cookie_mode:
      s.cookie_mode === "file" || s.cookie_mode === "none"
        ? s.cookie_mode
        : s.cookie_file
          ? "file"
          : "none",
  };
}

export default function SettingsTab({
  active,
  onThemeChanged,
  onLanguageChanged,
  onClipboardWatcherChanged,
}: {
  active: boolean;
  onThemeChanged: (theme: Theme) => void;
  onLanguageChanged?: (language: Language) => void;
  onClipboardWatcherChanged?: (enabled: boolean) => void;
}) {
  const {
    AUTH_LABELS,
    AUDIO_CODEC_OPTIONS,
    CONTAINER_OPTIONS,
    COOKIE_REASONS,
    ENGINE_HINTS,
    ENGINE_UPDATE_ERRORS,
    FPS_CAP_OPTIONS,
    NETWORK_LABELS,
    OUTPUT_LABELS,
    PLATFORM_NAMES,
    PRESET_OPTIONS,
    RESOLUTION_OPTIONS,
    SECTIONS,
    SETTINGS_LABELS,
    TEMPLATE_LABELS,
    TEMPLATE_PRESETS,
    UPDATE,
    VIDEO_CODEC_OPTIONS,
  } = useStrings();
  const TOGGLE_LABELS = {
    metadata: OUTPUT_LABELS.embedMetadata,
    chapters: OUTPUT_LABELS.embedChapters,
    cover: OUTPUT_LABELS.embedCover,
  } as const;
  const [draft, setDraft] = useState<Settings>(FALLBACK);
  const [updateStatus, setUpdateStatus] = useState<
    | { kind: "idle" }
    | { kind: "checking" }
    | { kind: "done"; current: string; latest: string; updateAvailable: boolean; url: string }
    | { kind: "error" }
  >({ kind: "idle" });
  const [engine, setEngine] = useState<EngineInfo | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [updateBusy, setUpdateBusy] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [authStatus, setAuthStatus] = useState<PlatformAuthStatus[]>([]);
  const [proxyTest, setProxyTest] = useState<ProxyTestResult | null>(null);
  const [proxyTesting, setProxyTesting] = useState(false);
  // F-6: per-toggle disable reasons from the backend's toggle_support
  // (which output cannot honour which toggle, and why)
  const [disableReasons, setDisableReasons] = useState<Record<string, string>>({});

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

  // F-6: which toggles the remembered output cannot honour. The draft is
  // persisted on every change (S-2), so the remembered settings the
  // backend resolves are exactly this draft.
  const refetchToggleSupport = (preset: string) => {
    const mode = AUDIO_QUALITY_PRESETS.includes(preset) ? "audio" : "video";
    invoke<Array<{ toggle: string; reason: string }>>("toggle_support", { mode })
      .then((rows) => {
        const next: Record<string, string> = {};
        for (const row of Array.isArray(rows) ? rows : []) {
          next[row.toggle] = row.reason;
        }
        setDisableReasons(next);
      })
      .catch(() => setDisableReasons({})); // dev/no-backend: all enabled
  };

  // the toggles depend on the preset and its cap, nothing else
  useEffect(() => {
    if (active) {
      refetchToggleSupport(draft.preset);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [active, draft.preset, draft.resolution]);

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
      // #80/#81: the backend tags updater failures with an `error` key;
      // map it to the localized sentence, falling back to its message/raw
      const err = (e ?? {}) as { error?: unknown; message?: unknown };
      const key = typeof err.error === "string" ? err.error : "";
      setUpdateError(
        ENGINE_UPDATE_ERRORS[key] ??
          (typeof err.message === "string" ? err.message : String(e)),
      );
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

  const checkForUpdates = async () => {
    if (updateStatus.kind === "checking") return;
    setUpdateStatus({ kind: "checking" });
    try {
      const res = await invoke<{
        current: string;
        latest: string;
        updateAvailable: boolean;
        url: string;
      }>("check_for_update");
      setUpdateStatus({ kind: "done", ...res });
    } catch {
      setUpdateStatus({ kind: "error" });
    }
  };

  const openUpdatePage = () => {
    if (updateStatus.kind === "done") {
      invoke("open_link", { url: updateStatus.url }).catch(() => {});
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
    const name = PLATFORM_NAMES[platform] ?? status?.displayName ?? platform;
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
          <button aria-label={ENGINE_HINTS.browseSavePath} onClick={browseFolder}>
            {SETTINGS_LABELS.browse}
          </button>
        </label>
        <label>
          <span>{TEMPLATE_LABELS.template}</span>
          <input
            value={draft.filename_template}
            aria-label={TEMPLATE_LABELS.template}
            spellCheck={false}
            onChange={(e) => change({ filename_template: e.target.value })}
          />
        </label>
        <div className="choice-row" role="group" aria-label={TEMPLATE_LABELS.quickChoices}>
          {TEMPLATE_PRESETS.map((t) => (
            <button
              key={t.id}
              className={draft.filename_template === t.template ? "pill active" : "pill"}
              aria-pressed={draft.filename_template === t.template}
              onClick={() => change({ filename_template: t.template })}
            >
              {t.label}
            </button>
          ))}
        </div>
        {unknownTemplateTokens(draft.filename_template).length > 0 ? (
          <p className="error-line" role="alert" data-testid="template-error">
            {TEMPLATE_LABELS.invalidToken(TEMPLATE_TOKENS.join(", "))}
          </p>
        ) : (
          <p className="hint tpl-example" data-testid="template-example">
            {TEMPLATE_LABELS.example(renderTemplateExample(draft.filename_template))}
          </p>
        )}
        <label className="check-row">
          <input
            type="checkbox"
            aria-label={TEMPLATE_LABELS.subfolders}
            checked={draft.subfolders}
            onChange={(e) => change({ subfolders: e.target.checked })}
          />
          <span>{TEMPLATE_LABELS.subfolders}</span>
        </label>
      </div>

      <div className="card">
        {sectionHeader("output")}
        <label>
          <span>{OUTPUT_LABELS.preset}</span>
          <select
            aria-label={OUTPUT_LABELS.preset}
            value={draft.preset}
            onChange={(e) => {
              const preset = e.target.value;
              const res: number | undefined = PRESET_DEFAULT_RESOLUTION[preset];
              change(res === undefined ? { preset } : { preset, resolution: res });
            }}
          >
            {PRESET_OPTIONS.map((p) => (
              <option key={p.id} value={p.id}>
                {p.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>{OUTPUT_LABELS.resolution}</span>
          <select
            aria-label={OUTPUT_LABELS.resolution}
            value={draft.resolution}
            onChange={(e) => change({ resolution: Number(e.target.value) })}
          >
            {RESOLUTION_OPTIONS.map((r) => (
              <option key={r.value} value={r.value}>
                {r.label}
              </option>
            ))}
          </select>
        </label>
        {AUDIO_QUALITY_PRESETS.includes(draft.preset) && (
          <label>
            <span>{OUTPUT_LABELS.audioQuality}</span>
            <select
              aria-label={OUTPUT_LABELS.audioQuality}
              value={draft.audio_bitrate}
              onChange={(e) => change({ audio_bitrate: e.target.value })}
            >
              <option value="auto">{OUTPUT_LABELS.audioAuto}</option>
              <option value="128">{OUTPUT_LABELS.audioKbps(128)}</option>
              <option value="192">{OUTPUT_LABELS.audioKbps(192)}</option>
              <option value="320">{OUTPUT_LABELS.audioKbps(320)}</option>
            </select>
          </label>
        )}
        <fieldset className="toggle-group">
          {(["metadata", "chapters", "cover"] as const).map((id) => {
            const label = TOGGLE_LABELS[id];
            const key = TOGGLE_KEYS[id];
            const reason = disableReasons[id];
            return (
              <label className="check-row" key={id}>
                <input
                  type="checkbox"
                  aria-label={label}
                  disabled={!!reason}
                  checked={draft[key]}
                  onChange={(e) => {
                    const patch: Partial<Settings> = {};
                    patch[key] = e.target.checked;
                    change(patch);
                  }}
                />
                <span>{reason ? `${label} — ${reason}` : label}</span>
              </label>
            );
          })}
        </fieldset>
        <p className="hint">{OUTPUT_LABELS.customHint}</p>
        <label>
          <span>{OUTPUT_LABELS.container}</span>
          <select
            aria-label={OUTPUT_LABELS.container}
            value={draft.custom_container}
            onChange={(e) => change({ custom_container: e.target.value })}
          >
            {CONTAINER_OPTIONS.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>{OUTPUT_LABELS.videoCodec}</span>
          <select
            aria-label={OUTPUT_LABELS.videoCodec}
            value={draft.custom_video_codec}
            onChange={(e) => change({ custom_video_codec: e.target.value })}
          >
            {VIDEO_CODEC_OPTIONS.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>{OUTPUT_LABELS.audioCodec}</span>
          <select
            aria-label={OUTPUT_LABELS.audioCodec}
            value={draft.custom_audio_codec}
            onChange={(e) => change({ custom_audio_codec: e.target.value })}
          >
            {AUDIO_CODEC_OPTIONS.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>{OUTPUT_LABELS.fpsCap}</span>
          <select
            aria-label={OUTPUT_LABELS.fpsCap}
            value={draft.custom_fps_cap}
            onChange={(e) => change({ custom_fps_cap: Number(e.target.value) })}
          >
            {FPS_CAP_OPTIONS.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </label>
        <label className="check-row">
          <input
            type="checkbox"
            aria-label={OUTPUT_LABELS.sdrOnly}
            checked={draft.custom_sdr_only}
            onChange={(e) => change({ custom_sdr_only: e.target.checked })}
          />
          <span>{OUTPUT_LABELS.sdrOnly}</span>
        </label>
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
            PLATFORM_NAMES[p] ??
            authStatus.find((s) => s.platform === p)?.displayName ??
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
        <label>
          <span>{SETTINGS_LABELS.language}</span>
          <select
            aria-label={SETTINGS_LABELS.language}
            value={draft.language}
            onChange={(e) => {
              const language = e.target.value as Language;
              change({ language });
              onLanguageChanged?.(language);
            }}
          >
            <option value="system">{SETTINGS_LABELS.languageSystem}</option>
            <option value="english">{SETTINGS_LABELS.languageEnglish}</option>
            <option value="russian">{SETTINGS_LABELS.languageRussian}</option>
          </select>
        </label>
        <label className="check-row">
          <input
            type="checkbox"
            aria-label={SETTINGS_LABELS.clipboardWatcher}
            checked={draft.clipboard_watcher}
            onChange={(e) => {
              const enabled = e.target.checked;
              change({ clipboard_watcher: enabled });
              onClipboardWatcherChanged?.(enabled);
            }}
          />
          <span>{SETTINGS_LABELS.clipboardWatcher}</span>
        </label>
        <p className="hint">{SETTINGS_LABELS.clipboardWatcherHint}</p>
        <section className="update-row" data-testid="update-check">
          <span>{UPDATE.heading}</span>
          <button onClick={checkForUpdates} disabled={updateStatus.kind === "checking"}>
            {updateStatus.kind === "checking" ? UPDATE.checking : UPDATE.check}
          </button>
          {updateStatus.kind === "done" && (
            <p className="hint" role="status" data-testid="update-result">
              {updateStatus.updateAvailable
                ? UPDATE.available(updateStatus.latest.replace(/^v/, ""))
                : UPDATE.upToDate(updateStatus.current.replace(/^v/, ""))}
              {updateStatus.updateAvailable && (
                <>
                  {" "}
                  <button onClick={openUpdatePage}>{UPDATE.open}</button>
                </>
              )}
            </p>
          )}
          {updateStatus.kind === "error" && (
            <p className="error-line" role="alert" data-testid="update-error">
              {UPDATE.failed}
            </p>
          )}
        </section>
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
          <button aria-label={ENGINE_HINTS.browseEngine} onClick={browseEngine}>
            {SETTINGS_LABELS.browse}
          </button>
          <button
            aria-label={ENGINE_HINTS.clearEngine}
            onClick={() => change({ engine_path: null })}
          >
            {SETTINGS_LABELS.engineClear}
          </button>
        </label>
        <section data-testid="engine-info" className="engine-row">
          <span>
            {ENGINE_HINTS.engineLabel} {engine?.version ?? "unknown"} ({engine?.origin ?? "?"})
          </span>
          <button onClick={updateEngine} disabled={updateBusy}>
            {updateBusy ? SETTINGS_LABELS.updatingEngine : SETTINGS_LABELS.updateEngine}
          </button>
        </section>
        {updateError && (
          <p className="error-line" role="alert">
            {ENGINE_HINTS.updateFailed(updateError)}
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
            {ENGINE_HINTS.saveFailed(saveError)}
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
