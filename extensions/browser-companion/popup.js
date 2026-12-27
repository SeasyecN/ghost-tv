(() => {
  const btnGhost = document.getElementById("btn-ghost");
  const btnWindow = document.getElementById("btn-window");
  const togglePause = document.getElementById("toggle-pause");
  const toggleSyncCookies = document.getElementById("toggle-sync-cookies");
  const cookieSupportHint = document.getElementById("cookie-support-hint");
  const statusEl = document.getElementById("status");
  const fallbackLink = document.getElementById("fallback-link");
  const pairStatusEl = document.getElementById("pair-status");
  const btnPairToggle = document.getElementById("btn-pair-toggle");
  const pairEditor = document.getElementById("pair-editor");
  const pairInput = document.getElementById("pair-input");
  const btnPairSave = document.getElementById("btn-pair-save");
  const btnPairClear = document.getElementById("btn-pair-clear");

  function setStatus(text, tone = "info") {
    statusEl.textContent = text;
    statusEl.classList.add("visible");
    statusEl.classList.toggle("error", tone === "error");
    statusEl.classList.toggle("warn", tone === "warn");
  }

  function setFallbackLink(ghostUrl) {
    if (ghostUrl && /^ghosttv:\/\//i.test(ghostUrl)) {
      fallbackLink.href = ghostUrl;
      fallbackLink.classList.add("visible");
    } else {
      fallbackLink.removeAttribute("href");
      fallbackLink.classList.remove("visible");
    }
  }

  function setBusy(busy) {
    btnGhost.disabled = busy;
    btnWindow.disabled = busy;
  }

  const SUPPORTED_COOKIE_DOMAINS = [
    ".bilibili.com",
    ".youtube.com",
    ".twitch.tv",
    ".huya.com",
    ".douyu.com",
  ];

  function matchesSupportedCookieSite(rawUrl) {
    try {
      const parsed = new URL(rawUrl);
      if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
        return false;
      }
      const host = parsed.hostname.toLowerCase();
      return SUPPORTED_COOKIE_DOMAINS.some((root) => {
        const bare = root.slice(1);
        return host === bare || host.endsWith(root);
      });
    } catch {
      return false;
    }
  }

  async function refreshCookieSupportHint() {
    if (!cookieSupportHint) return;
    try {
      const [tab] = await chrome.tabs.query({
        active: true,
        currentWindow: true,
      });
      if (!tab || !tab.url || !/^https?:\/\//i.test(tab.url)) {
        cookieSupportHint.className = "option-sub";
        cookieSupportHint.textContent =
          "支持 B站 / YouTube / Twitch / 虎牙 / 斗鱼";
        return;
      }
      if (matchesSupportedCookieSite(tab.url)) {
        cookieSupportHint.className = "option-sub supported";
        cookieSupportHint.textContent =
          "✓ 当前站点支持安全同步登录态（双向校验）";
      } else {
        cookieSupportHint.className = "option-sub unsupported";
        cookieSupportHint.textContent =
          "当前站点不自动传 Cookie，可在 GhostTV 关纯净模式手动登录一次";
      }
    } catch {
      cookieSupportHint.className = "option-sub";
      cookieSupportHint.textContent =
        "支持 B站 / YouTube / Twitch / 虎牙 / 斗鱼";
    }
  }

  async function refreshPairingStatus() {
    try {
      const info = await chrome.runtime.sendMessage({
        type: "GHOSTTV_GET_PAIRING_STATUS",
      });
      if (info && info.paired) {
        pairStatusEl.classList.remove("unpaired");
        pairStatusEl.textContent =
          info.source === "manual" ? "● 已手动配对" : "● 已自动配对（内置凭证）";
        btnPairClear.style.display = info.source === "manual" ? "inline-block" : "none";
      } else {
        pairStatusEl.classList.add("unpaired");
        pairStatusEl.textContent = "○ 未配对（请粘贴配对码）";
        btnPairClear.style.display = "none";
        pairEditor.classList.add("open");
      }
    } catch {
      pairStatusEl.classList.add("unpaired");
      pairStatusEl.textContent = "○ 无法读取配对状态";
    }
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

  async function prepareTab(tabId) {
    try {
      return await chrome.tabs.sendMessage(tabId, {
        type: "GHOSTTV_PREPARE",
      });
    } catch {
      await chrome.scripting.executeScript({
        target: { tabId },
        files: ["content.js"],
      });
      return await chrome.tabs.sendMessage(tabId, {
        type: "GHOSTTV_PREPARE",
      });
    }
  }

  async function handleSend(autoGhost) {
    setBusy(true);
    setFallbackLink(null);
    try {
      const [tab] = await chrome.tabs.query({
        active: true,
        currentWindow: true,
      });
      if (
        !tab ||
        typeof tab.id !== "number" ||
        !tab.url ||
        !/^https?:\/\//i.test(tab.url)
      ) {
        setStatus("当前页面不支持发送（仅支持 http / https 网页）", "error");
        return;
      }

      let targetUrl = tab.url;
      let seconds = 0;
      try {
        const prepared = await prepareTab(tab.id);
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
        pauseSource: togglePause.checked,
        syncCookies: toggleSyncCookies.checked,
        allowTabFallback: true,
      });

      if (!response || !response.ok) {
        const err = response && response.error;
        if (err === "unpaired") {
          pairEditor.classList.add("open");
          setStatus(
            "尚未配对：为防止 Cookie 泄露，已拒绝发送。请在 GhostTV 设置中复制配对码粘贴到上方。",
            "warn"
          );
          setFallbackLink(response.ghostUrl);
          return;
        }
        if (err === "pairing_mismatch") {
          pairEditor.classList.add("open");
          setStatus(
            "本机 17892 端口身份校验失败（可能是配对码已重置或端口被占用），已阻止发送 Cookie。",
            "error"
          );
          return;
        }
        if (err === "superseded") {
          setStatus("已有更新的发送请求接管。", "warn");
          return;
        }
        setStatus("发送失败，请确认 GhostTV 已运行并重试。", "error");
        return;
      }

      if (response.mode === "loopback") {
        const applied = Number(response.cookiesApplied) || 0;
        const rejected = Number(response.cookiesRejected) || 0;
        const failed = Number(response.cookiesFailed) || 0;
        const modeText = autoGhost ? "穿透模式" : "悬浮窗口";

        if (failed > 0) {
          setStatus(
            `已直连（${modeText}），但登录态写入有失败：成功 ${applied} / 失败 ${failed} / 过滤 ${rejected}`,
            "warn"
          );
          return;
        }
        if (toggleSyncCookies.checked && response.cookieCount > 0) {
          setStatus(
            `✓ 已免弹窗直连（${modeText}），登录态已同步 ${applied} 项${rejected > 0 ? `（过滤 ${rejected} 项）` : ""}`
          );
          window.setTimeout(() => window.close(), 700);
          return;
        }
        if (toggleSyncCookies.checked && response.cookieSyncSupported) {
          setStatus(
            `✓ 已直连（${modeText}），未读取到登录 Cookie（如遇标清请先在浏览器或 GhostTV 登录）`,
            "warn"
          );
          return;
        }
        if (toggleSyncCookies.checked && response.cookieSyncSupported === false) {
          setStatus(
            `✓ 已直连（${modeText}）；该站点需在 GhostTV 点电视图标切「浏览模式」登录一次`,
            "warn"
          );
          return;
        }
        setStatus(`✓ 已免弹窗直连 GhostTV（${modeText}）`);
        window.setTimeout(() => window.close(), 700);
        return;
      }

      // Cold-start URI fallback: be honest that launch is pending confirmation.
      setFallbackLink(response.ghostUrl);
      setStatus(
        toggleSyncCookies.checked && response.cookieCount > 0
          ? "已发起 ghosttv:// 启动请求（待确认）：GhostTV 就绪后将自动补发登录态并暂停原视频。"
          : "已发起 ghosttv:// 启动请求（待确认）：确认系统弹窗并就绪后会自动暂停原视频。",
        "warn"
      );
    } catch {
      setStatus("发送失败，请刷新当前页面后重试。", "error");
    } finally {
      setBusy(false);
    }
  }

  btnPairToggle.addEventListener("click", () => {
    pairEditor.classList.toggle("open");
  });

  btnPairSave.addEventListener("click", async () => {
    const token = pairInput.value.trim();
    const res = await chrome.runtime.sendMessage({
      type: "GHOSTTV_SET_PAIRING_TOKEN",
      token,
    });
    if (res && res.ok) {
      pairInput.value = "";
      pairEditor.classList.remove("open");
      setStatus("✓ 配对码已保存，可直接发送视频。");
      await refreshPairingStatus();
    } else {
      setStatus("配对码格式无效，请从 GhostTV 设置中完整复制。", "error");
    }
  });

  btnPairClear.addEventListener("click", async () => {
    await chrome.runtime.sendMessage({ type: "GHOSTTV_CLEAR_PAIRING_TOKEN" });
    setStatus("已清除手动配对码。");
    await refreshPairingStatus();
  });

  togglePause.addEventListener("change", saveSettings);
  toggleSyncCookies.addEventListener("change", saveSettings);
  btnGhost.addEventListener("click", () => handleSend(true));
  btnWindow.addEventListener("click", () => handleSend(false));

  loadSettings();
  refreshPairingStatus();
  refreshCookieSupportHint();
})();
