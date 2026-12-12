import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

// Session cache: one load_cached_thumbnail invoke per entry per session.
const cache = new Map<string, string>();

// H-2/H-4: the cached copy loads through `load_cached_thumbnail` — the CSP
// lets the webview load neither local files nor remote hosts (rule 17), so
// old rows never trigger a fetch. A missing, refused or broken thumbnail
// leaves the neutral placeholder.
export default function CachedThumb({ id, cached }: { id: string; cached: boolean }) {
  const [src, setSrc] = useState<string | null>(() =>
    cached ? cache.get(id) ?? null : null,
  );
  const [broken, setBroken] = useState(false);

  useEffect(() => {
    if (!cached) return;
    const hit = cache.get(id);
    if (hit) {
      setSrc(hit);
      setBroken(false);
      return;
    }
    let alive = true;
    setSrc(null);
    invoke<string>("load_cached_thumbnail", { id })
      .then((data) => {
        if (typeof data === "string" && data) cache.set(id, data);
        if (alive) {
          setSrc(data || null);
          if (!data) setBroken(true);
        }
      })
      .catch(() => {
        if (alive) setBroken(true);
      });
    return () => {
      alive = false;
    };
  }, [id, cached]);

  if (!cached || broken || !src) {
    return <span className="thumb-fallback" aria-hidden data-testid="thumb-fallback" />;
  }
  return (
    <img
      className="history-thumb"
      src={src}
      alt=""
      data-testid="history-thumb"
      onError={() => setBroken(true)}
    />
  );
}
