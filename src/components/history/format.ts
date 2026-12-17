import { getStrings } from "../../i18n";

// hoisted: building a formatter per row per render is needless work
const ABSOLUTE = new Intl.DateTimeFormat(undefined, {
  dateStyle: "medium",
  timeStyle: "short",
});

const MIN = 60_000;
const HOUR = 3_600_000;
const DAY = 86_400_000;

// H-4: fresh entries read "12 min ago", older ones an absolute date/time.
export function formatWhen(ts: number, now = Date.now()): string {
  const { TIME_REL } = getStrings();
  const d = now - ts;
  if (d < MIN) return TIME_REL.justNow;
  if (d < HOUR) return TIME_REL.minutes(Math.floor(d / MIN));
  if (d < DAY) return TIME_REL.hours(Math.floor(d / HOUR));
  if (d < 2 * DAY) return TIME_REL.yesterday;
  if (d < 7 * DAY) return TIME_REL.days(Math.floor(d / DAY));
  return ABSOLUTE.format(ts);
}

// seconds → "3:05" / "1:02:03"; empty for unknown durations.
export function formatDuration(secs: number | null | undefined): string {
  if (secs == null || !Number.isFinite(secs) || secs < 0) return "";
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = Math.floor(secs % 60);
  const mm = h > 0 ? String(m).padStart(2, "0") : String(m);
  const ss = String(s).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}
