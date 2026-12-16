import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import ConfirmDialog from "./components/ConfirmDialog";
import DownloadTab from "./components/DownloadTab";
import HistoryTab from "./components/HistoryTab";
import SettingsTab from "./components/SettingsTab";
import {
  BRAND_NAME,
  FOOTER,
  QUEUE,
  SHELL,
  TAGLINE,
  THEME_ORDER,
  migrationBanner,
  SETTINGS_NOTICE,
  type Theme,
} from "./strings";

type Tab = "download" | "history" | "settings";

interface ComponentHealth {
  name: string;
  ok: boolean;
  detail: string;
}

interface HealthReport {
  ok: boolean;
  components: ComponentHealth[];
}

interface MigrationStatus {
  imported: boolean;
  downloads: number;
}

// v2 settings carry the theme (S-3); `null` means "unset" and behaves as
// system. There is no carry-over from a 0.0.x install: its choice lived in
// the old app's webview storage (under the old identifier), which this app
// never reads.
interface SettingsShape {
  theme: Theme | null;
  [key: string]: unknown;
}

// #50: vector icons fill the button evenly on every OS — emoji glyphs
// brought their own padding/baseline and sat in the corner.
function ThemeIcon({ theme }: { theme: Theme }) {
  if (theme === "system") {
    return (
      <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
        <circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" strokeWidth="2" />
        <path d="M12 3a9 9 0 0 0 0 18z" fill="currentColor" />
      </svg>
    );
  }
  if (theme === "dark") {
    return (
      <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
        <circle cx="12" cy="12" r="4" />
        <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
      </svg>
    );
  }
  return (
    <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
      <path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" />
    </svg>
  );
}

const TABS: Array<{ id: Tab; icon: string; label: string }> = [
  { id: "download", icon: "⬇", label: "Download" },
  { id: "history", icon: "≡", label: "History" },
  { id: "settings", icon: "⚙", label: "Settings" },
];

// The pre-paint display cache (index.html cannot read the settings file).
// Not a settings source and not a carry-over: the last theme this app
// itself persisted, read only until settings load.
function cachedTheme(): Theme | null {
  if (typeof window === "undefined") return null;
  const value = window.localStorage.getItem("winch-theme");
  return value === "light" || value === "dark" || value === "system"
    ? value
    : null;
}

function prefersLight(): boolean {
  return (
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-color-scheme: light)").matches
  );
}

function resolveTheme(theme: Theme): "light" | "dark" {
  if (theme === "system") return prefersLight() ? "light" : "dark";
  return theme;
}

