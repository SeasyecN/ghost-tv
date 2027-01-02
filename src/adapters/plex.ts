import type { SiteAdapter } from "./types";

const PLEX_HOST_RE = /^(?:app\.plex\.tv|.*\.plex\.direct)$/i;
const PLEX_PLAY_HASH_RE = /^#!?\/(?:video|player|server\/[^/]+\/play)(?:\/|\?|$)/i;

function isPlexInstance(url: URL): boolean {
  if (PLEX_HOST_RE.test(url.hostname) || url.port === "32400") {
    return true;
  }
  return (
    /^\/(?:web|desktop)\/(?:index\.html)?$/i.test(url.pathname) &&
    /^#!?\/server\/[A-Za-z0-9_-]+/i.test(url.hash)
  );
}

export const plexAdapter: SiteAdapter = {
  id: "plex",
  name: "Plex",
  shortLabel: "Plex",
  accentColor: "#E5A00D",
  homeUrl: "https://app.plex.tv/desktop/",
  hostPatterns: [PLEX_HOST_RE],
  matchUrl: isPlexInstance,
  watchPathPatterns: [],
  isWatchUrl: (url: URL) =>
    isPlexInstance(url) && PLEX_PLAY_HASH_RE.test(url.hash),
  videoSelectors: [
    '[class*="VideoPlayer-"] video',
    '[class*="FullPlayer-"] video',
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

    [class*="NavBar-container"],
    [class*="SideBar-container"],
    [class*="PageHeader-"] {
      display: none !important;
    }

    [class*="AudioVideoFullPlayer-"],
    [class*="FullPlayer-"] {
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

    [class*="VideoPlayer-"] {
      width: 100% !important;
      height: 100% !important;
    }

    [class*="VideoPlayer-"] video,
    [class*="FullPlayer-"] video {
      width: 100% !important;
      height: 100% !important;
      object-fit: contain !important;
    }
  `,
};
