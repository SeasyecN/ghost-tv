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

    #duya-header,
    .duya-header,
    .mod-sidebar,
    .room-sidebar,
    .room-core-r,
    .room-hd,
    .room-footer,
    .player-gift-wrap,
    .sidebar-min,
    #J_roomHeader {
      display: none !important;
    }

    #player-wrap,
    #player-video,
    #videoContainer,
    #liveRoomObj {
      position: fixed !important;
      inset: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
      max-width: 100vw !important;
      max-height: 100vh !important;
      margin: 0 !important;
      padding: 0 !important;
      z-index: 2147483600 !important;
      background: #000 !important;
    }

    #hy-video,
    #player-video video,
    #liveRoomObj video {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }

    #danmuwrap,
    .player-danmu {
      pointer-events: none !important;
    }
  `,
};
