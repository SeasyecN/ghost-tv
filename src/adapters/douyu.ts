import type { SiteAdapter } from "./types";

const DOUYU_LIVE_HOST_RE = /^(?:www\.|m\.)?douyu\.com$/i;
const DOUYU_VOD_HOST_RE = /^v\.douyu\.com$/i;

export const douyuAdapter: SiteAdapter = {
  id: "douyu",
  name: "斗鱼",
  shortLabel: "斗鱼",
  accentColor: "#FF5D23",
  homeUrl: "https://www.douyu.com/",
  hostPatterns: [DOUYU_LIVE_HOST_RE, DOUYU_VOD_HOST_RE],
  watchPathPatterns: [/^\/\d+\/?$/, /^\/show\/[A-Za-z0-9_-]+\/?$/],
  isWatchUrl: (url: URL) => {
    if (DOUYU_VOD_HOST_RE.test(url.hostname)) {
      return /^\/show\/[A-Za-z0-9_-]+\/?$/.test(url.pathname);
    }
    if (!DOUYU_LIVE_HOST_RE.test(url.hostname)) {
      return false;
    }
    if (/^\/\d+\/?$/.test(url.pathname)) {
      return true;
    }
    return (
      /^\/topic\/[A-Za-z0-9_-]+\/?$/.test(url.pathname) &&
      /^\d+$/.test(url.searchParams.get("rid") ?? "")
    );
  },
  videoSelectors: [
    "#__h5player video",
    ".layout-Player-video video",
    "#js-player-video video",
    "video",
  ],
  danmakuToggleSelectors: [
    '[class*="showdanmu-"]',
    ".showdanmu-f560d4",
    '[title*="关闭弹幕"]',
    '[title*="开启弹幕"]',
  ],
  memorySaverImageSelectors: [
    ".layout-Header img",
    ".layout-Aside img",
    ".layout-Player-aside img",
    ".layout-Player-toolbar img",
    ".layout-Player-rank img",
    ".layout-Bottom img",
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

    .layout-Header,
    .layout-Aside,
    .layout-Player-aside,
    .layout-Player-toolbar,
    .layout-Player-rank,
    .layout-Player-title,
    .layout-Bottom,
    #js-bottom,
    #js-player-toolbar,
    #js-player-asideMain,
    .Header,
    .Aside {
      display: none !important;
    }

    #js-player-main,
    .layout-Player-main,
    .layout-Player-video,
    .layout-Player-videoMain,
    #js-player-video,
    #__h5player {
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

    #__h5player video,
    .layout-Player-video video,
    #js-player-video video {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }
  `,
};
