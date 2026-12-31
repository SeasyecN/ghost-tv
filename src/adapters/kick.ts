import type { SiteAdapter } from "./types";

const KICK_HOST_RE = /^(?:www\.)?kick\.com$/i;
const KICK_EXCLUDED_SEGMENTS = new Set([
  "browse",
  "categories",
  "search",
  "following",
  "subscriptions",
  "settings",
  "dashboard",
  "terms",
  "privacy",
  "community-guidelines",
  "help",
  "about",
  "careers",
  "login",
  "signup",
  "drops",
  "clips",
  "mobile",
]);

export const kickAdapter: SiteAdapter = {
  id: "kick",
  name: "Kick",
  shortLabel: "Kick",
  accentColor: "#53FC18",
  homeUrl: "https://kick.com/",
  hostPatterns: [KICK_HOST_RE],
  watchPathPatterns: [
    /^\/video\/[A-Za-z0-9_-]+\/?$/i,
    /^\/[A-Za-z0-9_-]{2,32}\/videos\/[A-Za-z0-9_-]+\/?$/i,
    /^\/[A-Za-z0-9_-]{2,32}\/?$/,
  ],
  isWatchUrl: (url: URL) => {
    if (!KICK_HOST_RE.test(url.hostname)) {
      return false;
    }
    if (/^\/video\/[A-Za-z0-9_-]+\/?$/i.test(url.pathname)) {
      return true;
    }
    const vodMatch = url.pathname.match(
      /^\/([A-Za-z0-9_-]{2,32})\/videos\/[A-Za-z0-9_-]+\/?$/i,
    );
    if (vodMatch) {
      return !KICK_EXCLUDED_SEGMENTS.has(vodMatch[1].toLowerCase());
    }
    const chanMatch = url.pathname.match(/^\/([A-Za-z0-9_-]{2,32})\/?$/);
    if (!chanMatch) {
      return false;
    }
    return !KICK_EXCLUDED_SEGMENTS.has(chanMatch[1].toLowerCase());
  },
  videoSelectors: [
    "#video-player",
    '[data-testid="video-player"] video',
    "#video-holder video",
    "video",
  ],
  memorySaverImageSelectors: [
    "nav img",
    "aside img",
    "#sidebar-wrapper img",
    "#channel-chatroom img",
    '[data-testid="chatroom"] img',
    '[data-testid="channel-info"] img',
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

    nav,
    aside,
    footer,
    #sidebar-wrapper,
    #channel-chatroom,
    [data-testid="top-nav"],
    [data-testid="chatroom"],
    [data-testid="channel-info"] {
      display: none !important;
    }

    #video-holder,
    [data-testid="video-player"],
    #video-player:not(#video-holder *):not([data-testid="video-player"] *) {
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

    /* Keep nested <video id="video-player"> inside its wrapper so native player controls remain clickable */
    #video-holder #video-player,
    [data-testid="video-player"] #video-player {
      position: relative !important;
      inset: auto !important;
      z-index: auto !important;
    }

    #video-holder video,
    [data-testid="video-player"] video,
    #video-player {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }
  `,
};
