import type { SiteAdapter } from "./types";

export const ORIG_SRC_ATTR = "data-ghosttv-orig-src";
export const ORIG_SRCSET_ATTR = "data-ghosttv-orig-srcset";
export const COMPACT_QUALITY_MAX_WIDTH = 960;
const COMPACT_QUALITY_MAX_ATTEMPTS = 10;
const MAX_TRACKED_URLS = 64;
const MAX_TRACKED_ATTEMPTS = 32;

const VOLATILE_QUERY_PARAMS = [
  "t",
  "time_continue",
  "start",
  "spm_id_from",
  "vd_source",
  "feature",
  "pp",
] as const;

function isDataUrl(value: string): boolean {
  return /^\s*data:/i.test(value);
}

function setBoundedMap<K, V>(map: Map<K, V>, key: K, value: V, max: number): void {
  if (!map.has(key) && map.size >= max) {
    const oldest = map.keys().next().value;
    if (oldest !== undefined) {
      map.delete(oldest);
    }
  }
  map.set(key, value);
}

function addBoundedSet<T>(set: Set<T>, value: T, max: number): void {
  if (!set.has(value) && set.size >= max) {
    const oldest = set.values().next().value;
    if (oldest !== undefined) {
      set.delete(oldest);
    }
  }
  set.add(value);
}

export function normalizeWatchKey(rawUrl: string): string {
  try {
    const url = new URL(rawUrl);
    url.hash = "";
    for (const param of VOLATILE_QUERY_PARAMS) {
      url.searchParams.delete(param);
    }
    return url.toString();
  } catch {
    return rawUrl.split("#", 1)[0] ?? rawUrl;
  }
}

function releaseImageAttribute(
  img: Element,
  attr: "src" | "srcset",
  backupAttr: typeof ORIG_SRC_ATTR | typeof ORIG_SRCSET_ATTR,
): boolean {
  const value = img.getAttribute(attr);
  if (value === null || (value.length > 0 && isDataUrl(value))) {
    return false;
  }
  if (value.length > 0) {
    img.setAttribute(backupAttr, value);
  }
  // Never assign img.src = "" because browsers resolve "" to document.baseURI.
  img.removeAttribute(attr);
  return true;
}

function releasePictureSources(img: Element): boolean {
  const parent = img.parentElement;
  const picture =
    typeof img.closest === "function"
      ? img.closest("picture")
      : parent && parent.tagName?.toUpperCase() === "PICTURE"
        ? parent
        : null;
  if (!picture || typeof picture.querySelectorAll !== "function") {
    return false;
  }
  let releasedAny = false;
  for (const source of Array.from(picture.querySelectorAll("source"))) {
    if (releaseImageAttribute(source, "srcset", ORIG_SRCSET_ATTR)) {
      releasedAny = true;
    }
  }
  return releasedAny;
}

export function releaseHiddenImages(
  selectors: readonly string[],
  root: ParentNode = document,
): number {
  let released = 0;
  for (const selector of selectors) {
    let nodes: NodeListOf<Element>;
    try {
      nodes = root.querySelectorAll(selector);
    } catch {
      continue;
    }
    for (const node of Array.from(nodes)) {
      if (node.tagName && node.tagName.toUpperCase() !== "IMG") {
        continue;
      }
      const clearedSrc = releaseImageAttribute(node, "src", ORIG_SRC_ATTR);
      const clearedSrcset = releaseImageAttribute(
        node,
        "srcset",
        ORIG_SRCSET_ATTR,
      );
      const clearedSources = releasePictureSources(node);
      if (clearedSrc || clearedSrcset || clearedSources) {
        released += 1;
      }
    }
  }
  return released;
}

export function restoreHiddenImages(root: ParentNode = document): number {
  let nodes: NodeListOf<Element>;
  try {
    nodes = root.querySelectorAll(`[${ORIG_SRC_ATTR}], [${ORIG_SRCSET_ATTR}]`);
  } catch {
    return 0;
  }
  let restored = 0;
  for (const node of Array.from(nodes)) {
    let changed = false;
    const origSrc = node.getAttribute(ORIG_SRC_ATTR);
    if (origSrc !== null) {
      if (!node.hasAttribute("src")) {
        node.setAttribute("src", origSrc);
        changed = true;
      }
      node.removeAttribute(ORIG_SRC_ATTR);
    }
    const origSrcset = node.getAttribute(ORIG_SRCSET_ATTR);
    if (origSrcset !== null) {
      if (!node.hasAttribute("srcset")) {
        node.setAttribute("srcset", origSrcset);
        changed = true;
      }
      node.removeAttribute(ORIG_SRCSET_ATTR);
    }
    if (changed) {
      restored += 1;
    }
  }
  return restored;
}

export interface SyncMemorySaverImagesParams {
  enabled: boolean;
  pureMode: boolean;
  isWatch: boolean;
  selectors?: readonly string[];
  root?: ParentNode;
}

export function syncMemorySaverImages(
  params: SyncMemorySaverImagesParams,
): number {
  const root = params.root ?? document;
  if (
    params.enabled &&
    params.pureMode &&
    params.isWatch &&
    params.selectors &&
    params.selectors.length > 0
  ) {
    return releaseHiddenImages(params.selectors, root);
  }
  return restoreHiddenImages(root);
}

export interface CompactQualityAttemptParams {
  url: string;
  enabled: boolean;
  pureMode: boolean;
  isWatch: boolean;
  innerWidth: number;
  adapter: SiteAdapter;
  findVideo: () => HTMLVideoElement | null;
}

export interface CompactQualityController {
  maybeApply: (params: CompactQualityAttemptParams) => boolean;
}

export function createCompactQualityController(
  maxWidth = COMPACT_QUALITY_MAX_WIDTH,
  maxAttempts = COMPACT_QUALITY_MAX_ATTEMPTS,
): CompactQualityController {
  const appliedUrls = new Set<string>();
  const attemptsByUrl = new Map<string, number>();

  return {
    maybeApply(params: CompactQualityAttemptParams): boolean {
      if (
        !params.enabled ||
        !params.pureMode ||
        !params.isWatch ||
        !params.adapter.preferCompactQuality ||
        params.innerWidth > maxWidth
      ) {
        return false;
      }

      const key = normalizeWatchKey(params.url);
      if (appliedUrls.has(key)) {
        return false;
      }

      const video = params.findVideo();
      if (
        !video ||
        (typeof video.readyState === "number" && video.readyState < 1)
      ) {
        return false;
      }

      const attempts = attemptsByUrl.get(key) ?? 0;
      if (attempts >= maxAttempts) {
        return false;
      }
      setBoundedMap(attemptsByUrl, key, attempts + 1, MAX_TRACKED_ATTEMPTS);

      let applied = false;
      try {
        applied = params.adapter.preferCompactQuality(video);
      } catch {
        return false;
      }

      if (applied) {
        addBoundedSet(appliedUrls, key, MAX_TRACKED_URLS);
        attemptsByUrl.delete(key);
        return true;
      }
      return false;
    },
  };
}
