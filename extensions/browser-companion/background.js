import { getStoredSettings, performHandoff } from "./lib/handoff.js";
import {
  isValidToken,
  readBundledPairingToken,
  readManualPairingToken,
} from "./lib/pairing.js";

const MENU_ID = "ghosttv-send-page";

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
