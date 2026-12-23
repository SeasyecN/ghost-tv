# GhostTV Companion — 一键摸鱼浏览器扩展

[简体中文](#简体中文安装指南) | [English](#english-installation-guide)

轻量零依赖 Manifest V3 扩展，原生支持 **Microsoft Edge** 与 **Google Chrome**：
- **视频页悬浮胶囊**：在 B站 / YouTube / Twitch 播放页右上角显示半透明 `👻 摸鱼` 按钮，点击即可同步当前进度、暂停原视频并直连 GhostTV 穿透播放。
- **本地环回免弹窗直连**：GhostTV 运行中时优先通过 `http://127.0.0.1:17892/handoff` 秒级直连，**彻底消除浏览器「是否打开 GhostTV？」系统确认弹窗**；GhostTV 未运行时自动回退 `ghosttv://` 冷启动并在就绪后轮询 `/health` 补发 Session 同步。
- **白名单登录态同步（可选开关，默认开启）**：仅通过官方 `chrome.cookies` API 读取目标视频站白名单域名（`.bilibili.com` / `.youtube.com` / `.twitch.tv`），严格排除 `.google.com` 与其他无关域名，直写 GhostTV WebView2 原生 `CookieManager`（不读硬盘 Cookie 数据库、不打印日志、不写入 `ghosttv://` URL 或 `config.json`）。
- **扩展弹窗与右键菜单**：自由选择「一键穿透播放」或「悬浮窗口播放（带顶栏）」，支持开关“发送后自动暂停浏览器原视频”与“同步当前站点登录态（免重新登录/保原画）”。

> **推荐安装方式**：无需手动下载 zip，直接在 GhostTV **首页** 或 **设置抽屉** 点击 **「一键安装 Edge 插件」** / **「安装 Chrome 插件」**，程序会自动释放最新插件到 `%LOCALAPPDATA%\GhostTV\browser-extension\`、复制路径到剪贴板并拉起浏览器扩展页。

---

## 简体中文安装指南

### 方式一：GhostTV 内置一键拉起（推荐）
1. 打开 GhostTV 首页或设置抽屉 → **「一键摸鱼 · 浏览器直连」**，点击 **「一键安装 Edge 插件」**（或 **「安装 Chrome 插件」**）。
2. 在自动打开的扩展页开启 **「开发人员模式」/「开发者模式」** → 点击 **「加载解压缩的扩展」** → 在文件选择器路径栏按 `Ctrl+V` 回车即可完成安装。

### 方式二：手动加载（或使用独立 zip）
1. 解压 `GhostTV_*_browser-extension.zip` 到固定文件夹（或直接使用源码中的 `extensions/browser-companion/` 目录）。
2. 地址栏打开 `edge://extensions`（或 `chrome://extensions`），开启 **「开发人员模式」**。
3. 点击 **「加载解压缩的扩展」**，选择包含 `manifest.json` 的目录即可。

---

## English Installation Guide

### Option 1: Built-in One-Click Installer (Recommended)
1. Click **"一键安装 Edge 插件"** or **"安装 Chrome 插件"** on GhostTV's home screen or in **Settings**. GhostTV extracts the bundled extension to `%LOCALAPPDATA%\GhostTV\browser-extension\`, copies the path to your clipboard, and opens `edge://extensions` (or `chrome://extensions`).
2. Enable **Developer mode**, click **Load unpacked**, press `Ctrl+V` in the folder dialog, and press Enter.

### Option 2: Manual Load (Standalone Zip)
1. Extract `GhostTV_*_browser-extension.zip` to a permanent folder (or use `extensions/browser-companion/` from this repo).
2. Open `edge://extensions` (or `chrome://extensions`) and enable **Developer mode**.
3. Click **Load unpacked** and select the folder containing `manifest.json`.
