import { memo, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useStrings } from "../../i18n";

// #46: queue rows get the same allowlisted thumbnail door as the preview
// and history (V-2 / rule 17) — fetch_thumbnail returns a data: URL, cached
// per session by URL so a progress event never re-fetches it.
const thumbCache = new Map<string, string>();

/** Test seam: the thumbnail cache is module state; clear it between tests. */
export function clearJobThumbCache() {
  thumbCache.clear();
}

function loadThumb(url: string): Promise<string> {
  const hit = thumbCache.get(url);
  if (hit) return Promise.resolve(hit);
  return invoke<string>("fetch_thumbnail", { url }).then((data) => {
    if (data) thumbCache.set(url, data);
    return data;
  });
}

function JobThumbInner({ url }: { url?: string | null }) {
  const { PREVIEW } = useStrings();
  const [thumb, setThumb] = useState<string | null>(() => (url ? thumbCache.get(url) ?? null : null));

  useEffect(() => {
    if (!url) {
      setThumb(null);
      return;
    }
    const hit = thumbCache.get(url);
    if (hit) {
      setThumb(hit);
      return;
    }
    setThumb(null);
    let alive = true;
    loadThumb(url)
      .then((data) => {
        if (alive && data) setThumb(data);
      })
      .catch(() => {}); // a row without a picture keeps its placeholder
    return () => {
      alive = false;
    };
  }, [url]);

  if (!thumb) return null;
  return <img className="row-thumb-img" src={thumb} alt={PREVIEW.thumbAlt} />;
}

const JobThumb = memo(JobThumbInner);
export default JobThumb;
