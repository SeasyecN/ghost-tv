import {
  createCompactQualityController,
  syncMemorySaverImages,
} from "./memorySaver";
import {
  clampPlaybackRate,
  formatPlaybackRate,
  nextPlaybackRate,
  stepVolume,
} from "./playbackControls";
import { isAuthHost, isWatchPage, matchAdapter } from "./registry";
import type { SiteAdapter } from "./types";

interface GhostTvBridge {
  readonly version: string;
  setPureMode: (enabled: boolean, silent?: boolean) => boolean;
  setMemorySaver: (enabled: boolean, silent?: boolean) => boolean;
  setLocale: (locale: string) => void;
  togglePureMode: () => boolean;
  playPause: () => boolean;
  seek: (deltaSeconds: number) => number | null;
  seekTo: (seconds: number) => void;
  pauseOnly: () => void;
  pauseForBoss: () => void;
  resumeFromBoss: () => void;
  adjustVolume: (delta: number) => number | null;
  toggleMute: () => boolean | null;
  cyclePlaybackRate: () => number | null;
  setPlaybackRate: (rate: number) => number | null;
  toggleDanmaku: () => boolean;
  showToast: (message: string) => void;
  getState: () => {
    adapterId: string;
    isWatchPage: boolean;
    pureMode: boolean;
    memorySaver: boolean;
    paused: boolean | null;
    muted: boolean | null;
    volume: number | null;
    playbackRate: number | null;
  };
}

declare global {
  interface Window {
    __GHOST_TV__?: GhostTvBridge;
    __GHOST_TV_PURE_PREF__?: boolean;
    __GHOST_TV_MEMORY_SAVER__?: boolean;
    __GHOST_TV_LOCALE__?: string;
    __GHOST_TV_PENDING_SEEK__?: number | null;
    __GHOST_TV_BOSS_PAUSED__?: boolean;
  }
}

const STYLE_ELEMENT_ID = "ghosttv-pure-mode-style";
const OSD_HOST_ID = "ghosttv-osd-host";
const SEEK_RETRY_INTERVAL_MS = 350;
const SEEK_MAX_ATTEMPTS = 29;

function formatSeekTimestamp(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor((whole % 3600) / 60);
  const secs = whole % 60;
  const pad = (value: number) => String(value).padStart(2, "0");
  if (hours > 0) {
    return `${hours}:${pad(minutes)}:${pad(secs)}`;
  }
  return `${pad(minutes)}:${pad(secs)}`;
}

