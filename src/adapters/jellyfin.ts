import type { SiteAdapter } from "./types";

const JELLYFIN_HOST_RE = /(^|\.)jellyfin\./i;
const JELLYFIN_WEB_PATH_RE = /^\/(?:jellyfin\/)?web\/(?:index\.html)?$/i;
const JELLYFIN_VIDEO_HASH_RE = /^#!?\/video(?:\/|\?|$)/i;

function isJellyfinInstance(url: URL): boolean {
  if (JELLYFIN_HOST_RE.test(url.hostname) || url.port === "8096" || url.port === "8920") {
    return true;
  }
  return (
    JELLYFIN_WEB_PATH_RE.test(url.pathname) &&
    /^#!?\/(?:video|details|home|movies|tv)(?:\/|\?|$)/i.test(url.hash)
  );
}

export const jellyfinAdapter: SiteAdapter = {
  id: "jellyfin",
  name: "Jellyfin",
  shortLabel: "JF",
  accentColor: "#AA5CC3",
  // Self-hosted: users enter their own server URL (no universal public homepage).
  homeUrl: "",
  hostPatterns: [JELLYFIN_HOST_RE],
  matchUrl: isJellyfinInstance,
  watchPathPatterns: [],
  isWatchUrl: (url: URL) =>
    isJellyfinInstance(url) &&
    (JELLYFIN_VIDEO_HASH_RE.test(url.hash) ||
      /^\/(?:jellyfin\/)?web\/video/i.test(url.pathname)),
  videoSelectors: [
    ".videoPlayerContainer video",
    "video.htmlvideoplayer",
    "video",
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

    .skinHeader,
    .mainDrawer,
    .appfooter {
      display: none !important;
    }

    .videoPlayerContainer,
    .htmlVideoPlayerContainer,
    video.htmlvideoplayer {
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

    .videoPlayerContainer video,
    video.htmlvideoplayer {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }
  `,
};
