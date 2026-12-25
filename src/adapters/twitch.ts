import type { SiteAdapter } from "./types";

const TWITCH_WATCH_HOST_RE = /^(?:www\.|m\.)?twitch\.tv$/i;
const TWITCH_EXCLUDED_PATH_RE =
  /^\/(directory|downloads|settings|search|inventory|drops|subscriptions|wallet|turbo|p|jobs|login|signup)(\/|$)/i;

export const twitchAdapter: SiteAdapter = {
  id: "twitch",
  name: "Twitch",
  shortLabel: "TW",
  accentColor: "#9146FF",
  homeUrl: "https://www.twitch.tv/",
  hostPatterns: [/(^|\.)twitch\.tv$/i],
  watchPathPatterns: [/^\/videos\/\d+/i, /^\/[A-Za-z0-9_]{2,32}\/?$/],
  excludePathPatterns: [TWITCH_EXCLUDED_PATH_RE],
  isWatchUrl: (url: URL) => {
    if (!TWITCH_WATCH_HOST_RE.test(url.hostname)) {
      return false;
    }
    if (TWITCH_EXCLUDED_PATH_RE.test(url.pathname)) {
      return false;
    }
    return (
      /^\/videos\/\d+/i.test(url.pathname) ||
      /^\/[A-Za-z0-9_]{2,32}\/?$/.test(url.pathname)
    );
  },
  videoSelectors: [".video-player__container video", "video"],
  memorySaverImageSelectors: [
    ".top-nav img",
    ".side-nav img",
    ".right-column img",
    ".channel-info-content img",
    '[data-a-target="right-column-chat-bar"] img',
    '[data-test-selector="top-nav-container"] img',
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

    .top-nav,
    .side-nav,
    .right-column,
    .channel-info-content,
    [data-a-target="right-column-chat-bar"],
    [data-test-selector="top-nav-container"] {
      display: none !important;
    }

    .persistent-player,
    .video-player,
    .video-player__container {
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

    .video-player__container video {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }
  `,
};
