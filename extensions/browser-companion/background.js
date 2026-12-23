const MENU_ID = "ghosttv-send-page";
const HANDOFF_BASE_URL = "http://127.0.0.1:17892";
const HANDOFF_TIMEOUT_MS = 400;
const HEALTH_TIMEOUT_MS = 350;
const COLD_START_FOLLOWUP_TIMEOUT_MS = 1500;
const MAX_COOKIES_PER_HANDOFF = 128;

const WHITELISTED_COOKIE_DOMAINS = [
  ".bilibili.com",
  ".youtube.com",
  ".twitch.tv",
];

// Auth-critical cookies sorted first in case a site ever exceeds MAX_COOKIES_PER_HANDOFF.
const PRIORITY_COOKIE_NAMES = new Set([
  "SESSDATA",
  "bili_jct",
  "DedeUserID",
  "DedeUserID__ckMd5",
  "buvid3",
  "buvid4",
  "sid",
  "LOGIN_INFO",
  "SID",
  "HSID",
  "SSID",
  "APISID",
  "SAPISID",
  "__Secure-1PSID",
  "__Secure-3PSID",
  "__Secure-1PAPISID",
  "__Secure-3PAPISID",
  "auth-token",
  "twilight-user",
  "persistent",
]);

let coldStartSyncSeq = 0;

function registerContextMenu() {
  chrome.contextMenus.removeAll(() => {
    chrome.contextMenus.create({
      id: MENU_ID,
      title: "用 GhostTV 悬浮播放",
      contexts: ["page", "video", "link"],
    });
  });
}

chrome.runtime.onInstalled.addListener(() => {
  registerContextMenu();
});

function getAllowedCookieDomain(rawUrl) {
  let parsed;
  try {
    parsed = new URL(rawUrl);
  } catch {
    return null;
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    return null;
  }
  const host = parsed.hostname.toLowerCase();
  for (const root of WHITELISTED_COOKIE_DOMAINS) {
    const bare = root.slice(1);
    if (host === bare || host.endsWith(root)) {
      return root;
    }
  }
  return null;
}

function isCookieDomainAllowed(cookieDomain, allowedRoot) {
  if (typeof cookieDomain !== "string" || !allowedRoot) {
    return false;
  }
  const lower = cookieDomain.trim().toLowerCase();
  if (!lower || lower.startsWith("..") || lower.endsWith(".")) {
    return false;
  }
  const bare = lower.startsWith(".") ? lower.slice(1) : lower;
  const allowedBare = allowedRoot.slice(1);
  return bare === allowedBare || bare.endsWith(allowedRoot);
}

async function collectSiteCookies(targetUrl) {
  const allowedRoot = getAllowedCookieDomain(targetUrl);
  if (!allowedRoot || !chrome.cookies?.getAll) {
    return [];
  }

  const allowedBare = allowedRoot.slice(1);
  let rawCookies = [];
  try {
    rawCookies = await chrome.cookies.getAll({ domain: allowedBare });
  } catch {
    return [];
  }

  const nowSec = Date.now() / 1000;
  const sanitized = [];

  for (const cookie of rawCookies) {
    if (!cookie || typeof cookie.name !== "string" || !cookie.name) {
      continue;
    }
    if (typeof cookie.value !== "string") {
      continue;
    }
    if (!isCookieDomainAllowed(cookie.domain, allowedRoot)) {
      continue;
    }
    const path = typeof cookie.path === "string" && cookie.path.startsWith("/") ? cookie.path : "/";
    const sameSite = typeof cookie.sameSite === "string" ? cookie.sameSite : "unspecified";
    const secure = Boolean(cookie.secure);
    if (sameSite === "no_restriction" && !secure) {
      continue;
    }

    const entry = {
      name: cookie.name,
      value: cookie.value,
      domain: cookie.domain.trim().toLowerCase(),
      path,
      secure,
      httpOnly: Boolean(cookie.httpOnly),
      sameSite,
    };

    if (typeof cookie.expirationDate === "number") {
      if (!Number.isFinite(cookie.expirationDate) || cookie.expirationDate <= nowSec) {
        continue;
      }
      entry.expirationDate = cookie.expirationDate;
    }

    sanitized.push(entry);
  }

  sanitized.sort((a, b) => {
    const ap = PRIORITY_COOKIE_NAMES.has(a.name) ? 0 : 1;
    const bp = PRIORITY_COOKIE_NAMES.has(b.name) ? 0 : 1;
    return ap - bp;
  });

  return sanitized.slice(0, MAX_COOKIES_PER_HANDOFF);
}

function buildGhostUrl(targetUrl, seconds, autoGhost) {
  const safeSeconds = Number.isFinite(seconds) && seconds > 0 ? Math.floor(seconds) : 0;
  const ghostFlag = autoGhost ? 1 : 0;
  return `ghosttv://play?url=${encodeURIComponent(targetUrl)}&t=${safeSeconds}&ghost=${ghostFlag}`;
}

async function fetchWithTimeout(url, init, timeoutMs) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    return await fetch(url, { ...init, signal: controller.signal });
  } finally {
    clearTimeout(timer);
  }
}

async function postHandoff(payload, timeoutMs = HANDOFF_TIMEOUT_MS) {
  try {
    const res = await fetchWithTimeout(
      `${HANDOFF_BASE_URL}/handoff`,
      {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      },
      timeoutMs
    );
    return res.ok;
  } catch {
    return false;
  }
}

async function probeHealth(timeoutMs = HEALTH_TIMEOUT_MS) {
  try {
    const res = await fetchWithTimeout(`${HANDOFF_BASE_URL}/health`, { method: "GET" }, timeoutMs);
    return res.ok;
  } catch {
    return false;
  }
}

