const MENU_ID = "ghosttv-send-page";
const HANDOFF_BASE_URL = "http://127.0.0.1:17892";
const HANDOFF_TIMEOUT_MS = 2500;
const HEALTH_TIMEOUT_MS = 900;
const COLD_START_DEADLINE_MS = 12000;
const COLD_START_INITIAL_DELAY_MS = 1000;
const COLD_START_RETRY_DELAY_MS = 600;
const MAX_COOKIES_PER_HANDOFF = 128;
const TOKEN_PATTERN = /^[A-Za-z0-9_-]{32,128}$/;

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

let activeHandoffSeq = 0;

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

chrome.runtime.onStartup.addListener(() => {
  registerContextMenu();
});

function bytesToHexLower(bytes) {
  let hex = "";
  for (let i = 0; i < bytes.length; i += 1) {
    hex += bytes[i].toString(16).padStart(2, "0");
  }
  return hex;
}

function randomHex(byteLength) {
  const bytes = new Uint8Array(byteLength);
  crypto.getRandomValues(bytes);
  return bytesToHexLower(bytes);
}

function constantTimeHexEqual(a, b) {
  if (typeof a !== "string" || typeof b !== "string" || a.length !== b.length) {
    return false;
  }
  let diff = 0;
  for (let i = 0; i < a.length; i += 1) {
    diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  }
  return diff === 0;
}

async function computeChallengeProof(token, nonce) {
  const enc = new TextEncoder();
  const key = await crypto.subtle.importKey(
    "raw",
    enc.encode(token),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"]
  );
  const sig = await crypto.subtle.sign(
    "HMAC",
    key,
    enc.encode(`ghosttv-handoff-v1:${nonce}`)
  );
  return bytesToHexLower(new Uint8Array(sig));
}

function isValidToken(token) {
  return typeof token === "string" && TOKEN_PATTERN.test(token.trim());
}

async function readBundledPairingToken() {
  try {
    const url = chrome.runtime.getURL("pairing.json");
    const res = await fetch(url, { cache: "no-store" });
    if (!res.ok) {
      return null;
    }
    const data = await res.json();
    if (data && isValidToken(data.token)) {
      return data.token.trim();
    }
    return null;
  } catch {
    return null;
  }
}

async function readManualPairingToken() {
  try {
    const result = await chrome.storage.local.get({ pairingToken: "" });
    if (isValidToken(result.pairingToken)) {
      return result.pairingToken.trim();
    }
    return null;
  } catch {
    return null;
  }
}

async function resolvePairingToken() {
  const manual = await readManualPairingToken();
  if (manual) {
    return { token: manual, source: "manual" };
  }
  const bundled = await readBundledPairingToken();
  if (bundled) {
    return { token: bundled, source: "bundled" };
  }
  return { token: null, source: "none" };
}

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
    const path =
      typeof cookie.path === "string" && cookie.path.startsWith("/")
        ? cookie.path
        : "/";
    const sameSite =
      typeof cookie.sameSite === "string" ? cookie.sameSite : "unspecified";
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
      if (
        !Number.isFinite(cookie.expirationDate) ||
        cookie.expirationDate <= nowSec
      ) {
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

function buildGhostUrl(targetUrl, seconds, autoGhost, requestId) {
  const safeSeconds =
    Number.isFinite(seconds) && seconds > 0 ? Math.floor(seconds) : 0;
  const ghostFlag = autoGhost ? 1 : 0;
  const ridParam = requestId ? `&rid=${encodeURIComponent(requestId)}` : "";
  return `ghosttv://play?url=${encodeURIComponent(targetUrl)}&t=${safeSeconds}&ghost=${ghostFlag}${ridParam}`;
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

/**
 * Verifies that the process listening on `127.0.0.1:17892` holds the same pairing token
 * BEFORE sending any session cookies.
 * Returns `{ state: "verified" | "unreachable" | "mismatch" }`.
 */
async function verifyServerIdentity(token, timeoutMs = HEALTH_TIMEOUT_MS) {
  const nonce = randomHex(16);
  let res;
  try {
    res = await fetchWithTimeout(
      `${HANDOFF_BASE_URL}/health?nonce=${encodeURIComponent(nonce)}`,
      { method: "GET", cache: "no-store" },
      timeoutMs
    );
  } catch {
    return { state: "unreachable" };
  }

  if (!res.ok) {
    return { state: "mismatch" };
  }

  let data;
  try {
    data = await res.json();
  } catch {
    return { state: "mismatch" };
  }

  if (!data || data.ok !== true || typeof data.proof !== "string") {
    return { state: "mismatch" };
  }

  try {
    const expected = await computeChallengeProof(token, nonce);
    if (constantTimeHexEqual(data.proof.toLowerCase(), expected)) {
      return { state: "verified" };
    }
    return { state: "mismatch" };
  } catch {
    return { state: "mismatch" };
  }
}

async function postHandoff(payload, token, timeoutMs = HANDOFF_TIMEOUT_MS) {
  try {
    const res = await fetchWithTimeout(
      `${HANDOFF_BASE_URL}/handoff`,
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "X-GhostTV-Token": token,
        },
        body: JSON.stringify(payload),
      },
      timeoutMs
    );
    let data = null;
    try {
      data = await res.json();
    } catch {
      data = null;
    }
    if (res.status === 401) {
      return { ok: false, unauthorized: true };
    }
    if (!res.ok || !data || data.ok !== true) {
      return { ok: false, status: res.status };
    }
    return {
      ok: true,
      duplicate: Boolean(data.duplicate),
      cookiesApplied: Number(data.cookiesApplied) || 0,
      cookiesRejected: Number(data.cookiesRejected) || 0,
      cookiesFailed: Number(data.cookiesFailed) || 0,
    };
  } catch {
    return { ok: false, networkError: true };
  }
}

