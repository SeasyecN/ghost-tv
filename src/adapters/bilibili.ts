import type { SiteAdapter } from "./types";

const BILIBILI_HIGH_QUALITY_RES_RE = /(\d{3,4})\s*p(?![a-z])/i;
const BILIBILI_HIGH_QUALITY_TAG_RE =
  /(?:^|[^a-z0-9])[248]\s*k(?![a-z])|(?:^|[^a-z])hdr(?![a-z])|杜比|真彩/i;
const BILIBILI_720P_OPTION_RE = /(?:^|\D)720\s*p(?![a-z])/i;

function isBilibiliAbove720p(label: string): boolean {
  const normalized = label.trim();
  if (!normalized) {
    return false;
  }
  const resMatch = normalized.match(BILIBILI_HIGH_QUALITY_RES_RE);
  if (resMatch && Number(resMatch[1]) >= 1080) {
    return true;
  }
  return BILIBILI_HIGH_QUALITY_TAG_RE.test(normalized);
}

function preferBilibiliCompactQuality(_video: HTMLVideoElement): boolean {
  try {
    const activeEl = document.querySelector(".bpx-player-ctrl-quality-result");
    const activeLabel = activeEl?.textContent ?? "";
    if (!isBilibiliAbove720p(activeLabel)) {
      return false;
    }

    const menuItems = Array.from(
      document.querySelectorAll<HTMLElement>(
        ".bpx-player-ctrl-quality-menu-item",
      ),
    );
    const target = menuItems.find((item) => {
      if (item.classList?.contains?.("bpx-state-active")) {
        return false;
      }
      return BILIBILI_720P_OPTION_RE.test((item.textContent ?? "").trim());
    });
    if (!target || typeof target.click !== "function") {
      return false;
    }
    target.click();
    return true;
  } catch {
    return false;
  }
}

export const bilibiliAdapter: SiteAdapter = {
  id: "bilibili",
  name: "Bilibili",
  shortLabel: "B站",
  accentColor: "#FB7299",
  homeUrl: "https://www.bilibili.com/",
  hostPatterns: [/(^|\.)bilibili\.com$/i, /(^|\.)b23\.tv$/i],
  watchPathPatterns: [
    /^\/video\/(BV[0-9A-Za-z]+|av\d+)/i,
    /^\/bangumi\/play\/(ep|ss)\d+/i,
    /^\/list\//i,
  ],
  excludePathPatterns: [/^\/(search|account|correspond|blackboard)/i],
  isWatchUrl: (url: URL) => {
    if (/^live\.bilibili\.com$/i.test(url.hostname)) {
      return /^\/(blanc\/)?\d+\/?$/.test(url.pathname);
    }
    if (/^space\.bilibili\.com$/i.test(url.hostname)) {
      return false;
    }
    return (
      /^\/video\/(BV[0-9A-Za-z]+|av\d+)/i.test(url.pathname) ||
      /^\/bangumi\/play\/(ep|ss)\d+/i.test(url.pathname) ||
      /^\/list\//i.test(url.pathname)
    );
  },
  videoSelectors: [
    ".bpx-player-video-wrap video",
    "#bilibili-player video",
    "#live-player video",
    "video",
  ],
  danmakuToggleSelectors: [
    ".bpx-player-dm-switch input",
    ".bui-danmaku-switch-input",
    ".danmaku-switch-btn",
  ],
  memorySaverImageSelectors: [
    "#biliMainHeader img",
    ".bili-header img",
    ".fixed-header img",
    ".right-container img",
    ".left-container-under-player img",
    "#commentapp img",
    "#comment img",
    ".video-info-container img",
    ".video-toolbar-container img",
    ".video-desc-container img",
    ".video-tag-container img",
    ".ad-report img",
    ".pop-live-small-mode img",
    ".bpx-player-sending-area img",
    ".bili-mini-mask img",
    ".fixed-sidenav-storage img",
    "#link-navbar-vm img",
    ".aside-area img",
    ".gift-control-panel img",
    ".head-info-section img",
    "img.room-bg-img",
    ".room-bg-img img",
    "#sections-vm img",
  ],
  preferCompactQuality: preferBilibiliCompactQuality,
  pureModeCss: `
    html, body {
      overflow: hidden !important;
      background: #000 !important;
      margin: 0 !important;
      padding: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
    }

    /* Hide Bilibili chrome, navbars, comments, sidebars & promos */
    #biliMainHeader,
    .bili-header,
    .fixed-header,
    .right-container,
    .left-container-under-player,
    #commentapp,
    #comment,
    .video-info-container,
    .video-toolbar-container,
    .video-desc-container,
    .video-tag-container,
    .ad-report,
    .pop-live-small-mode,
    .bpx-player-sending-area,
    .bili-mini-mask,
    .fixed-sidenav-storage,
    #link-navbar-vm,
    .aside-area,
    .gift-control-panel,
    .head-info-section,
    .room-bg-img,
    #sections-vm,
    .live-room-app .aside-area {
      display: none !important;
    }

    /* Main video & bangumi player edge-to-edge (preserving native danmaku layer) */
    #bilibili-player,
    #player_module,
    .bpx-player-container {
      position: fixed !important;
      inset: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
      max-width: 100vw !important;
      max-height: 100vh !important;
      min-width: 0 !important;
      min-height: 0 !important;
      margin: 0 !important;
      padding: 0 !important;
      z-index: 2147483600 !important;
      background: #000 !important;
    }

    .bpx-player-primary-area,
    .bpx-player-video-area,
    .bpx-player-video-perch,
    .bpx-player-video-wrap {
      width: 100% !important;
      height: 100% !important;
      max-width: 100vw !important;
      max-height: 100vh !important;
    }

    .bpx-player-video-wrap video {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }

    /* Keep native danmaku container visible and properly layered */
    .bpx-player-dm-wrap,
    .bpx-player-dm-root {
      display: block !important;
      pointer-events: none !important;
    }

    /* Bilibili Live player */
    #live-player-ctnr,
    .live-player-mounter,
    #live-player {
      position: fixed !important;
      inset: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
      z-index: 2147483600 !important;
      background: #000 !important;
    }
  `,
};
