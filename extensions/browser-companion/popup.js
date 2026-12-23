(() => {
  const btnGhost = document.getElementById("btn-ghost");
  const btnWindow = document.getElementById("btn-window");
  const togglePause = document.getElementById("toggle-pause");
  const toggleSyncCookies = document.getElementById("toggle-sync-cookies");
  const statusEl = document.getElementById("status");

  function setStatus(text, isError = false) {
    statusEl.textContent = text;
    statusEl.classList.add("visible");
    statusEl.classList.toggle("error", isError);
  }

  function setBusy(busy) {
    btnGhost.disabled = busy;
    btnWindow.disabled = busy;
  }

  async function loadSettings() {
    try {
      const { pauseSource, syncCookies } = await chrome.storage.local.get({
        pauseSource: true,
        syncCookies: true,
      });
      togglePause.checked = pauseSource !== false;
      toggleSyncCookies.checked = syncCookies !== false;
    } catch {
      togglePause.checked = true;
      toggleSyncCookies.checked = true;
    }
  }

  async function saveSettings() {
    try {
      await chrome.storage.local.set({
        pauseSource: togglePause.checked,
        syncCookies: toggleSyncCookies.checked,
      });
    } catch {
      // Ignore storage persistence errors
    }
  }

  async function prepareTab(tabId, pauseSource) {
    try {
      return await chrome.tabs.sendMessage(tabId, {
        type: "GHOSTTV_PREPARE",
        pauseSource,
      });
    } catch {
      await chrome.scripting.executeScript({
        target: { tabId },
        files: ["content.js"],
      });
      return await chrome.tabs.sendMessage(tabId, {
        type: "GHOSTTV_PREPARE",
        pauseSource,
      });
    }
  }

  async function handleSend(autoGhost) {
    setBusy(true);
    try {
      const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
      if (!tab || typeof tab.id !== "number" || !tab.url || !/^https?:\/\//i.test(tab.url)) {
        setStatus("当前页面不支持发送（仅支持 http / https 网页）", true);
        return;
      }

      let targetUrl = tab.url;
      let seconds = 0;
      try {
        const prepared = await prepareTab(tab.id, togglePause.checked);
        if (prepared && typeof prepared.url === "string") {
          targetUrl = prepared.url;
        }
        if (prepared && Number.isFinite(prepared.seconds)) {
          seconds = prepared.seconds;
        }
      } catch {
        // Fallback to active tab URL when content script cannot be injected.
      }

      const response = await chrome.runtime.sendMessage({
        type: "GHOSTTV_HANDOFF",
        tabId: tab.id,
        url: targetUrl,
        t: seconds,
        autoGhost,
        syncCookies: toggleSyncCookies.checked,
        allowTabFallback: true,
      });

      if (!response || !response.ok) {
        setStatus("发送失败，请确认 GhostTV 已安装并重试", true);
        return;
      }

      if (response.mode === "loopback") {
        setStatus(
          autoGhost
            ? "✓ 已免弹窗直连 GhostTV（穿透模式）"
            : "✓ 已免弹窗直连 GhostTV（悬浮窗口）"
        );
      } else {
        setStatus(
          toggleSyncCookies.checked && response.cookieCount > 0
            ? "✓ 正在启动 GhostTV，就绪后自动同步登录态"
            : "✓ 正在启动 GhostTV 播放当前视频"
        );
      }
      window.setTimeout(() => window.close(), 640);
    } catch {
      setStatus("发送失败，请刷新当前页面后重试", true);
    } finally {
      setBusy(false);
    }
  }

  togglePause.addEventListener("change", saveSettings);
  toggleSyncCookies.addEventListener("change", saveSettings);
  btnGhost.addEventListener("click", () => handleSend(true));
  btnWindow.addEventListener("click", () => handleSend(false));

  loadSettings();
})();
