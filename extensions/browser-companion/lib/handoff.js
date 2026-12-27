import {
  HANDOFF_BASE_URL,
  HEALTH_TIMEOUT_MS,
  fetchWithTimeout,
  randomHex,
  readBundledPairingToken,
  resolvePairingToken,
  verifyServerIdentity,
} from "./pairing.js";

const HANDOFF_TIMEOUT_MS = 2500;
const COLD_START_DEADLINE_MS = 12000;
const COLD_START_INITIAL_DELAY_MS = 1000;
const COLD_START_RETRY_DELAY_MS = 600;
const MAX_COOKIES_PER_HANDOFF = 128;

const WHITELISTED_COOKIE_DOMAINS = [
  ".bilibili.com",
  ".youtube.com",
  ".twitch.tv",
  ".huya.com",
  ".douyu.com",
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
  "yyuid",
  "udb_uid",
  "udb_n",
  "udb_oar",
  "udb_biztoken",
  "huya_ua",
  "u",
  "u_login",
  "acf_auth",
  "acf_uid",
  "acf_ltkid",
  "acf_stk",
  "acf_username",
  "acf_biz",
  "acf_ct",
  "acf_did",
  "dy_did",
]);

let activeHandoffSeq = 0;

export function getAllowedCookieDomain(rawUrl) {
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

export async function getStoredSettings() {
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

export async function performHandoff({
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

  const allowedDomain = getAllowedCookieDomain(url);
  const cookieSyncSupported = Boolean(allowedDomain);

  // If pairing token is absent and cookies are requested, fail closed so cookies are never leaked.
  if (!token && shouldSyncCookies && allowedDomain) {
    return {
      ok: false,
      error: "unpaired",
      ghostUrl: buildGhostUrl(url, safeSeconds, autoGhost !== false, requestId),
    };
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
          cookieSyncSupported,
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
    cookieSyncSupported,
    cookieCount: cookies.length,
  };
}
