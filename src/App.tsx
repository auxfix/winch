import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import AboutDialog from "./components/AboutDialog";
import ConfirmDialog from "./components/ConfirmDialog";
import DownloadTab from "./components/DownloadTab";
import HistoryTab from "./components/HistoryTab";
import SettingsTab from "./components/SettingsTab";
import { linkFromClipboard } from "./clipboard";
import { getStrings, I18nProvider, resolveLocale, type Language } from "./i18n";
import {
  BRAND_NAME,
  FOOTER,
  SETTINGS_NOTICE,
  TAGLINE,
  THEME_ORDER,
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

interface SettingsShape {
  theme: Theme | null;
  language?: Language | null;
  clipboard_watcher?: boolean | null;
  [key: string]: unknown;
}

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

function cachedTheme(): Theme | null {
  if (typeof window === "undefined") return null;
  const value = window.localStorage.getItem("winch-theme");
  return value === "light" || value === "dark" || value === "system" ? value : null;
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

const POLL_MS = 1200;

export default function App() {
  const [tab, setTab] = useState<Tab>("download");
  const [theme, setTheme] = useState<Theme>(() => cachedTheme() ?? "system");
  const [language, setLanguage] = useState<Language>("system");
  const [health, setHealth] = useState<HealthReport | null>(null);
  const [migration, setMigration] = useState<MigrationStatus | null>(null);
  const [settingsNotice, setSettingsNotice] = useState<string | null>(null);
  const [quitAsk, setQuitAsk] = useState<number | null>(null);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [watcherEnabled, setWatcherEnabled] = useState(false);
  const [clipboardOffer, setClipboardOffer] = useState<string | null>(null);
  const [incomingLink, setIncomingLink] = useState<{ url: string; seq: number } | null>(null);
  const lastClipboard = useRef("");
  const linkSeq = useRef(0);
  const focused = useRef(true);

  const locale = resolveLocale(language);
  const S = getStrings(locale);

  const checkHealth = useCallback(() => {
    invoke<HealthReport>("health_check")
      .then(setHealth)
      .catch(() => setHealth(null));
  }, []);

  useEffect(() => {
    checkHealth();
    invoke<MigrationStatus>("migration_status")
      .then((status) => {
        if (status.imported) setMigration(status);
      })
      .catch(() => {});
    invoke<{ settings: SettingsShape; notice: string | null }>("get_settings")
      .then(({ settings, notice }) => {
        if (notice) setSettingsNotice(SETTINGS_NOTICE);
        if (settings.theme !== null) setTheme(settings.theme);
        if (settings.language === "system" || settings.language === "english" || settings.language === "russian") {
          setLanguage(settings.language);
        }
        setWatcherEnabled(!!settings.clipboard_watcher);
      })
      .catch(() => {});
  }, [checkHealth]);

  // #22: keep the document language in sync with the resolved UI locale
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  // Q-10: quit guard + close-request interception
  useEffect(() => {
    invoke("set_quit_guard", { enabled: true }).catch(() => {});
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
      if (!(e.ctrlKey || e.metaKey)) return;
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

  // #10: optional clipboard watcher — polls ONLY while enabled and the window
  // is focused; a copied link offers a prompt, nothing previews or downloads
  // until the user clicks Preview.
  useEffect(() => {
    if (!watcherEnabled) {
      setClipboardOffer(null);
      return;
    }
    const check = () => {
      if (!focused.current) return;
      invoke<string>("read_clipboard_text")
        .then((text) => {
          if (typeof text !== "string") return;
          const trimmed = text.trim();
          if (!trimmed || trimmed === lastClipboard.current) return;
          lastClipboard.current = trimmed;
          const link = linkFromClipboard(trimmed);
          if (link) setClipboardOffer(link);
        })
        .catch(() => {});
    };
    const onFocus = () => {
      focused.current = true;
      check();
    };
    const onBlur = () => {
      focused.current = false;
    };
    window.addEventListener("focus", onFocus);
    window.addEventListener("blur", onBlur);
    check();
    const timer = window.setInterval(check, POLL_MS);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("focus", onFocus);
      window.removeEventListener("blur", onBlur);
    };
  }, [watcherEnabled]);

  const acceptClipboardOffer = () => {
    const link = clipboardOffer;
    setClipboardOffer(null);
    if (!link) return;
    setTab("download");
    setIncomingLink({ url: link, seq: ++linkSeq.current });
  };

  const blocked = health !== null && !health.ok;
  const missing = health?.components.filter((c) => !c.ok) ?? [];

  useEffect(() => {
    const apply = () => {
      document.documentElement.dataset.theme = resolveTheme(theme);
    };
    apply();
    window.localStorage.setItem("winch-theme", theme);
    if (theme === "system" && typeof window.matchMedia === "function") {
      const media = window.matchMedia("(prefers-color-scheme: light)");
      media.addEventListener?.("change", apply);
      return () => media.removeEventListener?.("change", apply);
    }
  }, [theme]);

  const cycleTheme = () => {
    const next = THEME_ORDER[(THEME_ORDER.indexOf(theme) + 1) % THEME_ORDER.length];
    setTheme(next);
    invoke<{ settings: SettingsShape }>("get_settings")
      .then((s) => invoke("set_settings", { settings: { ...s.settings, theme: next } }))
      .catch(() => {});
  };

  return (
    <I18nProvider locale={locale}>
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

          <div className="topbar-actions">
            <button
              className="theme-toggle"
              aria-label={S.ABOUT.open}
              title={S.ABOUT.open}
              data-testid="about-open"
              onClick={() => setAboutOpen(true)}
            >
              <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
                <circle cx="12" cy="12" r="9" />
                <path d="M12 11v5M12 8h.01" />
              </svg>
            </button>
            <button
              className="theme-toggle"
              aria-label={S.COLOR_THEME(theme)}
              title={S.COLOR_THEME(theme)}
              onClick={cycleTheme}
            >
              <ThemeIcon theme={theme} />
            </button>
          </div>
        </header>

        <nav className="tabs" role="tablist" aria-label={S.SHELL.sections}>
          {(["download", "history", "settings"] as const).map((id) => (
            <button
              key={id}
              role="tab"
              aria-selected={tab === id}
              className={tab === id ? "active" : ""}
              onClick={() => setTab(id)}
            >
              <span aria-hidden>{id === "download" ? "⬇" : id === "history" ? "≡" : "⚙"}</span>{" "}
              {S.TABS[id]}
            </button>
          ))}
        </nav>

        {clipboardOffer && (
          <section className="card banner-card clipboard-banner" role="status" data-testid="clipboard-offer">
            <p>{S.CLIPBOARD.offer(clipboardOffer)}</p>
            <div className="prompt-actions">
              <button className="primary" onClick={acceptClipboardOffer}>
                {S.CLIPBOARD.preview}
              </button>
              <button onClick={() => setClipboardOffer(null)}>{S.CLIPBOARD.dismiss}</button>
            </div>
          </section>
        )}

        {migration && (
          <section className="card preflight-card" role="status" data-testid="migration">
            <p>{S.migrationBanner(migration.downloads)}</p>
            <div className="settings-actions">
              <button onClick={() => setMigration(null)}>{S.SHELL.dismiss}</button>
            </div>
          </section>
        )}

        {settingsNotice && (
          <section className="card preflight-card" role="status" data-testid="settings-notice">
            <p>{S.SETTINGS_NOTICE}</p>
            <div className="settings-actions">
              <button onClick={() => setSettingsNotice(null)}>{S.SHELL.dismiss}</button>
            </div>
          </section>
        )}

        {blocked && (
          <section className="card preflight-card" role="alert" data-testid="preflight">
            <h2>{S.SHELL.missingTitle}</h2>
            <ul className="preflight-list">
              {missing.map((c) => (
                <li key={c.name}>
                  <strong>{c.name}</strong> — {c.detail}
                </li>
              ))}
            </ul>
            <p className="hint">
              {S.SHELL.missingHint} <code>scripts/fetch-engine.sh</code>
              {S.SHELL.missingHintTail}
            </p>
            <div className="settings-actions">
              <button onClick={checkHealth}>{S.SHELL.recheck}</button>
            </div>
          </section>
        )}

        <main className="content">
          <section className="panel" hidden={tab !== "download"} role="tabpanel">
            <DownloadTab
              blocked={blocked}
              incomingLink={incomingLink}
              onOpenSettings={() => setTab("settings")}
            />
          </section>
          <section className="panel" hidden={tab !== "history"} role="tabpanel">
            <HistoryTab active={tab === "history"} />
          </section>
          <section className="panel" hidden={tab !== "settings"} role="tabpanel">
            <SettingsTab
              active={tab === "settings"}
              onThemeChanged={setTheme}
              onLanguageChanged={setLanguage}
              onClipboardWatcherChanged={setWatcherEnabled}
            />
          </section>
        </main>

        {aboutOpen && <AboutDialog onClose={() => setAboutOpen(false)} />}

        {quitAsk !== null && (
          <ConfirmDialog
            title={S.QUEUE.quitDialog.title(quitAsk)}
            confirmLabel={S.QUEUE.quitDialog.quit}
            cancelLabel={S.QUEUE.quitDialog.stay}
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
    </I18nProvider>
  );
}
