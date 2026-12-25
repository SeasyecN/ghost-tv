(() => {
  if (window.__GHOSTTV_COMPANION_LOADED__) {
    return;
  }
  window.__GHOSTTV_COMPANION_LOADED__ = true;

  const PILL_HOST_ID = "ghosttv-companion-pill-host";
  const CLICK_THROTTLE_MS = 1200;
  const VIDEO_SELECTORS = [
    ".bpx-player-video-wrap video",
    "#bilibili-player video",
    "#live-player video",
    "#movie_player video.html5-main-video",
    "ytd-player video",
    ".video-player__container video",
    "#__h5player video",
    ".layout-Player-video video",
    "#js-player-video video",
    "#hy-video",
    "#player-video video",
    "#liveRoomObj video",
    '[data-e2e="feed-active-video"] video',
    ".xgplayer video",
    ".douyin-player video",
    "#video-player",
    '[data-testid="video-player"] video',
    "#video-holder video",
    ".videoPlayerContainer video",
    "video.htmlvideoplayer",
    '[class*="VideoPlayer-"] video',
    '[class*="FullPlayer-"] video',
  ];

  let savedPauseSource = true;
  let savedSyncCookies = true;
  let activeVideoEl = null;
  let pendingRequestId = null;
  let lastClickAt = 0;
  let sendingInFlight = false;

  function syncStoredSettings() {
    if (!chrome?.storage?.local) return;
    try {
      chrome.storage.local.get(
        { pauseSource: true, syncCookies: true },
        (result) => {
          if (chrome.runtime?.lastError) return;
          savedPauseSource = result.pauseSource !== false;
          savedSyncCookies = result.syncCookies !== false;
        }
      );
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

  function pauseSourceVideo() {
    const video = activeVideoEl || findPrimaryVideo();
    if (video && !video.paused) {
      try {
        video.pause();
      } catch {
        // Ignore playback pause errors
      }
    }
  }

  function buildGhostUrl(targetUrl, seconds, autoGhost, requestId) {
    const safeSeconds =
      Number.isFinite(seconds) && seconds > 0 ? Math.floor(seconds) : 0;
    const ghostFlag = autoGhost ? 1 : 0;
    const ridParam = requestId ? `&rid=${encodeURIComponent(requestId)}` : "";
    return `ghosttv://play?url=${encodeURIComponent(targetUrl)}&t=${safeSeconds}&ghost=${ghostFlag}${ridParam}`;
  }

  function launchGhostProtocol(ghostUrl) {
    try {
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
      return true;
    } catch {
      return false;
    }
  }

  function prepareVideoPayload({ url } = {}) {
    const hasCustomUrl = typeof url === "string" && url.length > 0;
    const targetUrl = hasCustomUrl ? url : window.location.href;
    const video = hasCustomUrl ? null : findPrimaryVideo();
    const seconds = hasCustomUrl ? 0 : getVideoTimestamp(video);
    if (!hasCustomUrl) {
      activeVideoEl = video;
    }
    return { ok: true, url: targetUrl, seconds };
  }

  function sendViaBackground({
    url,
    autoGhost = true,
    pauseSource = true,
    syncCookies = savedSyncCookies,
  } = {}) {
    const prepared = prepareVideoPayload({ url });
    const fallbackUrl = buildGhostUrl(prepared.url, prepared.seconds, autoGhost);

    return new Promise((resolve) => {
      try {
        chrome.runtime.sendMessage(
          {
            type: "GHOSTTV_HANDOFF",
            url: prepared.url,
            t: prepared.seconds,
            autoGhost,
            pauseSource,
            syncCookies,
            allowTabFallback: false,
          },
          (response) => {
            if (chrome.runtime?.lastError || !response) {
              resolve({ ok: false, error: "extension_error" });
              return;
            }
            if (!response.ok) {
              resolve(response);
              return;
            }
            if (response.mode === "loopback") {
              pendingRequestId = null;
              if (pauseSource) {
                pauseSourceVideo();
              }
              resolve({
                ok: true,
                mode: "loopback",
                seconds: prepared.seconds,
                cookiesApplied: response.cookiesApplied || 0,
                cookiesRejected: response.cookiesRejected || 0,
                cookiesFailed: response.cookiesFailed || 0,
              });
              return;
            }
            // Cold-start URI fallback: keep original video playing until confirmed ACK arrives.
            pendingRequestId = response.requestId || null;
            const launched = launchGhostProtocol(
              response.ghostUrl || fallbackUrl
            );
            resolve({
              ok: true,
              mode: "deeplink",
              pendingConfirm: true,
              launched,
              seconds: prepared.seconds,
            });
          }
        );
      } catch {
        resolve({ ok: false, error: "extension_error" });
      }
    });
  }

  let pillHost = null;
  let pillButton = null;
  let feedbackTimer = null;

  function showPillFeedback(text, stateClass = "sent", resetMs = 1800) {
    if (!pillButton) return;
    if (feedbackTimer) {
      window.clearTimeout(feedbackTimer);
      feedbackTimer = null;
    }
    pillButton.classList.remove("sent", "warn", "err");
    if (stateClass) {
      pillButton.classList.add(stateClass);
    }
    pillButton.textContent = text;
    if (resetMs > 0) {
      feedbackTimer = window.setTimeout(() => {
        if (pillButton) {
          pillButton.classList.remove("sent", "warn", "err");
          pillButton.textContent = "👻 摸鱼";
        }
      }, resetMs);
    }
  }

  chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
    if (!message || typeof message.type !== "string") {
      return false;
    }
    if (message.type === "GHOSTTV_PREPARE") {
      const prepared = prepareVideoPayload({ url: message.url });
      sendResponse(prepared);
      return false;
    }
    if (message.type === "GHOSTTV_HANDOFF_CONFIRMED") {
      if (
        !pendingRequestId ||
        !message.requestId ||
        message.requestId === pendingRequestId
      ) {
        pendingRequestId = null;
        if (message.pauseSource !== false && savedPauseSource) {
          pauseSourceVideo();
        }
        if ((message.cookiesFailed || 0) > 0) {
          showPillFeedback("⚠ 部分Cookie失败", "warn", 2600);
        } else {
          showPillFeedback("✓ 已直连", "sent", 1800);
        }
      }
      sendResponse({ ok: true });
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

    // Twitch (VODs & live channels on main/mobile site only, excluding help/id subdomains)
    if (host === "twitch.tv" || host === "www.twitch.tv" || host === "m.twitch.tv") {
      if (
        /^\/(directory|downloads|settings|search|inventory|drops|subscriptions|wallet|turbo|p|jobs|login|signup)(\/|$)/i.test(
          path
        )
      ) {
        return false;
      }
      return (
        /^\/videos\/\d+/i.test(path) || /^\/[A-Za-z0-9_]{2,32}\/?$/.test(path)
      );
    }

    // Douyu (live rooms, topic rooms with numeric rid, and VOD show pages)
    if (host === "v.douyu.com") {
      return /^\/show\/[A-Za-z0-9_-]+\/?$/.test(path);
    }
    if (host === "douyu.com" || host === "www.douyu.com" || host === "m.douyu.com") {
      if (/^\/\d+\/?$/.test(path)) {
        return true;
      }
      return (
        /^\/topic\/[A-Za-z0-9_-]+\/?$/.test(path) &&
        /^\d+$/.test(parsed.searchParams.get("rid") || "")
      );
    }

    // Huya (live rooms, excluding directory/help/account routes)
    if (host === "huya.com" || host === "www.huya.com" || host === "m.huya.com") {
      const match = path.match(/^\/([A-Za-z0-9_-]{2,32})\/?$/);
      if (!match) {
        return false;
      }
      return !/^(g|l|v|search|video|download|myfollow|rank|cache|zt|match|live|i|about|help|login|register|udb|pc|app|api|static|images)$/i.test(
        match[1]
      );
    }

    // Douyin (videos, notes, modal_id overlays, and live rooms)
    if (host === "live.douyin.com") {
      return /^\/\d+\/?$/.test(path);
    }
    if (host === "douyin.com" || host === "www.douyin.com") {
      if (/^\/(?:video|note)\/\d+\/?$/.test(path)) {
        return true;
      }
      return /^\d+$/.test(parsed.searchParams.get("modal_id") || "");
    }

    // Kick (live channels and VODs, excluding browse/help/account routes)
    if (host === "kick.com" || host === "www.kick.com") {
      const excluded =
        /^(browse|categories|search|following|subscriptions|settings|dashboard|terms|privacy|community-guidelines|help|about|careers|login|signup|drops|clips|mobile)$/i;
      if (/^\/video\/[A-Za-z0-9_-]+\/?$/i.test(path)) {
        return true;
      }
      const vodMatch = path.match(
        /^\/([A-Za-z0-9_-]{2,32})\/videos\/[A-Za-z0-9_-]+\/?$/i
      );
      if (vodMatch) {
        return !excluded.test(vodMatch[1]);
      }
      const chanMatch = path.match(/^\/([A-Za-z0-9_-]{2,32})\/?$/);
      if (!chanMatch) {
        return false;
      }
      return !excluded.test(chanMatch[1]);
    }

    // Plex hosted web app (self-hosted instances use popup/bookmarklet activeTab)
    if (host === "app.plex.tv") {
      return /^#!?\/(?:video|player|server\/[^/]+\/play)(?:\/|\?|$)/i.test(
        parsed.hash
      );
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
      host.endsWith(".twitch.tv") ||
      host === "douyu.com" ||
      host.endsWith(".douyu.com") ||
      host === "huya.com" ||
      host.endsWith(".huya.com") ||
      host === "douyin.com" ||
      host.endsWith(".douyin.com") ||
      host === "kick.com" ||
      host.endsWith(".kick.com") ||
      host === "app.plex.tv"
    );
  }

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

    // Closed Shadow DOM prevents page scripts from inspecting or synthesizing clicks on our button.
    const shadow = pillHost.attachShadow({ mode: "closed" });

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
      .ghosttv-pill.warn {
        opacity: 1;
        border-color: rgba(245, 158, 11, 0.9);
        background: rgba(120, 53, 15, 0.92);
      }
      .ghosttv-pill.err {
        opacity: 1;
        border-color: rgba(244, 63, 94, 0.9);
        background: rgba(136, 19, 55, 0.92);
      }
    `;

    pillButton = document.createElement("button");
    pillButton.type = "button";
    pillButton.className = "ghosttv-pill";
    pillButton.textContent = "👻 摸鱼";
    pillButton.title = "发送到 GhostTV 穿透播放（直连确认后自动暂停原视频）";

    pillButton.addEventListener("click", (event) => {
      // Strictly reject synthetic/untrusted clicks triggered by page scripts.
      if (!event.isTrusted) {
        return;
      }
      event.preventDefault();
      event.stopPropagation();

      const now = Date.now();
      if (sendingInFlight || now - lastClickAt < CLICK_THROTTLE_MS) {
        return;
      }
      lastClickAt = now;
      sendingInFlight = true;

      showPillFeedback("⏳ 连接中", "sent", 0);

      void sendViaBackground({
        autoGhost: true,
        pauseSource: savedPauseSource,
        syncCookies: savedSyncCookies,
      })
        .then((result) => {
          if (!result || !result.ok) {
            const err = result && result.error;
            if (err === "unpaired") {
              showPillFeedback("🔑 请先配对", "warn", 2600);
            } else if (err === "pairing_mismatch") {
              showPillFeedback("⚠ 身份校验失败", "err", 2800);
            } else if (err === "superseded") {
              showPillFeedback("👻 摸鱼", "", 0);
            } else {
              showPillFeedback("✕ 发送失败", "err", 2400);
            }
            return;
          }
          if (result.mode === "loopback") {
            if ((result.cookiesFailed || 0) > 0) {
              showPillFeedback("⚠ 部分Cookie失败", "warn", 2600);
            } else {
              showPillFeedback("✓ 已直连", "sent", 1600);
            }
          } else {
            showPillFeedback("⏳ 待确认启动", "warn", 2800);
          }
        })
        .finally(() => {
          sendingInFlight = false;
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