function delay(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

async function notifyTabConfirmed(tabId, info) {
  if (typeof tabId !== "number") {
    return;
  }
  try {
    await chrome.tabs.sendMessage(tabId, {
      type: "GHOSTTV_HANDOFF_CONFIRMED",
      ...info,
    });
  } catch {
    // Tab may have navigated away or closed.
  }
}

function scheduleColdStartSessionSync({
  seq,
  tabId,
  payload,
  token,
  tokenSource,
  pauseSource,
}) {
  const deadline = Date.now() + COLD_START_DEADLINE_MS;

  (async () => {
    let activeToken = token;
    let firstWait = true;
    while (Date.now() < deadline) {
      const waitMs = firstWait
        ? COLD_START_INITIAL_DELAY_MS
        : COLD_START_RETRY_DELAY_MS;
      firstWait = false;
      const remaining = deadline - Date.now();
      if (remaining <= 0) {
        return;
      }
      await delay(Math.min(waitMs, remaining));
      if (seq !== activeHandoffSeq) {
        return;
      }

      if (tokenSource === "bundled") {
        const refreshed = await readBundledPairingToken();
        if (seq !== activeHandoffSeq) {
          return;
        }
        if (refreshed) {
          activeToken = refreshed;
        }
      }

      if (!activeToken) {
        return;
      }

      const verify = await verifyServerIdentity(activeToken, HEALTH_TIMEOUT_MS);
      if (seq !== activeHandoffSeq) {
        return;
      }
      if (verify.state === "mismatch") {
        // Never send cookies to an unverified listener on port 17892.
        return;
      }
      if (verify.state === "unreachable") {
        continue;
      }

      const postResult = await postHandoff(
        payload,
        activeToken,
        HANDOFF_TIMEOUT_MS
      );
      if (seq !== activeHandoffSeq) {
        return;
      }
      if (postResult.ok) {
        await notifyTabConfirmed(tabId, {
          requestId: payload.requestId,
          pauseSource,
          cookiesApplied: postResult.cookiesApplied,
          cookiesRejected: postResult.cookiesRejected,
          cookiesFailed: postResult.cookiesFailed,
        });
        return;
      }
      if (postResult.unauthorized) {
        return;
      }
      // On timeout / transient error, keep retrying until deadline or superseded.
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
  pauseSource,
  allowTabFallback = true,
}) {
  if (typeof url !== "string" || !/^https?:\/\//i.test(url)) {
    return { ok: false, error: "unsupported_url" };
  }

  const seq = ++activeHandoffSeq;
  const requestId = `req_${randomHex(12)}`;
  const stored = await getStoredSettings();
  if (seq !== activeHandoffSeq) {
    return { ok: false, error: "superseded" };
  }

  const shouldSyncCookies =
    typeof syncCookies === "boolean" ? syncCookies : stored.syncCookies;
  const shouldPauseSource =
    typeof pauseSource === "boolean" ? pauseSource : stored.pauseSource;
  const safeSeconds = Number.isFinite(t) && t > 0 ? Math.floor(t) : 0;

  let { token, source: tokenSource } = await resolvePairingToken();
  if (seq !== activeHandoffSeq) {
    return { ok: false, error: "superseded" };
  }

  // If pairing token is absent and cookies are requested, fail closed so cookies are never leaked.
  if (!token && shouldSyncCookies) {
    const allowedDomain = getAllowedCookieDomain(url);
    if (allowedDomain) {
      return {
        ok: false,
        error: "unpaired",
        ghostUrl: buildGhostUrl(url, safeSeconds, autoGhost !== false, requestId),
      };
    }
  }

  const cookies =
    shouldSyncCookies && token ? await collectSiteCookies(url) : [];
  if (seq !== activeHandoffSeq) {
    return { ok: false, error: "superseded" };
  }

  const payload = {
    url,
    t: safeSeconds,
    ghost: autoGhost !== false,
    requestId,
    cookies,
  };

  if (token) {
    let verify = await verifyServerIdentity(token, HEALTH_TIMEOUT_MS);
    if (seq !== activeHandoffSeq) {
      return { ok: false, error: "superseded" };
    }

    // If bundled extension rotated token via GhostTV Settings, reload pairing.json once.
    if (verify.state === "mismatch" && tokenSource === "bundled") {
      const refreshed = await readBundledPairingToken();
      if (seq !== activeHandoffSeq) {
        return { ok: false, error: "superseded" };
      }
      if (refreshed && refreshed !== token) {
        token = refreshed;
        verify = await verifyServerIdentity(token, HEALTH_TIMEOUT_MS);
        if (seq !== activeHandoffSeq) {
          return { ok: false, error: "superseded" };
        }
      }
    }

    if (verify.state === "mismatch") {
      return { ok: false, error: "pairing_mismatch" };
    }

    if (verify.state === "verified") {
      const postResult = await postHandoff(payload, token, HANDOFF_TIMEOUT_MS);
      if (seq !== activeHandoffSeq) {
        return { ok: false, error: "superseded" };
      }
      if (postResult.ok) {
        await notifyTabConfirmed(tabId, {
          requestId,
          pauseSource: shouldPauseSource,
          cookiesApplied: postResult.cookiesApplied,
          cookiesRejected: postResult.cookiesRejected,
          cookiesFailed: postResult.cookiesFailed,
        });
        return {
          ok: true,
          mode: "loopback",
          requestId,
          cookieCount: cookies.length,
          cookiesApplied: postResult.cookiesApplied,
          cookiesRejected: postResult.cookiesRejected,
          cookiesFailed: postResult.cookiesFailed,
          duplicate: postResult.duplicate,
        };
      }
      if (postResult.unauthorized) {
        return { ok: false, error: "pairing_mismatch" };
      }
    }
  }

  // Fallback to ghosttv:// cold start (never place cookies inside the URI).
  const ghostUrl = buildGhostUrl(url, safeSeconds, autoGhost !== false, requestId);
  if (seq !== activeHandoffSeq) {
    return { ok: false, error: "superseded" };
  }

  if (allowTabFallback && typeof tabId === "number") {
    try {
      await launchDirectInTab(tabId, ghostUrl);
    } catch {
      // Tab may be restricted or closed; caller still receives ghostUrl for manual trigger.
    }
  }

  // Poll until GhostTV starts up and completes authenticated ACK (even if cookies empty,
  // ACK allows content.js to pause the original video only after real handoff confirmation).
  if (token) {
    scheduleColdStartSessionSync({
      seq,
      tabId,
      payload,
      token,
      tokenSource,
      pauseSource: shouldPauseSource,
    });
  }

  return {
    ok: true,
    mode: "deeplink",
    pendingConfirm: true,
    requestId,
    ghostUrl,
    cookieCount: cookies.length,
  };
}

chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (!message || typeof message.type !== "string") {
    return false;
  }

  if (message.type === "GHOSTTV_GET_PAIRING_STATUS") {
    Promise.all([readManualPairingToken(), readBundledPairingToken()])
      .then(([manual, bundled]) => {
        sendResponse({
          paired: Boolean(manual || bundled),
          source: manual ? "manual" : bundled ? "bundled" : "none",
          hasBundled: Boolean(bundled),
        });
      })
      .catch(() => sendResponse({ paired: false, source: "none", hasBundled: false }));
    return true;
  }

  if (message.type === "GHOSTTV_SET_PAIRING_TOKEN") {
    const raw = typeof message.token === "string" ? message.token.trim() : "";
    if (!isValidToken(raw)) {
      sendResponse({ ok: false, error: "invalid_token" });
      return false;
    }
    chrome.storage.local
      .set({ pairingToken: raw })
      .then(() => sendResponse({ ok: true }))
      .catch(() => sendResponse({ ok: false, error: "storage_failed" }));
    return true;
  }

  if (message.type === "GHOSTTV_CLEAR_PAIRING_TOKEN") {
    chrome.storage.local
      .remove("pairingToken")
      .then(() => sendResponse({ ok: true }))
      .catch(() => sendResponse({ ok: false, error: "storage_failed" }));
    return true;
  }

  if (message.type !== "GHOSTTV_HANDOFF") {
    return false;
  }

  const senderTabId =
    sender.tab && typeof sender.tab.id === "number" ? sender.tab.id : undefined;
  const tabId = typeof message.tabId === "number" ? message.tabId : senderTabId;

  performHandoff({
    tabId,
    url: message.url,
    t: message.t,
    autoGhost: message.autoGhost !== false,
    syncCookies: message.syncCookies,
    pauseSource: message.pauseSource,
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
      pauseSource,
      allowTabFallback: true,
    });
  } catch {
    // Ignore restricted pages (e.g. chrome://, edge://, extension store pages)
  }
});
