import type { LibraryItem } from "./types";

export function stripUrlFragment(rawUrl: string): string {
  const trimmed = rawUrl.trim();
  const idx = trimmed.indexOf("#");
  return idx === -1 ? trimmed : trimmed.slice(0, idx);
}

export function isFavoriteUrl(
  favorites: readonly LibraryItem[],
  rawUrl: string,
): boolean {
  const target = stripUrlFragment(rawUrl);
  if (!target) {
    return false;
  }
  return favorites.some((item) => stripUrlFragment(item.url) === target);
}

export function formatRelativeTime(
  updatedAtSec: number,
  nowSec: number = Math.floor(Date.now() / 1000),
): string {
  if (!Number.isFinite(updatedAtSec) || updatedAtSec <= 0) {
    return "";
  }
  const diff = Math.max(0, nowSec - Math.floor(updatedAtSec));
  if (diff < 60) {
    return "刚刚";
  }
  if (diff < 3600) {
    return `${Math.floor(diff / 60)} 分钟前`;
  }
  if (diff < 86_400) {
    return `${Math.floor(diff / 3600)} 小时前`;
  }
  if (diff < 86_400 * 30) {
    return `${Math.floor(diff / 86_400)} 天前`;
  }
  const date = new Date(updatedAtSec * 1000);
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${month}-${day}`;
}