function initGhostTvBridge(): void {
  // Never run inside nested iframes (WebView2 injects init scripts into subframes too)
  if (window.top !== window.self) {
    return;
  }
  if (window.__GHOST_TV__) {
    return;
  }

  let pureModeEnabled =
    typeof window.__GHOST_TV_PURE_PREF__ === "boolean"
      ? window.__GHOST_TV_PURE_PREF__
      : true;
  let memorySaverEnabled =
    typeof window.__GHOST_TV_MEMORY_SAVER__ === "boolean"
      ? window.__GHOST_TV_MEMORY_SAVER__
      : false;
  let activeLocale: "zh-CN" | "en-US" =
    window.__GHOST_TV_LOCALE__ === "en-US" ? "en-US" : "zh-CN";
  const pickText = (zh: string, en: string) =>
    activeLocale === "en-US" ? en : zh;
  const compactQuality = createCompactQualityController();
  let lastUrl = window.location.href;
  let toastTimer: number | null = null;
  let seekRetryTimer: number | null = null;
  let osdTextEl: HTMLDivElement | null = null;
  let osdPillEl: HTMLDivElement | null = null;

  function getActiveAdapter(): SiteAdapter {
    return matchAdapter(window.location.href);
  }

  function ensureOsd(): HTMLDivElement | null {
    if (osdPillEl && osdTextEl && document.contains(osdPillEl.getRootNode() as Node)) {
      return osdPillEl;
    }
    const rootTarget = document.documentElement ?? document.body;
    if (!rootTarget) {
      return null;
    }

    let host = document.getElementById(OSD_HOST_ID);
    if (!host) {
      host = document.createElement("div");
      host.id = OSD_HOST_ID;
      host.style.cssText =
        "position:fixed;left:50%;bottom:18px;transform:translateX(-50%);z-index:2147483647;pointer-events:none;";
      rootTarget.appendChild(host);
    }

    const shadow = host.shadowRoot ?? host.attachShadow({ mode: "open" });
    shadow.innerHTML = "";

    const style = document.createElement("style");
    style.textContent = `
      .pill {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        padding: 7px 14px;
        border-radius: 999px;
        background: rgba(11, 15, 25, 0.88);
        border: 1px solid rgba(56, 189, 248, 0.45);
        box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
        color: #f8fafc;
        font: 600 12.5px/1.2 system-ui, -apple-system, "Segoe UI", sans-serif;
        letter-spacing: 0.02em;
        opacity: 0;
        transform: translateY(6px) scale(0.96);
        transition: opacity 150ms ease, transform 150ms ease;
        white-space: nowrap;
        backdrop-filter: blur(10px);
      }
      .pill.visible {
        opacity: 1;
        transform: translateY(0) scale(1);
      }
      .dot {
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: #38bdf8;
        box-shadow: 0 0 8px #38bdf8;
      }
    `;

    const pill = document.createElement("div");
    pill.className = "pill";

    const dot = document.createElement("span");
    dot.className = "dot";

    const text = document.createElement("div");
    pill.appendChild(dot);
    pill.appendChild(text);
    shadow.appendChild(style);
    shadow.appendChild(pill);

    osdPillEl = pill;
    osdTextEl = text;
    return pill;
  }

  function showToast(message: string): void {
    const pill = ensureOsd();
    if (!pill || !osdTextEl) {
      return;
    }
    osdTextEl.textContent = message;
    pill.classList.add("visible");
    if (toastTimer !== null) {
      window.clearTimeout(toastTimer);
    }
    toastTimer = window.setTimeout(() => {
      pill.classList.remove("visible");
      toastTimer = null;
    }, 1500);
  }

  function syncPureModeStyle(): void {
    const adapter = getActiveAdapter();
    const watch = isWatchPage(window.location.href, adapter);
    const shouldApply =
      pureModeEnabled && watch && adapter.pureModeCss.trim().length > 0;

    let styleEl = document.getElementById(
      STYLE_ELEMENT_ID,
    ) as HTMLStyleElement | null;

    if (!shouldApply) {
      if (styleEl) {
        styleEl.remove();
      }
      document.documentElement?.removeAttribute("data-ghosttv-pure");
      return;
    }

    if (!styleEl) {
      styleEl = document.createElement("style");
      styleEl.id = STYLE_ELEMENT_ID;
      const mountPoint = document.head ?? document.documentElement;
      mountPoint?.appendChild(styleEl);
    }
    if (styleEl.textContent !== adapter.pureModeCss) {
      styleEl.textContent = adapter.pureModeCss;
    }
    document.documentElement?.setAttribute("data-ghosttv-pure", adapter.id);
  }

  function syncMemorySaver(
    adapter: SiteAdapter = getActiveAdapter(),
    watch: boolean = isWatchPage(window.location.href, adapter),
  ): void {
    try {
      syncMemorySaverImages({
        enabled: memorySaverEnabled,
        pureMode: pureModeEnabled,
        isWatch: watch,
        selectors: adapter.memorySaverImageSelectors,
      });
      compactQuality.maybeApply({
        url: window.location.href,
        enabled: memorySaverEnabled,
        pureMode: pureModeEnabled,
        isWatch: watch,
        innerWidth: window.innerWidth,
        adapter,
        findVideo: findPrimaryVideo,
      });
    } catch {
      // Never let memory-saver helpers throw into page scripts
    }
  }

  function findPrimaryVideo(): HTMLVideoElement | null {
    const adapter = getActiveAdapter();
    for (const selector of adapter.videoSelectors) {
      const candidates = Array.from(
        document.querySelectorAll<HTMLVideoElement>(selector),
      );
      if (candidates.length === 0) {
        continue;
      }
      // Prefer actively playing video, otherwise largest visible video
      const playing = candidates.find(
        (v) => !v.paused && !v.ended && v.readyState >= 2,
      );
      if (playing) {
        return playing;
      }
      let best: HTMLVideoElement | null = null;
      let bestArea = -1;
      for (const video of candidates) {
        const rect = video.getBoundingClientRect();
        const area = rect.width * rect.height;
        if (area > bestArea) {
          bestArea = area;
          best = video;
        }
      }
      if (best) {
        return best;
      }
    }
    return null;
  }

  function installSameTabLinkInterceptor(): void {
    document.addEventListener(
      "click",
      (event: MouseEvent) => {
        if (
          event.defaultPrevented ||
          event.button !== 0 ||
          event.metaKey ||
          event.ctrlKey ||
          event.shiftKey ||
          event.altKey
        ) {
          return;
        }
        const target = event.target as Element | null;
        const anchor = target?.closest?.("a[href]") as HTMLAnchorElement | null;
        if (!anchor) {
          return;
        }
        if (anchor.target !== "_blank") {
          return;
        }
        try {
          const dest = new URL(anchor.href, window.location.href);
          if (
            (dest.protocol === "http:" || dest.protocol === "https:") &&
            !isAuthHost(dest.hostname)
          ) {
            event.preventDefault();
            window.location.assign(dest.toString());
          }
        } catch {
          // Ignore malformed links
        }
      },
      true,
    );
  }

  function installSpaWatcher(): void {
    const onUrlMaybeChanged = () => {
      const current = window.location.href;
      if (current !== lastUrl) {
        lastUrl = current;
        syncPureModeStyle();
        syncMemorySaver();
      }
    };
    const onPeriodicCheck = () => {
      if (document.hidden) {
        return;
      }
      onUrlMaybeChanged();
      if (!memorySaverEnabled || !pureModeEnabled) {
        return;
      }
      const adapter = getActiveAdapter();
      const watch = isWatchPage(lastUrl, adapter);
      if (watch) {
        syncMemorySaver(adapter, watch);
      }
    };

    const origPushState = history.pushState.bind(history);
    history.pushState = function (...args) {
      origPushState(...args);
      onUrlMaybeChanged();
    };

    const origReplaceState = history.replaceState.bind(history);
    history.replaceState = function (...args) {
      origReplaceState(...args);
      onUrlMaybeChanged();
    };

    window.addEventListener("popstate", onUrlMaybeChanged);
    window.addEventListener("hashchange", onUrlMaybeChanged);
    window.addEventListener("yt-navigate-finish", onUrlMaybeChanged);
    document.addEventListener("visibilitychange", () => {
      if (!document.hidden) {
        onPeriodicCheck();
      }
    });
    window.setInterval(onPeriodicCheck, 800);
  }

  const bridge: GhostTvBridge = {
    version: "0.8.0",
    setPureMode(enabled: boolean, silent = false) {
      pureModeEnabled = enabled;
      window.__GHOST_TV_PURE_PREF__ = enabled;
      syncPureModeStyle();
      syncMemorySaver();
      if (!silent) {
        showToast(
          enabled
            ? pickText("纯净小电视：已开启", "Pure TV: On")
            : pickText("浏览模式：已开启", "Browse Mode: On"),
        );
      }
      return pureModeEnabled;
    },
    setMemorySaver(enabled: boolean, silent = false) {
      memorySaverEnabled = Boolean(enabled);
      window.__GHOST_TV_MEMORY_SAVER__ = memorySaverEnabled;
      syncMemorySaver();
      if (!silent) {
        showToast(
          memorySaverEnabled
            ? pickText("省内存模式：已开启", "Memory Saver: On")
            : pickText("省内存模式：已关闭", "Memory Saver: Off"),
        );
      }
      return memorySaverEnabled;
    },
    setLocale(locale: string) {
      activeLocale = locale === "en-US" ? "en-US" : "zh-CN";
      window.__GHOST_TV_LOCALE__ = activeLocale;
    },
    togglePureMode() {
      return this.setPureMode(!pureModeEnabled);
    },
    playPause() {
      const video = findPrimaryVideo();
      if (!video) {
        showToast(pickText("未检测到视频", "No video detected"));
        return false;
      }
      window.__GHOST_TV_BOSS_PAUSED__ = false;
      if (video.paused) {
        void video.play()?.catch?.(() => undefined);
        showToast(pickText("已继续播放", "Resumed"));
      } else {
        video.pause();
        showToast(pickText("已暂停", "Paused"));
      }
      return true;
    },
    seek(deltaSeconds: number) {
      const video = findPrimaryVideo();
      if (!video) {
        showToast(pickText("未检测到视频", "No video detected"));
        return null;
      }
      const duration = Number.isFinite(video.duration)
        ? video.duration
        : Number.MAX_SAFE_INTEGER;
      const nextTime = Math.max(
        0,
        Math.min(duration, video.currentTime + deltaSeconds),
      );
      video.currentTime = nextTime;
      const sign = deltaSeconds >= 0 ? "+" : "";
      showToast(
        pickText(`进度 ${sign}${deltaSeconds}秒`, `Seek ${sign}${deltaSeconds}s`),
      );
      return nextTime;
    },
    seekTo(seconds: number) {
      if (seekRetryTimer !== null) {
        window.clearTimeout(seekRetryTimer);
        seekRetryTimer = null;
      }
      if (!Number.isFinite(seconds)) {
        window.__GHOST_TV_PENDING_SEEK__ = null;
        return;
      }

      const target = Math.max(0, seconds);
      window.__GHOST_TV_PENDING_SEEK__ = target;
      let attempts = 0;

      const attemptSeek = () => {
        const video = findPrimaryVideo();
        if (video && video.readyState >= 1) {
          const bounded =
            Number.isFinite(video.duration) && video.duration > 0
              ? Math.min(video.duration, target)
              : target;
          video.currentTime = bounded;
          window.__GHOST_TV_PENDING_SEEK__ = null;
          seekRetryTimer = null;
          const stamp = formatSeekTimestamp(bounded);
          showToast(pickText(`已从 ${stamp} 续播`, `Resumed at ${stamp}`));
          return;
        }
        attempts += 1;
        if (attempts >= SEEK_MAX_ATTEMPTS) {
          window.__GHOST_TV_PENDING_SEEK__ = null;
          seekRetryTimer = null;
          return;
        }
        seekRetryTimer = window.setTimeout(attemptSeek, SEEK_RETRY_INTERVAL_MS);
      };

      attemptSeek();
    },
    pauseOnly() {
      const video = findPrimaryVideo();
      if (video && !video.paused && !video.ended) {
        video.pause();
      }
      window.__GHOST_TV_BOSS_PAUSED__ = false;
    },
    pauseForBoss() {
      const video = findPrimaryVideo();
      if (video && !video.paused && !video.ended) {
        video.pause();
        window.__GHOST_TV_BOSS_PAUSED__ = true;
      }
    },
    resumeFromBoss() {
      if (window.__GHOST_TV_BOSS_PAUSED__ === true) {
        window.__GHOST_TV_BOSS_PAUSED__ = false;
        const video = findPrimaryVideo();
        if (video) {
          void video.play()?.catch?.(() => undefined);
        }
      }
    },
    adjustVolume(delta: number) {
      const video = findPrimaryVideo();
      if (!video) {
        showToast(pickText("未检测到视频", "No video detected"));
        return null;
      }
      const next = stepVolume(video.volume, delta);
      video.volume = next;
      if (next > 0 && video.muted) {
        video.muted = false;
      }
      const pct = Math.round(next * 100);
      showToast(pickText(`音量 ${pct}%`, `Volume ${pct}%`));
      return next;
    },
    toggleMute() {
      const video = findPrimaryVideo();
      if (!video) {
        showToast(pickText("未检测到视频", "No video detected"));
        return null;
      }
      video.muted = !video.muted;
      showToast(
        video.muted
          ? pickText("已静音", "Muted")
          : pickText("已取消静音", "Unmuted"),
      );
      return video.muted;
    },
    cyclePlaybackRate() {
      const video = findPrimaryVideo();
      if (!video) {
        showToast(pickText("未检测到视频", "No video detected"));
        return null;
      }
      if (video.duration === Infinity) {
        showToast(
          pickText("直播暂不支持调倍速", "Speed unavailable on live streams"),
        );
        return null;
      }
      const next = nextPlaybackRate(video.playbackRate);
      video.playbackRate = next;
      const label = formatPlaybackRate(next);
      showToast(pickText(`倍速 ${label}`, `Speed ${label}`));
      return next;
    },
    setPlaybackRate(rate: number) {
      const video = findPrimaryVideo();
      if (!video) {
        showToast(pickText("未检测到视频", "No video detected"));
        return null;
      }
      if (video.duration === Infinity) {
        showToast(
          pickText("直播暂不支持调倍速", "Speed unavailable on live streams"),
        );
        return null;
      }
      const next = clampPlaybackRate(rate);
      video.playbackRate = next;
      const label = formatPlaybackRate(next);
      showToast(pickText(`倍速 ${label}`, `Speed ${label}`));
      return next;
    },
    toggleDanmaku() {
      const adapter = getActiveAdapter();
      const selectors = adapter.danmakuToggleSelectors ?? [];
      for (const selector of selectors) {
        const el = document.querySelector<HTMLElement>(selector);
        if (el) {
          el.click();
          showToast(pickText("已切换弹幕", "Danmaku toggled"));
          return true;
        }
      }
      showToast(pickText("当前页面无弹幕开关", "No danmaku toggle on this page"));
      return false;
    },
    showToast,
    getState() {
      const adapter = getActiveAdapter();
      const video = findPrimaryVideo();
      return {
        adapterId: adapter.id,
        isWatchPage: isWatchPage(window.location.href, adapter),
        pureMode: pureModeEnabled,
        memorySaver: memorySaverEnabled,
        paused: video ? video.paused : null,
        muted: video ? video.muted : null,
        volume: video ? video.volume : null,
        playbackRate: video ? video.playbackRate : null,
      };
    },
  };

  window.__GHOST_TV__ = bridge;

  const bootstrap = () => {
    syncPureModeStyle();
    syncMemorySaver();
    installSameTabLinkInterceptor();
    installSpaWatcher();
    if (
      seekRetryTimer === null &&
      typeof window.__GHOST_TV_PENDING_SEEK__ === "number"
    ) {
      const pendingSeek = window.__GHOST_TV_PENDING_SEEK__;
      window.__GHOST_TV_PENDING_SEEK__ = null;
      bridge.seekTo(pendingSeek);
    }
  };

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", bootstrap, { once: true });
  } else {
    bootstrap();
  }
}

initGhostTvBridge();
