(() => {
  if (window.__GHOSTTV_COMPANION_LOADED__) {
    return;
  }
  window.__GHOSTTV_COMPANION_LOADED__ = true;

  const PILL_HOST_ID = "ghosttv-companion-pill-host";
  const VIDEO_SELECTORS = [
    ".bpx-player-video-wrap video",
    "#bilibili-player video",
    "#live-player video",
    "#movie_player video.html5-main-video",
    "ytd-player video",
    ".video-player__container video",
  ];

  // Cached synchronously so fallback protocol navigation stays responsive.
  let savedPauseSource = true;
  let savedSyncCookies = true;

  function syncStoredSettings() {
    if (!chrome?.storage?.local) return;
    try {
      chrome.storage.local.get({ pauseSource: true, syncCookies: true }, (result) => {
        if (chrome.runtime?.lastError) return;
        savedPauseSource = result.pauseSource !== false;
        savedSyncCookies = result.syncCookies !== false;
      });
    } catch {
      // Ignore storage access errors in restricted frames
    }
  }

  if (chrome?.storage?.onChanged) {
    chrome.storage.onChanged.addListener((changes, areaName) => {
      if (areaName !== "local") return;
      if (Object.prototype.hasOwnProperty.call(changes, "pauseSource")) {
        savedPauseSource = changes.pauseSource.newValue !== false;
      }
      if (Object.prototype.hasOwnProperty.call(changes, "syncCookies")) {
        savedSyncCookies = changes.syncCookies.newValue !== false;
      }
    });
  }

  function findPrimaryVideo() {
    for (const selector of VIDEO_SELECTORS) {
      const candidate = document.querySelector(selector);
      if (candidate instanceof HTMLVideoElement) {
        return candidate;
      }
    }

    const videos = Array.from(document.querySelectorAll("video"));
    if (videos.length === 0) return null;

    let bestVideo = null;
    let bestScore = -1;
    for (const video of videos) {
      const rect = video.getBoundingClientRect();
      const area = Math.max(0, rect.width) * Math.max(0, rect.height);
      const playingBonus = !video.paused && !video.ended ? 1_000_000 : 0;
      const readyBonus = video.readyState > 0 ? 10_000 : 0;
      const score = playingBonus + readyBonus + area;
      if (score > bestScore) {
        bestScore = score;
        bestVideo = video;
      }
    }
    return bestVideo;
  }

  function getVideoTimestamp(video) {
    if (!video) return 0;
    if (video.duration === Infinity) return 0;
    const raw = Number(video.currentTime);
    return Number.isFinite(raw) && raw > 0 ? Math.floor(raw) : 0;
  }

  function buildGhostUrl(targetUrl, seconds, autoGhost) {
    const safeSeconds = Number.isFinite(seconds) && seconds > 0 ? Math.floor(seconds) : 0;
    const ghostFlag = autoGhost ? 1 : 0;
    return `ghosttv://play?url=${encodeURIComponent(targetUrl)}&t=${safeSeconds}&ghost=${ghostFlag}`;
  }

  function launchGhostProtocol(ghostUrl) {
    const anchor = document.createElement("a");
    anchor.href = ghostUrl;
    anchor.rel = "noopener noreferrer";
    anchor.style.display = "none";
    const mount = document.body || document.documentElement;
    if (mount) {
      mount.appendChild(anchor);
      anchor.click();
      anchor.remove();
    } else {
      window.location.href = ghostUrl;
    }
  }

  function prepareVideoPayload({ url, pauseSource = true } = {}) {
    const hasCustomUrl = typeof url === "string" && url.length > 0;
    const targetUrl = hasCustomUrl ? url : window.location.href;
    const video = hasCustomUrl ? null : findPrimaryVideo();
    const seconds = hasCustomUrl ? 0 : getVideoTimestamp(video);

    if (pauseSource && video && !video.paused) {
      try {
        video.pause();
      } catch {
        // Ignore playback pause errors
      }
    }

    return { ok: true, url: targetUrl, seconds };
  }

  function sendViaBackground({ url, autoGhost = true, pauseSource = true, syncCookies = savedSyncCookies } = {}) {
    const prepared = prepareVideoPayload({ url, pauseSource });
    const fallbackUrl = buildGhostUrl(prepared.url, prepared.seconds, autoGhost);

    return new Promise((resolve) => {
      try {
        chrome.runtime.sendMessage(
          {
            type: "GHOSTTV_HANDOFF",
            url: prepared.url,
            t: prepared.seconds,
            autoGhost,
            syncCookies,
            allowTabFallback: false,
          },
          (response) => {
            if (chrome.runtime?.lastError || !response || !response.ok) {
              launchGhostProtocol(fallbackUrl);
              resolve({ ok: true, mode: "deeplink", seconds: prepared.seconds });
              return;
            }
            if (response.mode === "deeplink") {
              launchGhostProtocol(response.ghostUrl || fallbackUrl);
              resolve({ ok: true, mode: "deeplink", seconds: prepared.seconds });
              return;
            }
            resolve({ ok: true, mode: "loopback", seconds: prepared.seconds });
          }
        );
      } catch {
        launchGhostProtocol(fallbackUrl);
        resolve({ ok: true, mode: "deeplink", seconds: prepared.seconds });
      }
    });
  }

  chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
    if (!message) {
      return false;
    }
    if (message.type === "GHOSTTV_PREPARE") {
      const prepared = prepareVideoPayload({
        url: message.url,
        pauseSource: message.pauseSource !== false,
      });
      sendResponse(prepared);
      return false;
    }
    if (message.type === "GHOSTTV_SEND") {
      sendViaBackground({
        url: message.url,
        autoGhost: message.autoGhost !== false,
        pauseSource: message.pauseSource !== false,
        syncCookies:
          typeof message.syncCookies === "boolean"
            ? message.syncCookies
            : savedSyncCookies,
      }).then((result) => sendResponse(result));
      return true;
    }
    return false;
  });

  function isSupportedWatchPage(href) {
    let parsed;
    try {
      parsed = new URL(href);
    } catch {
      return false;
    }

    const host = parsed.hostname.toLowerCase();
    const path = parsed.pathname;

    // Bilibili (videos, bangumi, lists, live rooms)
    if (host === "live.bilibili.com") {
      return /^\/(blanc\/)?\d+\/?$/.test(path);
    }
    if (host === "bilibili.com" || host.endsWith(".bilibili.com")) {
      if (host === "space.bilibili.com") return false;
      return (
        /^\/video\/(BV[0-9A-Za-z]+|av\d+)/i.test(path) ||
        /^\/bangumi\/play\/(ep|ss)\d+/i.test(path) ||
        /^\/list\//i.test(path)
      );
    }

    // YouTube (watch, live, shorts)
    if (host === "youtube.com" || host.endsWith(".youtube.com")) {
      return (
        /^\/watch/i.test(path) ||
        /^\/live\//i.test(path) ||
        /^\/shorts\//i.test(path)
      );
    }

    // Twitch (VODs & live channels)
    if (host === "twitch.tv" || host.endsWith(".twitch.tv")) {
      if (
        /^\/(directory|downloads|settings|search|inventory|drops|subscriptions|wallet|turbo|p|jobs|login|signup)(\/|$)/i.test(
          path
        )
      ) {
        return false;
      }
      return /^\/videos\/\d+/i.test(path) || /^\/[A-Za-z0-9_]{2,32}\/?$/.test(path);
    }

    return false;
  }

  function isSupportedSiteHost() {
    const host = window.location.hostname.toLowerCase();
    return (
      host === "bilibili.com" ||
      host.endsWith(".bilibili.com") ||
      host === "youtube.com" ||
      host.endsWith(".youtube.com") ||
      host === "twitch.tv" ||
      host.endsWith(".twitch.tv")
    );
  }

  let pillHost = null;
  let pillButton = null;
  let feedbackTimer = null;

  function mountPill() {
    if (pillHost && document.documentElement.contains(pillHost)) {
      pillHost.style.display = document.fullscreenElement ? "none" : "block";
      return;
    }

    pillHost = document.createElement("div");
    pillHost.id = PILL_HOST_ID;
    pillHost.style.cssText =
      "position:fixed;top:72px;right:16px;z-index:2147483645;pointer-events:auto;";
    if (document.fullscreenElement) {
      pillHost.style.display = "none";
    }

    const shadow = pillHost.attachShadow({ mode: "open" });

    const style = document.createElement("style");
    style.textContent = `
      :host {
        all: initial;
      }
      .ghosttv-pill {
        all: initial;
        box-sizing: border-box;
        display: inline-flex;
        align-items: center;
        gap: 5px;
        padding: 6px 12px;
        border-radius: 999px;
        border: 1px solid rgba(56, 189, 248, 0.34);
        background: rgba(11, 15, 26, 0.72);
        color: #f1f5f9;
        font-family: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
        font-size: 12px;
        font-weight: 600;
        line-height: 1;
        letter-spacing: 0.02em;
        cursor: pointer;
        user-select: none;
        opacity: 0.44;
        backdrop-filter: blur(10px);
        -webkit-backdrop-filter: blur(10px);
        box-shadow: 0 4px 14px rgba(0, 0, 0, 0.32);
        transition:
          opacity 160ms ease,
          transform 160ms ease,
          border-color 160ms ease,
          background 160ms ease,
          box-shadow 160ms ease;
      }
      .ghosttv-pill:hover,
      .ghosttv-pill:focus-visible {
        opacity: 1;
        transform: translateY(-1px);
        border-color: rgba(56, 189, 248, 0.82);
        background: linear-gradient(135deg, rgba(17, 24, 42, 0.94), rgba(34, 24, 58, 0.94));
        box-shadow: 0 6px 20px rgba(56, 189, 248, 0.28), 0 0 0 1px rgba(168, 85, 247, 0.25);
        outline: none;
      }
      .ghosttv-pill:active {
        transform: translateY(0) scale(0.97);
      }
      .ghosttv-pill.sent {
        opacity: 1;
        border-color: rgba(56, 189, 248, 0.92);
        background: linear-gradient(135deg, rgba(14, 116, 144, 0.92), rgba(107, 33, 168, 0.92));
      }
    `;

    pillButton = document.createElement("button");
    pillButton.type = "button";
    pillButton.className = "ghosttv-pill";
    pillButton.textContent = "👻 摸鱼";
    pillButton.title = "发送到 GhostTV 穿透播放（自动同步进度并暂停原视频）";

    pillButton.addEventListener("click", (event) => {
      event.preventDefault();
      event.stopPropagation();

      if (feedbackTimer) {
        window.clearTimeout(feedbackTimer);
      }
      pillButton.classList.add("sent");
      pillButton.textContent = "⏳ 连接中";

      void sendViaBackground({
        autoGhost: true,
        pauseSource: savedPauseSource,
        syncCookies: savedSyncCookies,
      }).then((result) => {
        if (!pillButton) return;
        pillButton.classList.add("sent");
        pillButton.textContent =
          result && result.mode === "loopback" ? "✓ 已直连" : "✓ 启动中";
        feedbackTimer = window.setTimeout(() => {
          if (pillButton) {
            pillButton.classList.remove("sent");
            pillButton.textContent = "👻 摸鱼";
          }
        }, 1600);
      });
    });

    shadow.appendChild(style);
    shadow.appendChild(pillButton);
    (document.body || document.documentElement).appendChild(pillHost);
  }

  function unmountPill() {
    if (feedbackTimer) {
      window.clearTimeout(feedbackTimer);
      feedbackTimer = null;
    }
    if (pillHost) {
      pillHost.remove();
      pillHost = null;
      pillButton = null;
    }
  }

  let lastCheckedHref = "";

  function syncWatchPill(force = false) {
    if (window.top !== window.self) return;
    const href = window.location.href;
    if (!force && href === lastCheckedHref) {
      return;
    }
    lastCheckedHref = href;

    if (isSupportedWatchPage(href)) {
      mountPill();
    } else {
      unmountPill();
    }
  }

  syncStoredSettings();

  if (isSupportedSiteHost() && window.top === window.self) {
    syncWatchPill(true);

    window.addEventListener("popstate", () => syncWatchPill(true));
    window.addEventListener("hashchange", () => syncWatchPill(true));
    window.addEventListener("yt-navigate-finish", () => syncWatchPill(true));
    window.addEventListener("yt-page-data-updated", () => syncWatchPill(true));
    document.addEventListener("fullscreenchange", () => {
      if (pillHost) {
        pillHost.style.display = document.fullscreenElement ? "none" : "block";
      }
    });

    // SPA fallback: isolated content scripts cannot hook main-world history.pushState directly.
    window.setInterval(() => syncWatchPill(false), 800);
  }
})();
