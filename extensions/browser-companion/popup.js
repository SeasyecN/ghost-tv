(() => {
  const btnGhost = document.getElementById("btn-ghost");
  const btnWindow = document.getElementById("btn-window");
  const togglePause = document.getElementById("toggle-pause");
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
      const { pauseSource } = await chrome.storage.local.get({ pauseSource: true });
      togglePause.checked = pauseSource !== false;
    } catch {
      togglePause.checked = true;
    }
  }

  async function savePauseSetting() {
    try {
      await chrome.storage.local.set({ pauseSource: togglePause.checked });
    } catch {
      // Ignore storage persistence errors
    }
  }

  async function sendWithFallback(tabId, payload) {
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

  async function handleSend(autoGhost) {
    setBusy(true);
    try {
      const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
      if (!tab || typeof tab.id !== "number" || !tab.url || !/^https?:\/\//i.test(tab.url)) {
        setStatus("当前页面不支持发送（仅支持 http / https 网页）", true);
        return;
      }

      const payload = {
        type: "GHOSTTV_SEND",
        autoGhost,
        pauseSource: togglePause.checked,
      };

      await sendWithFallback(tab.id, payload);
      setStatus(autoGhost ? "✓ 已发送到 GhostTV（穿透模式）" : "✓ 已发送到 GhostTV（悬浮窗口）");
      window.setTimeout(() => window.close(), 480);
    } catch {
      setStatus("无法在当前标签页注入脚本，请刷新页面后重试", true);
    } finally {
      setBusy(false);
    }
  }

  togglePause.addEventListener("change", savePauseSetting);
  btnGhost.addEventListener("click", () => handleSend(true));
  btnWindow.addEventListener("click", () => handleSend(false));

  loadSettings();
})();
