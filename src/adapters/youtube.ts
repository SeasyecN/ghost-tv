import type { SiteAdapter } from "./types";

const YOUTUBE_HIGH_QUALITY_LEVELS = new Set([
  "hd1080",
  "hd1440",
  "hd2160",
  "hd2880",
  "hd4320",
  "highres",
]);

interface YouTubePlayerElement extends HTMLElement {
  getPlaybackQuality?: () => string;
  getAvailableQualityLevels?: () => string[];
  setPlaybackQualityRange?: (min: string, max: string) => void;
}

function preferYouTubeCompactQuality(_video: HTMLVideoElement): boolean {
  try {
    const player = document.getElementById(
      "movie_player",
    ) as YouTubePlayerElement | null;
    if (
      !player ||
      typeof player.getPlaybackQuality !== "function" ||
      typeof player.getAvailableQualityLevels !== "function" ||
      typeof player.setPlaybackQualityRange !== "function"
    ) {
      return false;
    }
    const current = player.getPlaybackQuality();
    if (!YOUTUBE_HIGH_QUALITY_LEVELS.has(current)) {
      return false;
    }
    const available = player.getAvailableQualityLevels();
    if (!Array.isArray(available) || !available.includes("hd720")) {
      return false;
    }
    player.setPlaybackQualityRange("hd720", "hd720");
    return true;
  } catch {
    return false;
  }
}

export const youtubeAdapter: SiteAdapter = {
  id: "youtube",
  name: "YouTube",
  shortLabel: "YT",
  accentColor: "#FF3B30",
  homeUrl: "https://www.youtube.com/",
  hostPatterns: [/(^|\.)youtube\.com$/i, /(^|\.)youtu\.be$/i],
  watchPathPatterns: [/^\/watch/i, /^\/live\//i, /^\/shorts\//i],
  excludePathPatterns: [/^\/results/i, /^\/feed\//i],
  isWatchUrl: (url: URL) => {
    if (/^youtu\.be$/i.test(url.hostname)) {
      return /^\/[A-Za-z0-9_-]{6,}/.test(url.pathname);
    }
    return (
      /^\/watch/i.test(url.pathname) ||
      /^\/live\//i.test(url.pathname) ||
      /^\/shorts\//i.test(url.pathname)
    );
  },
  videoSelectors: [
    "#movie_player video.html5-main-video",
    "ytd-player video",
    "video",
  ],
  memorySaverImageSelectors: [
    "#masthead-container img",
    "#secondary img",
    "#below img",
    "#related img",
    "#comments img",
    "ytd-mini-guide-renderer img",
    "tp-yt-app-drawer img",
    "ytd-merch-shelf-renderer img",
    "ytd-engagement-panel-section-list-renderer img",
    "#chat-container img",
  ],
  preferCompactQuality: preferYouTubeCompactQuality,
  pureModeCss: `
    html, body {
      overflow: hidden !important;
      background: #000 !important;
      margin: 0 !important;
      padding: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
    }

    /* Hide YouTube chrome, sidebars, comments, and shelves */
    #masthead-container,
    #secondary,
    #below,
    #related,
    #comments,
    ytd-mini-guide-renderer,
    tp-yt-app-drawer,
    ytd-merch-shelf-renderer,
    ytd-engagement-panel-section-list-renderer,
    #chat-container {
      display: none !important;
    }

    #page-manager,
    ytd-watch-flexy,
    #columns,
    #primary,
    #primary-inner,
    #player,
    #player-container-outer,
    #player-container-inner,
    #player-container,
    ytd-player,
    #ytd-player,
    #movie_player {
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

    #movie_player .html5-video-container {
      width: 100% !important;
      height: 100% !important;
    }

    #movie_player video.html5-main-video {
      width: 100% !important;
      height: 100% !important;
      left: 0 !important;
      top: 0 !important;
      object-fit: contain !important;
    }
  `,
};
