import type { SiteAdapter } from "./types";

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
