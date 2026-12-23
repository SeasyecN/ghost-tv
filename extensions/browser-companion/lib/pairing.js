export const HANDOFF_BASE_URL = "http://127.0.0.1:17892";
export const HEALTH_TIMEOUT_MS = 900;
const TOKEN_PATTERN = /^[A-Za-z0-9_-]{32,128}$/;

function bytesToHexLower(bytes) {
  let hex = "";
  for (let i = 0; i < bytes.length; i += 1) {
    hex += bytes[i].toString(16).padStart(2, "0");
  }
  return hex;
}

export function randomHex(byteLength) {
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

export function isValidToken(token) {
  return typeof token === "string" && TOKEN_PATTERN.test(token.trim());
}

export async function readBundledPairingToken() {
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

export async function readManualPairingToken() {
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

export async function resolvePairingToken() {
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

export async function fetchWithTimeout(url, init, timeoutMs) {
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
export async function verifyServerIdentity(token, timeoutMs = HEALTH_TIMEOUT_MS) {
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