function delay(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function scheduleColdStartSessionSync(payload) {
  if (!payload.cookies || payload.cookies.length === 0) {
    return;
  }
  const seq = ++coldStartSyncSeq;
  // Poll between 1.5s and 4.0s after cold-starting GhostTV via ghosttv://.
  const waitScheduleMs = [1500, 500, 500, 500, 500, 500];

  (async () => {
    for (const waitMs of waitScheduleMs) {
      await delay(waitMs);
      if (seq !== coldStartSyncSeq) {
        return;
      }
      const ready = await probeHealth(HEALTH_TIMEOUT_MS);
      if (seq !== coldStartSyncSeq) {
        return;
      }
      if (ready) {
        await postHandoff(payload, COLD_START_FOLLOWUP_TIMEOUT_MS);
        return;
      }
    }
  })();
}

async function getStoredSettings() {
  try {
    const result = await chrome.storage.local.get({
      pauseSource: true,
      syncCookies: true,
    });
    return {
      pauseSource: result.pauseSource !== false,
      syncCookies: result.syncCookies !== false,
    };
  } catch {
    return { pauseSource: true, syncCookies: true };
  }
}

async function sendToTab(tabId, payload) {
  try {
    return await chrome.tabs.sendMessage(tabId, payload);
  } catch {
    await chrome.scripting.executeScript({
      target: { tabId },
      files: ["content.js"],
    });
    return await chrome.tabs.sendMessage(tabId, payload);
  }
}

async function launchDirectInTab(tabId, ghostUrl) {
  await chrome.scripting.executeScript({
    target: { tabId },
    args: [ghostUrl],
    func: (url) => {
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.rel = "noopener noreferrer";
      anchor.style.display = "none";
      const mount = document.body || document.documentElement;
      if (mount) {
        mount.appendChild(anchor);
        anchor.click();
        anchor.remove();
      } else {
        window.location.href = url;
      }
    },
  });
}

async function performHandoff({
  tabId,
  url,
  t = 0,
  autoGhost = true,
  syncCookies,
  allowTabFallback = true,
}) {
  if (typeof url !== "string" || !/^https?:\/\//i.test(url)) {
    return { ok: false, error: "unsupported_url" };
  }

  const stored = await getStoredSettings();
  const shouldSyncCookies =
    typeof syncCookies === "boolean" ? syncCookies : stored.syncCookies;
  const safeSeconds = Number.isFinite(t) && t > 0 ? Math.floor(t) : 0;
  const cookies = shouldSyncCookies ? await collectSiteCookies(url) : [];

  const payload = {
    url,
    t: safeSeconds,
    ghost: autoGhost !== false,
    cookies,
  };

  // Cancel any stale cold-start sync if user triggers a new video immediately.
  coldStartSyncSeq += 1;

  const loopbackOk = await postHandoff(payload, HANDOFF_TIMEOUT_MS);
  if (loopbackOk) {
    return { ok: true, mode: "loopback", cookieCount: cookies.length };
  }

  // Fallback to ghosttv:// cold start (never place cookies inside the URI).
  const ghostUrl = buildGhostUrl(url, safeSeconds, autoGhost !== false);
  if (allowTabFallback && typeof tabId === "number") {
    try {
      await launchDirectInTab(tabId, ghostUrl);
    } catch {
      // Tab may be restricted or closed; return ghostUrl to caller.
    }
  }

  scheduleColdStartSessionSync(payload);
  return { ok: true, mode: "deeplink", ghostUrl, cookieCount: cookies.length };
}

chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (!message || message.type !== "GHOSTTV_HANDOFF") {
    return false;
  }

  const senderTabId = sender.tab && typeof sender.tab.id === "number" ? sender.tab.id : undefined;
  const tabId = typeof message.tabId === "number" ? message.tabId : senderTabId;

  performHandoff({
    tabId,
    url: message.url,
    t: message.t,
    autoGhost: message.autoGhost !== false,
    syncCookies: message.syncCookies,
    allowTabFallback: message.allowTabFallback !== false,
  })
    .then((result) => sendResponse(result))
    .catch(() => sendResponse({ ok: false, error: "handoff_failed" }));

  return true;
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (info.menuItemId !== MENU_ID || !tab || typeof tab.id !== "number") {
    return;
  }

  try {
    if (info.linkUrl && /^https?:\/\//i.test(info.linkUrl)) {
      await performHandoff({
        tabId: tab.id,
        url: info.linkUrl,
        t: 0,
        autoGhost: true,
        allowTabFallback: true,
      });
      return;
    }

    if (!tab.url || !/^https?:\/\//i.test(tab.url)) {
      return;
    }

    const { pauseSource, syncCookies } = await getStoredSettings();
    let targetUrl = tab.url;
    let seconds = 0;

    try {
      const prepared = await sendToTab(tab.id, {
        type: "GHOSTTV_PREPARE",
        pauseSource,
      });
      if (prepared && typeof prepared.url === "string") {
        targetUrl = prepared.url;
      }
      if (prepared && Number.isFinite(prepared.seconds)) {
        seconds = prepared.seconds;
      }
    } catch {
      // Restricted frame or script injection unavailable; proceed with tab URL.
    }

    await performHandoff({
      tabId: tab.id,
      url: targetUrl,
      t: seconds,
      autoGhost: true,
      syncCookies,
      allowTabFallback: true,
    });
  } catch {
    // Ignore restricted pages (e.g. chrome://, edge://, extension store pages)
  }
});