export default function App() {
  const [tab, setTab] = useState<Tab>("download");
  // settings are the only theme source; start from the pre-paint cache
  // until they load, "system" follows the OS
  const [theme, setTheme] = useState<Theme>(() => cachedTheme() ?? "system");
  const [health, setHealth] = useState<HealthReport | null>(null);
  const [migration, setMigration] = useState<MigrationStatus | null>(null);
  const [settingsNotice, setSettingsNotice] = useState<string | null>(null);
  // Q-10: unfinished-job count the quit guard reported on a close attempt
  const [quitAsk, setQuitAsk] = useState<number | null>(null);

  const checkHealth = useCallback(() => {
    invoke<HealthReport>("health_check")
      .then(setHealth)
      .catch(() => setHealth(null)); // dev/no-backend: don't brick the UI
  }, []);

  useEffect(() => {
    checkHealth();
    // one-time notice about data imported from a 0.0.x install (backend runs
    // the migration once at startup; this only asks whether it happened)
    invoke<MigrationStatus>("migration_status")
      .then((status) => {
        if (status.imported) setMigration(status);
      })
      .catch(() => {}); // dev/no-backend: nothing to show
    // theme comes from settings only; a file without one stays on the
    // pre-paint cache (or system) — nothing is carried over
    invoke<{ settings: SettingsShape; notice: string | null }>("get_settings")
      .then(({ settings, notice }) => {
        if (notice) setSettingsNotice(SETTINGS_NOTICE);
        if (settings.theme !== null) setTheme(settings.theme);
      })
      .catch(() => {}); // dev/no-backend: stay on the cache/system theme
  }, [checkHealth]);

  // Q-10: closing the window with unfinished jobs asks here instead. The
  // guard is enabled once at startup; `confirm_quit` really exits.
  useEffect(() => {
    invoke("set_quit_guard", { enabled: true }).catch(() => {}); // dev/no-backend
    let unlisten: (() => void) | undefined;
    listen<{ type: string; unfinished?: number }>("download-event", (e) => {
      if (e.payload?.type === "quitRequested") {
        setQuitAsk(e.payload.unfinished ?? 0);
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, []);

  // U-6: Ctrl/Cmd+1/2/3 switch tabs from anywhere in the window
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey)) {
        return;
      }
      const tabs = ["download", "history", "settings"] as const;
      const i = ["1", "2", "3"].indexOf(e.key);
      if (i !== -1) {
        e.preventDefault();
        setTab(tabs[i]);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const blocked = health !== null && !health.ok;
  const missing = health?.components.filter((c) => !c.ok) ?? [];

  // apply the resolved color scheme on the <html> element; follow the OS
  // while "system" is selected; mirror to localStorage for the pre-paint
  // script (it cannot read the settings file)
  useEffect(() => {
    const apply = () => {
      document.documentElement.dataset.theme = resolveTheme(theme);
    };
    apply();
    window.localStorage.setItem("winch-theme", theme);
    if (
      theme === "system" &&
      typeof window.matchMedia === "function"
    ) {
      const media = window.matchMedia("(prefers-color-scheme: light)");
      media.addEventListener?.("change", apply);
      return () => media.removeEventListener?.("change", apply);
    }
  }, [theme]);

  // system → light → dark → system
  const cycleTheme = () => {
    const next = THEME_ORDER[(THEME_ORDER.indexOf(theme) + 1) % THEME_ORDER.length];
    setTheme(next);
    // the toggle must persist too; PR 6's settings screen uses set_settings
    invoke<{ settings: SettingsShape }>("get_settings")
      .then((s) =>
        invoke("set_settings", { settings: { ...s.settings, theme: next } })
      )
      .catch(() => {}); // dev/no-backend: keep the visual change anyway
  };

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <span className="brand-mark" aria-hidden>
            w
          </span>
          <div className="brand-text">
            <span className="brand-name">{BRAND_NAME}</span>
            <span className="brand-tagline">{TAGLINE}</span>
          </div>
        </div>

        <button
          className="theme-toggle"
          aria-label={`Color theme: ${theme}`}
          title={`Color theme: ${theme}`}
          onClick={cycleTheme}
        >
          <ThemeIcon theme={theme} />
        </button>
      </header>

      <nav className="tabs" role="tablist" aria-label={SHELL.sections}>
        {TABS.map((t) => (
          <button
            key={t.id}
            role="tab"
            aria-selected={tab === t.id}
            className={tab === t.id ? "active" : ""}
            onClick={() => setTab(t.id)}
          >
            <span aria-hidden>{t.icon}</span> {t.label}
          </button>
        ))}
      </nav>

      {migration && (
        <section className="card preflight-card" role="status" data-testid="migration">
          <p>{migrationBanner(migration.downloads)}</p>
          <div className="settings-actions">
            <button onClick={() => setMigration(null)}>{SHELL.dismiss}</button>
          </div>
        </section>
      )}

      {settingsNotice && (
        <section className="card preflight-card" role="status" data-testid="settings-notice">
          <p>{settingsNotice}</p>
          <div className="settings-actions">
            <button onClick={() => setSettingsNotice(null)}>{SHELL.dismiss}</button>
          </div>
        </section>
      )}

      {blocked && (
        <section className="card preflight-card" role="alert" data-testid="preflight">
          <h2>{SHELL.missingTitle}</h2>
          <ul className="preflight-list">
            {missing.map((c) => (
              <li key={c.name}>
                <strong>{c.name}</strong> — {c.detail}
              </li>
            ))}
          </ul>
          <p className="hint">
            {SHELL.missingHint}{" "}
            <code>scripts/fetch-engine.sh</code>
            {SHELL.missingHintTail}
          </p>
          <div className="settings-actions">
            <button onClick={checkHealth}>{SHELL.recheck}</button>
          </div>
        </section>
      )}

      {/* all tabs stay mounted so in-flight download state survives switching */}
      <main className="content">
        <section className="panel" hidden={tab !== "download"} role="tabpanel">
          <DownloadTab
            blocked={blocked}
            onOpenSettings={() => setTab("settings")}
          />
        </section>
        <section className="panel" hidden={tab !== "history"} role="tabpanel">
          <HistoryTab active={tab === "history"} />
        </section>
        <section className="panel" hidden={tab !== "settings"} role="tabpanel">
          <SettingsTab active={tab === "settings"} onThemeChanged={setTheme} />
        </section>
      </main>

      {quitAsk !== null && (
        <ConfirmDialog
          title={QUEUE.quitDialog.title(quitAsk)}
          confirmLabel={QUEUE.quitDialog.quit}
          cancelLabel={QUEUE.quitDialog.stay}
          onConfirm={() => {
            setQuitAsk(null);
            invoke("confirm_quit").catch(() => {});
          }}
          onCancel={() => setQuitAsk(null)}
        />
      )}

      <footer className="app-footer">
        <span>{FOOTER}</span>
      </footer>
    </div>
  );
}
