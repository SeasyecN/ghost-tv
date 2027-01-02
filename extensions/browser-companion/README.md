# GhostTV Companion — 一键摸鱼浏览器扩展

[简体中文](#简体中文安装指南) | [English](#english-installation-guide)

轻量零依赖 Manifest V3 扩展，原生支持 **Microsoft Edge** 与 **Google Chrome**：
- **视频页悬浮胶囊**：在 B站 / YouTube / Twitch / 斗鱼 / 虎牙 / 抖音 / Kick / Plex（`app.plex.tv`）播放页右上角显示半透明 `👻 摸鱼` 按钮，点击即可同步当前进度、暂停原视频并直连 GhostTV 穿透播放。自建 Jellyfin / Plex 可通过扩展弹窗或右键菜单发送。
- **本地环回免弹窗直连与双向认证**：GhostTV 运行中时先通过 `GET /health?nonce=...` 校验随机 `HMAC-SHA256` 挑战响应，确认对方是本机 GhostTV 后再携带 `X-GhostTV-Token` 向 `http://127.0.0.1:17892/handoff` 发送请求（未配对或校验失败绝不发送 Cookie），**彻底消除系统确认弹窗**；未运行时自动回退 `ghosttv://` 冷启动，待就绪确认后暂停原视频并补发 Session 同步。
- **配对方式**：通过 GhostTV 内置「一键安装」会自动在 `%LOCALAPPDATA%\GhostTV\browser-extension\` 写入本机 `pairing.json`（全程无感）；若手动解压独立 zip 加载，只需在 GhostTV 控制中心点击 **「复制配对码」**，粘贴到扩展弹窗「手动配对」输入框中保存即可（注：GhostTV 的 JSON 配置备份出于安全边界绝不含配对码与 Cookie，换机后需按上述方式重新配对）。
- **白名单登录态同步（可选开关，默认开启）**：仅通过官方 `chrome.cookies` API 读取目标视频站白名单域名（`.bilibili.com` / `.youtube.com` / `.twitch.tv` / `.huya.com` / `.douyu.com`），严格排除 `.google.com` 与其他无关域名，直写 GhostTV WebView2 原生 `CookieManager`（不读硬盘 Cookie 数据库、不打印日志、不写入 `ghosttv://` URL 或 `config.json`）。其他站点可在 GhostTV 内关闭纯净模式登录一次并持久记住。
- **扩展弹窗与右键菜单**：弹窗支持自动跟随系统/浏览器深浅色主题（`prefers-color-scheme`），可自由选择「一键穿透播放」或「悬浮窗口播放（带顶栏）」，支持开关“确认直连后暂停浏览器原视频”与“同步当前站点登录态”。

> **推荐安装与升级方式**：无需手动下载 zip，直接在 GhostTV **首页** 或 **控制中心** 点击 **「一键安装 Edge 插件」** / **「安装 Chrome 插件」**，程序会自动释放最新插件到 `%LOCALAPPDATA%\GhostTV\browser-extension\`、复制路径到剪贴板并拉起浏览器扩展页。升级 GhostTV 新版本后，重新点一次安装按钮并在扩展页点刷新图标即可启用新站点权限（如虎牙 / 斗鱼登录态同步）。

---

## 简体中文安装指南

### 方式一：GhostTV 内置一键拉起（推荐）
1. 打开 GhostTV 首页或控制中心 → **「一键摸鱼 · 浏览器直连」**，点击 **「一键安装 Edge 插件」**（或 **「安装 Chrome 插件」**）。
2. 在自动打开的扩展页开启 **「开发人员模式」/「开发者模式」** → 点击 **「加载解压缩的扩展」** → 在文件选择器路径栏按 `Ctrl+V` 回车即可完成安装。

### 方式二：手动加载（或使用独立 zip）
1. 解压 `GhostTV_*_browser-extension.zip` 到固定文件夹（或直接使用源码中的 `extensions/browser-companion/` 目录）。
2. 地址栏打开 `edge://extensions`（或 `chrome://extensions`），开启 **「开发人员模式」**。
3. 点击 **「加载解压缩的扩展」**，选择包含 `manifest.json` 的目录即可。

---

## English Installation Guide

### Option 1: Built-in One-Click Installer & Upgrade (Recommended)
1. Click **Install Edge Extension** or **Chrome Extension** on GhostTV's home screen or in **Control Center**. GhostTV extracts the bundled extension and a local `pairing.json` token to `%LOCALAPPDATA%\GhostTV\browser-extension\`, copies the path to your clipboard, and opens `edge://extensions` (or `chrome://extensions`).
2. Enable **Developer mode**, click **Load unpacked**, press `Ctrl+V` in the folder dialog, and press Enter.
3. After upgrading GhostTV to a newer release, click the install button again and press **Reload** on the extension card to apply updated permissions (such as `.huya.com` / `.douyu.com` cookie sync).

### Option 2: Manual Load (Standalone Zip)
1. Extract `GhostTV_*_browser-extension.zip` to a permanent folder (or use `extensions/browser-companion/` from this repo).
2. Open `edge://extensions` (or `chrome://extensions`) and enable **Developer mode**.
3. Click **Load unpacked** and select the folder containing `manifest.json`.
4. Copy the pairing code from GhostTV **Control Center → 复制配对码** and paste it into the extension popup (**手动配对**) so cookie sync passes mutual authentication.
