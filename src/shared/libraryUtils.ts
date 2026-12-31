import { getMessages, type AppLocale } from "./i18n";
import type { LibraryItem } from "./types";

const VOLATILE_QUERY_PARAMS = new Set([
  "t",
  "time_continue",
  "start",
  "spm_id_from",
  "vd_source",
  "trackid",
  "share_source",
  "share_medium",
  "share_plat",
  "share_session_id",
  "share_tag",
  "bbid",
  "ts",
  "feature",
  "pp",
  "si",
]);

export function stripUrlFragment(rawUrl: string): string {
  const trimmed = rawUrl.trim();
  const idx = trimmed.indexOf("#");
  return idx === -1 ? trimmed : trimmed.slice(0, idx);
}

export function normalizeLibraryUrlKey(rawUrl: string): string {
  const withoutFrag = stripUrlFragment(rawUrl);
  if (!withoutFrag) {
    return "";
  }
  const qIdx = withoutFrag.indexOf("?");
  if (qIdx === -1) {
    return withoutFrag;
  }
  const base = withoutFrag.slice(0, qIdx);
  const query = withoutFrag.slice(qIdx + 1);
  const kept = query.split("&").filter((pair) => {
    if (!pair) {
      return false;
    }
    const eqIdx = pair.indexOf("=");
    const key = eqIdx === -1 ? pair : pair.slice(0, eqIdx);
    return !VOLATILE_QUERY_PARAMS.has(key);
  });
  return kept.length === 0 ? base : `${base}?${kept.join("&")}`;
}

export function isFavoriteUrl(
  favorites: readonly LibraryItem[],
  rawUrl: string,
): boolean {
  const target = normalizeLibraryUrlKey(rawUrl);
  if (!target) {
    return false;
  }
  return favorites.some((item) => normalizeLibraryUrlKey(item.url) === target);
}

export function formatRelativeTime(
  updatedAtSec: number,
  nowSec: number = Math.floor(Date.now() / 1000),
  locale: AppLocale = "zh-CN",
): string {
  if (!Number.isFinite(updatedAtSec) || updatedAtSec <= 0) {
    return "";
  }
  const t = getMessages(locale);
  const diff = Math.max(0, nowSec - Math.floor(updatedAtSec));
  if (diff < 60) {
    return t.relativeJustNow;
  }
  if (diff < 3600) {
    return t.relativeMinutesAgo(Math.floor(diff / 60));
  }
  if (diff < 86_400) {
    return t.relativeHoursAgo(Math.floor(diff / 3600));
  }
  if (diff < 86_400 * 30) {
    return t.relativeDaysAgo(Math.floor(diff / 86_400));
  }
  const date = new Date(updatedAtSec * 1000);
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${month}-${day}`;
}

export function filterLibraryItems(
  items: readonly LibraryItem[],
  query: string,
  getSiteName?: (url: string) => string,
): LibraryItem[] {
  const needle = query.trim().toLowerCase();
  if (!needle) {
    return [...items];
  }
  return items.filter((item) => {
    const site = getSiteName ? getSiteName(item.url).toLowerCase() : "";
    return (
      item.title.toLowerCase().includes(needle) ||
      item.url.toLowerCase().includes(needle) ||
      site.includes(needle)
    );
  });
}
