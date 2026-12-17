import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useStrings } from "../i18n";

interface EngineInfo {
  version: string | null;
  origin: string;
}

const LINKS = {
  website: "https://auxfix.github.io/winch-site/",
  issues: "https://github.com/auxfix/winch/issues",
  releases: "https://github.com/auxfix/winch/releases",
  licenses: "https://github.com/auxfix/winch/blob/main/THIRD-PARTY-LICENSES.md",
} as const;

// U-8: About box — app version, engine attribution, project links and the
// plain disclaimer. Esc and a backdrop click close it.
export default function AboutDialog({ onClose }: { onClose: () => void }) {
  const { ABOUT } = useStrings();
  const [version, setVersion] = useState("—");
  const [ytdlp, setYtdlp] = useState("—");

  useEffect(() => {
    let alive = true;
    invoke<string>("app_version")
      .then((v) => {
        if (alive && typeof v === "string" && v) setVersion(v);
      })
      .catch(() => {});
    invoke<EngineInfo>("engine_version")
      .then((info) => {
        if (alive && info?.version) setYtdlp(info.version);
      })
      .catch(() => {});
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => {
      alive = false;
      window.removeEventListener("keydown", onKey);
    };
  }, [onClose]);

  const open = (url: string) => {
    invoke("open_link", { url }).catch(() => {});
  };

  return (
    <div className="dialog-backdrop" onClick={onClose}>
      <div
        className="dialog card about-dialog"
        role="dialog"
        aria-modal="true"
        aria-label={ABOUT.title}
        data-testid="about-dialog"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="about-head">
          <span className="brand-mark" aria-hidden>
            w
          </span>
          <div>
            <h2 className="about-title">{ABOUT.title}</h2>
            <p className="hint" data-testid="about-version">{ABOUT.version(version)}</p>
          </div>
        </div>
        <p className="about-powered" data-testid="about-powered">
          {ABOUT.powered(ytdlp)}
        </p>
        <nav className="about-links" aria-label={ABOUT.title}>
          <button onClick={() => open(LINKS.website)}>{ABOUT.website}</button>
          <button onClick={() => open(LINKS.issues)}>{ABOUT.issues}</button>
          <button onClick={() => open(LINKS.releases)}>{ABOUT.releases}</button>
          <button onClick={() => open(LINKS.licenses)}>{ABOUT.licenses}</button>
        </nav>
        <p className="hint about-disclaimer">{ABOUT.disclaimer}</p>
        <div className="dialog-actions">
          <button className="primary" onClick={onClose}>
            {ABOUT.close}
          </button>
        </div>
      </div>
    </div>
  );
}
