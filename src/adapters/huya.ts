import type { SiteAdapter } from "./types";

const HUYA_HOST_RE = /^(?:www\.|m\.)?huya\.com$/i;
const HUYA_EXCLUDED_SEGMENTS = new Set([
  "g",
  "l",
  "v",
  "search",
  "video",
  "download",
  "myfollow",
  "rank",
  "cache",
  "zt",
  "match",
  "live",
  "i",
  "about",
  "help",
  "login",
  "register",
  "udb",
  "pc",
  "app",
  "api",
  "static",
  "images",
]);

export const huyaAdapter: SiteAdapter = {
  id: "huya",
  name: "虎牙",
  shortLabel: "虎牙",
  accentColor: "#FF9600",
  homeUrl: "https://www.huya.com/",
  hostPatterns: [HUYA_HOST_RE],
  watchPathPatterns: [/^\/[A-Za-z0-9_-]{2,32}\/?$/],
  isWatchUrl: (url: URL) => {
    if (!HUYA_HOST_RE.test(url.hostname)) {
      return false;
    }
    const match = url.pathname.match(/^\/([A-Za-z0-9_-]{2,32})\/?$/);
    if (!match) {
      return false;
    }
    return !HUYA_EXCLUDED_SEGMENTS.has(match[1].toLowerCase());
  },
  videoSelectors: [
    "#hy-video",
    "#player-video video",
    "#liveRoomObj video",
    "video",
  ],
  danmakuToggleSelectors: [
    "#player-danmu-btn",
    "#danmu-switch",
    ".danmu-switch",
  ],
  memorySaverImageSelectors: [
    "#duya-header img",
    ".duya-header img",
    ".mod-sidebar img",
    ".room-sidebar img",
    ".room-core-r img",
    ".room-footer img",
    "#matchComponent2 img",
    ".diy-comp img",
    ".match-nav img",
    "#match-cms-content img",
    "#J_roomGgTop img",
  ],
  pureModeCss: `
    html, body {
      overflow: hidden !important;
      background: #000 !important;
      margin: 0 !important;
      padding: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
      min-width: 0 !important;
    }

    #root,
    .ssr-wrapper,
    #J_mainWrap,
    #main_col,
    #J_mainRoom {
      min-width: 0 !important;
    }

    /* Never hide body-level layout state classes (such as sidebar collapse flags) */
    #duya-header,
    .duya-header,
    .mod-sidebar,
    .room-sidebar,
    .room-core-r,
    .room-hd,
    #J_roomHeader,
    .room-footer,
    #matchComponent2,
    .diy-comp,
    .match-nav,
    .match-top,
    #match-cms-content,
    #J_roomGgTop,
    #player-gift-wrap,
    .player-gift-wrap,
    #player-guess-wrap,
    #player-marquee-wrap,
    #huya-ab,
    #huya-ab-fixed {
      display: none !important;
    }

    /* Promote #videoContainer (wraps both #player-wrap and #player-ctrl-wrap) */
    #videoContainer,
    #liveRoomObj:not(:has(#videoContainer)) {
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
      overflow: hidden !important;
    }

    #videoContainer #player-wrap,
    #videoContainer #player-video {
      position: relative !important;
      width: 100% !important;
      height: 100% !important;
      max-width: 100% !important;
      max-height: 100% !important;
      min-width: 0 !important;
      min-height: 0 !important;
      margin: 0 !important;
      padding: 0 !important;
      background: #000 !important;
    }

    #hy-video,
    #player-video video,
    #videoContainer video,
    #liveRoomObj video {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }

    /* Keep Huya's native quality/volume/danmaku bar usable once #player-gift-wrap is hidden */
    #videoContainer #player-ctrl-wrap {
      z-index: 2147483610 !important;
    }

    #videoContainer #player-ctrl-wrap.player-ctrl-wrap-show {
      bottom: 0 !important;
      opacity: 1 !important;
      pointer-events: auto !important;
    }

    #videoContainer #player-ctrl-wrap.player-ctrl-wrap-hidden {
      bottom: -60px !important;
      opacity: 0 !important;
      pointer-events: none !important;
    }

    #danmuwrap,
    .player-danmu {
      pointer-events: none !important;
    }
  `,
};
