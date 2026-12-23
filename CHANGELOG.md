# Changelog

All notable changes to **GhostTV** are documented in this file.

## v0.2.1 (2026-12-23)

### 亮点摘要 / Highlights
- **内存占用大幅下降（~940 MB → 单内核运行）**：统一 `chrome` 顶栏与 `stage` 视频区共用同一套 WebView2 环境（相同 `data_directory` 与轻量化启动参数），消除重复的 Browser / GPU / Network 进程，同时保留 B站 / YouTube 登录态与远端站点零 IPC 隔离。
- **原生低内存与隐藏挂起**：40px 顶栏常驻 `MEMORY_USAGE_TARGET_LEVEL_LOW`；进入鼠标穿透锁定或老板键隐身时自动调用 WebView2 `TrySuspend()` 冻结闲置渲染进程，唤回瞬间恢复。
- **Unified WebView2 Environment & Suspend**: Merged `chrome` and `stage` into a single shared WebView2 environment and enabled native `TrySuspend()` / low-memory target level for hidden renderers.

## v0.2.0 (2026-12-23)

### 亮点摘要 / Highlights
- **浏览器一键摸鱼（解决 [#1](https://github.com/SeasyecN/ghost-tv/issues/1)）**：新增 Edge / Chrome 伴侣扩展（视频页悬浮 `👻 摸鱼` 按钮 + 弹窗 + 右键菜单）与零安装书签（Bookmarklet），点击自动暂停原网页视频并携带当前秒数转入 GhostTV 续播。
- **`ghosttv://` 深链与单实例接管**：Windows 启动自动写入当前用户注册表 `HKCU\Software\Classes\ghosttv`（免管理员权限，安装版与便携版通用），支持 `?url=...&t=...&ghost=1`。
- **剪贴板热键 & 老板键联动**：新增 `Alt + Shift + V` 一键播放剪贴板链接/BV 号；老板键 `Alt + Shift + H` 隐身时自动暂停播放，呼出自动恢复。
- **One-Click Browser Send & Deep Links**: Added `ghosttv://play` protocol + single-instance forwarding, Edge/Chrome Manifest V3 companion extension, zero-install Bookmarklet, `Alt+Shift+V` clipboard play, and Boss Key auto-pause/resume.

## v0.1.0 (2026-12-23)

### 亮点摘要 / Highlights
- **首次公开发布（Initial Release）**：基于 Tauri v2 + 原生 WebView2 的无边框、零注入、防作弊安全游戏悬浮小电视。
- **核心能力**：B站（保留原生弹幕）/ YouTube / Twitch 纯净小电视模式、一键鼠标穿透锁定、30Hz 光标靠近自动虚化躲避、10 组游戏内全局热键、防抖贴边磁吸、系统托盘与本地 MP4/WebM/MKV 拖拽播放。
