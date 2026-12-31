import type { SiteAdapter } from "./types";

const DOUYIN_MAIN_HOST_RE = /^(?:www\.)?douyin\.com$/i;
const DOUYIN_LIVE_HOST_RE = /^live\.douyin\.com$/i;

export const douyinAdapter: SiteAdapter = {
  id: "douyin",
  name: "抖音网页版",
  shortLabel: "抖音",
  accentColor: "#FE2C55",
  homeUrl: "https://www.douyin.com/",
  hostPatterns: [DOUYIN_MAIN_HOST_RE, DOUYIN_LIVE_HOST_RE],
  watchPathPatterns: [/^\/video\/\d+\/?$/, /^\/note\/\d+\/?$/],
  isWatchUrl: (url: URL) => {
    if (DOUYIN_LIVE_HOST_RE.test(url.hostname)) {
      return /^\/\d+\/?$/.test(url.pathname);
    }
    if (!DOUYIN_MAIN_HOST_RE.test(url.hostname)) {
      return false;
    }
    if (/^\/(?:video|note)\/\d+\/?$/.test(url.pathname)) {
      return true;
    }
    return /^\d+$/.test(url.searchParams.get("modal_id") ?? "");
  },
  videoSelectors: [
    '[data-e2e="feed-active-video"] video',
    ".xgplayer video",
    ".douyin-player video",
    "#live-player video",
    "video",
  ],
  danmakuToggleSelectors: [
    '[data-e2e="danmu-switch"]',
    ".xgplayer-danmu-switch",
  ],
  memorySaverImageSelectors: [
    "#douyin-header img",
    "#douyin-sidebar img",
    '[data-e2e="douyin-navigation"] img',
    '[data-e2e="video-detail-comment"] img',
    '[data-e2e="related-video"] img',
    '[data-e2e="live-room-chat"] img',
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

    #douyin-header,
    #douyin-sidebar,
    [data-e2e="douyin-navigation"],
    [data-e2e="video-detail-comment"],
    .comment-mainContent,
    [data-e2e="related-video"],
    .douyin-player-sidebar,
    [data-e2e="live-room-chat"],
    .gift-panel {
      display: none !important;
    }

    .xgplayer,
    #live-player,
    .basicPlayer:not(.xgplayer *),
    .douyin-player:not(.xgplayer *):not(#live-player *) {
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

    .xgplayer .douyin-player,
    #live-player .douyin-player {
      position: relative !important;
      inset: auto !important;
      width: 100% !important;
      height: 100% !important;
      z-index: auto !important;
    }

    .xgplayer video,
    .douyin-player video,
    #live-player video {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }

    xg-danmu {
      pointer-events: none !important;
    }
  `,
};
