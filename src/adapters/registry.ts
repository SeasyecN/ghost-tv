import { bilibiliAdapter } from "./bilibili";
import { douyinAdapter } from "./douyin";
import { douyuAdapter } from "./douyu";
import { genericAdapter } from "./generic";
import { huyaAdapter } from "./huya";
import { jellyfinAdapter } from "./jellyfin";
import { kickAdapter } from "./kick";
import { plexAdapter } from "./plex";
import { twitchAdapter } from "./twitch";
import type { ResolvedNavigation, SiteAdapter, SiteAdapterId } from "./types";
import { youtubeAdapter } from "./youtube";

export const SITE_ADAPTERS: readonly SiteAdapter[] = [
  bilibiliAdapter,
  youtubeAdapter,
  twitchAdapter,
  douyuAdapter,
  huyaAdapter,
  douyinAdapter,
  kickAdapter,
  plexAdapter,
  jellyfinAdapter,
];

export const ALL_ADAPTERS: readonly SiteAdapter[] = [
  ...SITE_ADAPTERS,
  genericAdapter,
];

const OAUTH_HOST_PATTERNS: readonly RegExp[] = [
  /^passport\.bilibili\.com$/i,
  /^accounts\.google\.com$/i,
  /^id\.twitch\.tv$/i,
];

export function isAuthHost(hostname: string): boolean {
  return OAUTH_HOST_PATTERNS.some((pattern) => pattern.test(hostname));
}

export function matchAdapter(rawUrl: string): SiteAdapter {
  let parsed: URL;
  try {
    parsed = new URL(rawUrl);
  } catch {
    return genericAdapter;
  }

  for (const adapter of SITE_ADAPTERS) {
    if (
      adapter.hostPatterns.some((pattern) => pattern.test(parsed.hostname)) ||
      adapter.matchUrl?.(parsed) === true
    ) {
      return adapter;
    }
  }
  return genericAdapter;
}

export function isWatchPage(rawUrl: string, adapter?: SiteAdapter): boolean {
  let parsed: URL;
  try {
    parsed = new URL(rawUrl);
  } catch {
    return false;
  }

  const active = adapter ?? matchAdapter(rawUrl);
  if (active.id === "generic") {
    return false;
  }
  if (active.isWatchUrl) {
    return active.isWatchUrl(parsed);
  }
  if (
    active.excludePathPatterns?.some((pattern) => pattern.test(parsed.pathname))
  ) {
    return false;
  }
  return active.watchPathPatterns.some((pattern) =>
    pattern.test(parsed.pathname),
  );
}

const BV_RE = /^BV[0-9A-Za-z]{8,14}$/;
const AV_RE = /^av(\d{3,14})$/i;
const DOMAIN_LIKE_RE = /^[a-zA-Z0-9-]+(\.[a-zA-Z0-9-]+)+([/:?#].*)?$/;

export function resolveNavigationInput(rawInput: string): ResolvedNavigation {
  const trimmed = rawInput.trim();
  if (!trimmed || trimmed === "ghosttv://home" || trimmed === "home") {
    return {
      url: "ghosttv://home",
      adapterId: "generic",
      isLocalStage: true,
    };
  }

  if (BV_RE.test(trimmed)) {
    return {
      url: `https://www.bilibili.com/video/${trimmed}`,
      adapterId: "bilibili",
      isLocalStage: false,
    };
  }

  const avMatch = AV_RE.exec(trimmed);
  if (avMatch) {
    return {
      url: `https://www.bilibili.com/video/av${avMatch[1]}`,
      adapterId: "bilibili",
      isLocalStage: false,
    };
  }

  const lower = trimmed.toLowerCase();
  if (
    lower.startsWith("javascript:") ||
    lower.startsWith("data:") ||
    lower.startsWith("file:") ||
    lower.startsWith("vbscript:")
  ) {
    throw new Error("不支持的链接协议，请输入 http:// 或 https:// 链接。");
  }

  let candidate = trimmed;
  if (/^https?:\/\//i.test(trimmed)) {
    candidate = trimmed;
  } else if (DOMAIN_LIKE_RE.test(trimmed)) {
    candidate = `https://${trimmed}`;
  } else {
    const encoded = encodeURIComponent(trimmed);
    return {
      url: `https://search.bilibili.com/all?keyword=${encoded}`,
      adapterId: "bilibili",
      isLocalStage: false,
    };
  }

  const parsed = new URL(candidate);
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new Error("仅支持 HTTP 和 HTTPS 链接。");
  }

  const adapter = matchAdapter(parsed.toString());
  return {
    url: parsed.toString(),
    adapterId: adapter.id,
    isLocalStage: false,
  };
}

export function getAdapterById(id: SiteAdapterId): SiteAdapter {
  return ALL_ADAPTERS.find((a) => a.id === id) ?? genericAdapter;
}
