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

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (info.menuItemId !== MENU_ID || !tab || typeof tab.id !== "number") {
    return;
  }

  try {
    if (info.linkUrl && /^https?:\/\//i.test(info.linkUrl)) {
      const ghostUrl = `ghosttv://play?url=${encodeURIComponent(info.linkUrl)}&t=0&ghost=1`;
      try {
        await sendToTab(tab.id, {
          type: "GHOSTTV_SEND",
          url: info.linkUrl,
          autoGhost: true,
          pauseSource: false,
        });
      } catch {
        await launchDirectInTab(tab.id, ghostUrl);
      }
      return;
    }

    if (!tab.url || !/^https?:\/\//i.test(tab.url)) {
      return;
    }

    const { pauseSource } = await chrome.storage.local.get({ pauseSource: true });
    await sendToTab(tab.id, {
      type: "GHOSTTV_SEND",
      autoGhost: true,
      pauseSource: pauseSource !== false,
    });
  } catch {
    // Ignore restricted pages (e.g. chrome://, edge://, extension store pages)
  }
});
