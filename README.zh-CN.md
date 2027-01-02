# GhostTV

[English](./README.md) | **简体中文**

> **面向游戏玩家的无边框、零注入、鼠标穿透悬浮小电视。**  
> 边打游戏边刷 B站（保留原生弹幕）、YouTube、Twitch、斗鱼、虎牙、抖音网页版、Kick、Plex、自建 Jellyfin 或本地视频——免 Alt-Tab 切屏、不挡操作、零防作弊风险。

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-38bdf8.svg)](./LICENSE)
[![Built with Tauri v2](https://img.shields.io/badge/Tauri-v2-a855f7.svg)](https://v2.tauri.app/)
[![Latest Release](https://img.shields.io/github/v/release/SeasyecN/ghost-tv?color=10b981)](https://github.com/SeasyecN/ghost-tv/releases/latest)

---

## 下载安装

前往 **[GitHub Releases 最新版本](https://github.com/SeasyecN/ghost-tv/releases/latest)** 直接下载 Windows 发行包（仅依赖 Windows 10/11 预装 WebView2 Runtime）：

| 下载文件 | 体积（约） | 说明 |
| --- | --- | --- |
| `GhostTV_*_x64-setup.exe` | ~1.6 MB | **安装版（推荐）** — 自动创建开始菜单快捷方式、注册 `ghosttv://` 协议，并内置浏览器插件一键安装器。 |
| `GhostTV_*_x64_portable.exe` | ~4.2 MB | **绿色免安装便携版** — 单文件即开即用，首次启动自动注册 `ghosttv://` 并内置浏览器扩展源码。 |
| `GhostTV_*_browser-extension.zip` | ~39 KB | **Edge / Chrome 一键摸鱼扩展**（可选独立包）— 安装版与便携版均已内置，无需单独下载（[加载与升级指南](./extensions/browser-companion/README.md)）。 |

> **完整性校验**：每个版本均附带 `SHA256SUMS.txt` 可用于核验安装包哈希。

---

## 30 秒新手上手

应用内已内置双语 **「新手教程」**（首页顶部按钮与顶栏 `?` 图标均可随时查看），核心只需 4 步：

1. **游戏切为「无边框窗口」**：GhostTV 严格零注入（100% 防作弊安全），内置防游戏覆盖置顶守护；独占全屏会绕过系统窗口合成器，请在游戏设置中切换为 **无边框窗口模式**（若 WeGame/游戏勾选了「以管理员身份运行」，请关闭游戏管理员启动或同步以管理员身份运行 GhostTV）。
2. **打开视频并开启高清画质（登录态）**：
   - **推荐（自动同步）**：在 GhostTV 首页或控制中心点击 **「一键安装 Edge / Chrome 插件」**，在浏览器直播/视频页点击 `👻 摸鱼` 或扩展弹窗，即可免弹窗直连并安全同步 **B站 / YouTube / Twitch / 虎牙 / 斗鱼** 登录态。
   - **手动登录（免插件）**：若客户端内直播默认标清，点击顶栏 **电视图标（纯净模式）** 切回「浏览模式」登录一次，登录态会自动持久保存在本地，之后切回纯净模式即可常看高清。
3. **直观鼠标控制 & 单手热键预设**：按住左上角 `GhostTV` 拖动移动窗口（边缘自动磁吸）；顶栏观看网页视频时直接提供播放/静音/收藏/纯净/教程按钮，点滑块图标打开 **「控制中心」** 可使用顶部完整 **鼠标快捷遥控**（含四角瞬移与 `-10% / +10%` 透明度步进），并在全局热键中一键切换 **单手小键盘** 或 **单手 F 键** 预设。
4. **一键幽灵穿透 & 随时解锁**：点顶栏紫色 **「穿透」** 自动隐藏顶栏并让点击直穿进游戏；随时按穿透热键（默认 `Ctrl + Alt + Shift + G`）或**右键桌面右下角系统托盘图标**即可解锁。

---

## 核心特性

- **100% 防作弊安全（严格零注入）& 置顶守护**：仅使用标准 Win32 窗口 API（`WS_EX_LAYERED`、`WS_EX_TRANSPARENT`、`WS_EX_NOACTIVATE`、`SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE)`），**绝不注入 DLL、不 Hook DirectX/Vulkan、不读取游戏内存、不跨进程挂父窗**。内置零注入 Z-order 置顶守护，当无边框游戏（如 LOL 对局新窗口）抢焦抬升时自动无焦点重申置顶，同时智能跳过右键/托盘菜单、任务栏与输入法，遇到独占全屏/权限隔离自动退避不闪烁。
- **原生网页播放 & 完整弹幕体验**：直接运行系统 WebView2 并持久化登录态，完整保留高画质、登录记录与 B站/斗鱼/虎牙原生弹幕，告别阉割版 `<iframe>`。
- **一键幽灵穿透 & 光标靠近自动躲避**：开启穿透后顶栏折叠为 `0px`，鼠标移近小电视画面丝滑虚化、移开自动恢复。针对 FPS / 3D 锁视角游戏自动识别隐藏光标与中心锁定并暂停躲避；解锁穿透自动唤出鼠标，重锁后免 Alt-Tab 归还游戏焦点。
- **9 大模块化站点适配器**：内置 **B站 / YouTube / Twitch / 斗鱼 / 虎牙 / 抖音网页版 / Kick / Plex / 自建 Jellyfin** + Generic 兜底（[src/adapters/](./src/adapters/)），进入观看页自动铺满播放器并保留原生画质/弹幕控制栏，切回首页或搜索页自动恢复浏览布局。
- **应用内引导、鼠标快捷遥控、16:9 尺寸预设、睡眠定时与单手热键预设**：首页与顶栏内置 30 秒新手教程，控制中心内置对称 12 键鼠标遥控面板（含播放、音量 ±10%、网页倍速 0.75x–2x、重置 1x、四角瞬移、透明度步进、4 档 16:9 智能靠边尺寸预设与**零轮询睡眠定时器**，支持 `15–90m` 与暂停隐身/仅暂停/退出三种动作），全局热键支持 **默认防冲突 / 单手小键盘 / 单手 F 键** 15 键一键预设、单键录键（含 `NumpadEnter` 与媒体键）、逐条禁用与冲突标红；**系统托盘内置「播放控制 / 16:9 尺寸 / 透明度 / 睡眠定时」子菜单**，穿透锁定态无需解锁即可直接操控。
- **观看历史、快捷收藏（搜索 + 自定义重命名）、本地多集队列与外挂字幕**：首页与控制中心共用历史/收藏面板（支持星标、置顶、删除、清空、自动采集标题、去重追踪参数、按标题/链接/站点实时搜索及收藏自定义重命名且防页面标题刷新覆盖）；支持多选或拖入本地 `MP4 / WebM / MKV / MOV` 生成**自然排序播放列表队列**（自动连播、单集断点续播、倍速切换），并支持外挂 `.srt` / `.vtt` 字幕零依赖自动转码加载与开关。
- **系统深浅主题自适应、三层极光 GPU 动效与高级微交互**：支持「**跟随系统 / 曜石深色 / 柔雾浅色**」双极性语义主题（含扩展弹窗浅色自动跟随），融合青紫棱镜三球极光与慢速光带、站点自适应顶栏底缘光丝、青紫渐变填充滑块、零重渲染光标聚光灯卡片、分段胶囊控件、磨砂文件拖拽释放浮层与 `prefers-reduced-motion` 自动降级；全部动画严格限定 `transform` / `opacity`，顶栏折叠态保持 **0 个常驻动画**。
- **多搜索源、躲避触发边距、JSON 配置备份与多屏/更新检查**：地址栏支持切换默认搜索源（**B站 / YouTube / Twitch**）与 `b:` / `yt:` / `tw:` 行内直搜前缀；控制中心开放「躲避触发边距（`0–64 px`）」微调滑块；新增**配置与收藏 JSON 备份导出 / 合并导入 / 覆盖恢复**（版本化严格校验，绝不含配对码与 Cookie）；同时支持多显示器切换、开机自启（`HKCU\...\Run`）、记住穿透锁、实时 `中文 / English` 切换与零依赖 WinHTTP 手动检查更新。

---

## 浏览器一键摸鱼

刷到想看的视频或直播，3 种方式零门槛发送到 GhostTV 悬浮播放（自动同步当前播放秒数）：

1. **内置 Edge / Chrome 伴侣扩展（推荐，免下载 zip）**：
   - 在 GhostTV 首页或控制中心点击 **「一键安装 Edge 插件」** / **「安装 Chrome 插件」**，程序会自动释放最新扩展与本机 `pairing.json` 到 `%LOCALAPPDATA%\GhostTV\browser-extension\`、复制路径并打开浏览器扩展页，只需开启 **「开发人员模式」→「加载解压缩的扩展」→ `Ctrl+V` 回车**（升级插件后点扩展卡片刷新即可生效）。
   - 在 **B站 / YouTube / Twitch / 斗鱼 / 虎牙 / 抖音网页版 / Kick / `app.plex.tv`** 播放页右上角注入 `closed` Shadow DOM 半透明 `👻 摸鱼` 胶囊（兼容 SPA、不申请 `<all_urls>`；自建 Jellyfin/Plex 可通过弹窗或右键 `activeTab` 发送）。
   - **双向认证环回直连 & 白名单登录态同步**：发送 Cookie 前强制经 `GET http://127.0.0.1:17892/health?nonce=...` 完成 `HMAC-SHA256` 双向身份校验，验证通过后才携带 `X-GhostTV-Token` 发送白名单域 Cookie（`.bilibili.com` / `.youtube.com` / `.twitch.tv` / `.huya.com` / `.douyu.com`，**严禁 `.google.com` 或读取硬盘浏览器数据库**）直写 WebView2 `CookieManager`；弹窗实时提示当前站点是否支持自动同步，非白名单站点可直接切浏览模式登录一次。若 GhostTV 未运行，则自动回退 `ghosttv://` 冷启动，待就绪确认后暂停原视频并补发登录态。
2. **免安装书签脚本（Bookmarklet）**：在控制中心一键复制一行书签代码拖至书签栏，任意浏览器零安装点击发送。
3. **剪贴板全局热键（`Ctrl + Alt + Shift + V`）**：复制视频/直播网址、中文分享文案或 BV/av 号，游戏内直接按热键即可秒播。

> **老板键自动暂停 / 恢复**：按下老板键一键隐身时自动暂停播放并挂起闲置渲染进程，再次呼出时自动恢复，绝不外放漏音。

---

## 全局热键与单手预设

可在 **控制中心 → 游戏内全局热键** 一键切换以下 3 套方案，或点击任意条目实时录键 / 单独禁用（冲突项自动标红）：

| 功能 | 默认防冲突 | 单手小键盘预设 | 单手 F 键预设 |
| --- | --- | --- | --- |
| 切换鼠标穿透锁定 / 解锁 | `Ctrl + Alt + Shift + G` | `Numpad0` | `F8` |
| 老板键（隐身自动暂停 / 呼出恢复） | `Ctrl + Alt + Shift + H` | `NumpadDecimal` | `F9` |
| 一键四角瞬移（躲避小地图/HUD） | `Ctrl + Alt + Shift + C` | `Numpad7` | `F10` |
| 播放剪贴板链接 / BV 号 | `Ctrl + Alt + Shift + V` | `Numpad9` | `Ctrl + Alt + V` |
| 播放 / 暂停 | `Ctrl + Alt + Shift + P` | `Numpad5` | `MediaPlayPause` |
| 快退 / 快进 10 秒 | `Ctrl + Alt + Shift + Left` / `Right` | `Numpad4` / `Numpad6` | `Alt + Left` / `Alt + Right` |
| 网页 / 本地倍速循环（0.75x–2x） | `Ctrl + Alt + Shift + S` | `Numpad3` | `Alt + S` |
| 音量增 / 减（±10%） | `Ctrl + Alt + Shift + =` / `-` | `Numpad*` / `Numpad/` | `Alt + =` / `Alt + -` |
| 静音 / 取消静音 | `Ctrl + Alt + Shift + M` | `Numpad1` | `F6` |
| 透明度增加 / 降低（±10%） | `Ctrl + Alt + Shift + Up` / `Down` | `NumpadAdd` / `NumpadSubtract` | `Alt + Up` / `Alt + Down` |
| 切换纯净 / 浏览模式 | `Ctrl + Alt + Shift + T` | `Numpad8` | `F7` |
| 切换弹幕开关（B站/斗鱼/虎牙等） | `Ctrl + Alt + Shift + D` | `Numpad2` | `Alt + D` |

---

## 常见问题排查（FAQ）

- **玩 LOL 等游戏时，游戏窗口盖住了 GhostTV 怎么办？**
  1. 请先确保游戏内 **设置 → 视频 → 窗口模式** 为 **「无边框」**（独占全屏绕过 Windows DWM，任何零注入外部置顶窗都无法显示在其上方）。
  2. 国服 WeGame 启动游戏时若勾选了「以管理员身份运行」，Windows UIPI 会阻止普通权限的 GhostTV 叠在管理员游戏上方——取消游戏的管理员启动，或同步右键「以管理员身份运行」GhostTV 即可。
  3. 若仍受 Windows 10/11 全屏优化影响，可在游戏主程序（如 `League of Legends.exe`）属性 → 兼容性中切换「禁用全屏优化」对比测试。
- **虎牙 / 斗鱼 / B站 直播只能看标清怎么切换高清？**
  - 安装内置浏览器插件后，在浏览器直播间点 `👻 摸鱼` 会自动安全同步 `.bilibili.com` / `.youtube.com` / `.twitch.tv` / `.huya.com` / `.douyu.com` 登录态（旧版插件需在 GhostTV 首页重新点一次安装按钮并在浏览器扩展页点刷新）。
  - 也可直接点顶栏 **电视图标** 关闭纯净模式，在网页右上角登录一次后切回纯净模式，登录态会自动持久保存。
- **锁定鼠标穿透后怎么解锁或直接控制？**
  - 右键点击 Windows 右下角系统托盘里的 GhostTV 图标，可**免解锁直接操作播放/静音/音量/倍速/弹幕、切换 16:9 尺寸、透明度与睡眠定时**；如需切回交互模式，按下穿透热键（默认 `Ctrl + Alt + Shift + G`）或在托盘菜单切换解锁。

---

## 项目架构

```text
ghost-tv/
├── src/
│   ├── adapters/        # 9 个站点适配器（bilibili / youtube / twitch / douyu / huya / douyin / kick / plex / jellyfin）+ generic、共享向量与注入桥
│   ├── chrome/          # 40px 顶部控制条（含站点光丝/定时徽章/播放静音）与控制中心抽屉（快捷遥控、睡眠定时、新手教程、双主题设置、热键预设、配置备份、历史收藏）
│   ├── player/          # 快捷启动首页（新手引导、更多站点、历史收藏、拖拽浮层）与本地多集播放列表 / .srt .vtt 字幕播放器
│   └── shared/          # Tauri IPC 封装、hotkeyPresets 预设、中英文 i18n、共享 LibraryPanel 与双极性系统主题令牌
├── src-tauri/
│   ├── crates/ghost-core/  # 平台无关纯逻辑层（config、backup、sleep_timer、library、layout、dodge、topmost、resource_filter、session、updater）
│   └── src/
│       ├── overlay/     # Win32 透明/穿透/无焦点、30Hz 自适应光标躲避、零注入置顶 Z-order 守护与 WebView2 内存优化
│       ├── handoff/     # 127.0.0.1:17892 双向认证环回交接服务与 CookieManager 注入
│       ├── hotkeys.rs   # 全局热键注册与分发
│       ├── sleep_timer.rs # 零轮询 Mutex+Condvar 睡眠定时调度器
│       ├── tray.rs      # 系统托盘及锁定态子菜单（播放/16:9 尺寸/透明度/睡眠定时）
│       ├── updater.rs   # 零依赖 WinHTTP 手动检查更新与官方链接白名单跳转
│       └── lib.rs       # 单窗口非重叠双 Webview（chrome + stage）与协议注册
├── extensions/
│   └── browser-companion/ # Edge / Chrome Manifest V3 一键摸鱼浏览器扩展
└── scripts/
    ├── build-stage-bridge.mjs  # 将 src/adapters/runtime.ts 打包为 src-tauri/generated/stage-bridge.js
    └── bump-version.mjs        # 校验并同步 8 处版本号与 CHANGELOG.md
```

### 安全隔离与低内存设计
- **严格双 Webview 权限隔离**：`chrome` 仅加载本地 `index.html`（`capabilities/chrome.json`，`local: true`、无 `windows` 通配、禁 `remote`）；`stage` 加载远端视频或本地 `player.html`（`capabilities/stage-local.json` + 严格 CSP），**远端视频页永远无法调用 Tauri 特权 IPC**。
- **单 WebView2 环境 & 游戏省内存模式**：`chrome` 与 `stage` 共用单一 WebView2 环境（24 MB 缓存、160 MB V8 堆 + `--optimize-for-size`、禁用 BackForwardCache / Prerender2 / 遥测），保留独立渲染进程并启用 `TrySuspend` / `Resume`。默认开启的「游戏省内存模式」在观看页仅拦截 `IMAGE / XHR / FETCH / PING` 中的隐藏推荐图与追踪上报（对音视频流零经过、导航失败自动回滚过滤 URL），无损释放隐藏位图并在小窗温和倾向 720P。
- **零泄密环回交接**：仅绑定 `127.0.0.1:17892`，使用受保护 Windows `D:P` DACL 存储 256 位随机配对密钥（启动自动升级旧 ACL），校验 `Host` / 扩展 `Origin` / `Content-Type: application/json`（否则 `415`）/ 常量时间 `X-GhostTV-Token` 与连接总截止时间，无任何 GET 读取接口，绝不落盘或打印 Cookie 值。

---

## 本地开发与构建

### 环境要求
- Node.js 22+ 与 `pnpm`
- Rust 工具链（`rustup` / `cargo`）
- **Windows 原生构建**：Visual Studio C++ Build Tools + WebView2 Runtime（Windows 10/11 通常已预装）
- **Linux / WSL2 交叉编译 Windows**：`sudo apt install lld llvm clang nsis`、`rustup target add x86_64-pc-windows-msvc`、`cargo install --locked cargo-xwin`

### 常用命令

```bash
pnpm install
node scripts/bump-version.mjs --check  # 校验 8 处版本号与 CHANGELOG.md 同步
pnpm build:bridge     # 将站点适配器打包为 stage-bridge.js
pnpm lint             # ESLint 检查
pnpm typecheck        # TypeScript 类型检查
pnpm test             # 运行前端适配器、共享向量、预设、i18n 与工具单测
cargo test --manifest-path src-tauri/crates/ghost-core/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
pnpm tauri dev        # 本地启动桌面开发模式（Windows）
pnpm build:win        # 从 Linux / WSL2 交叉编译 Windows NSIS 安装包
```

## 参与贡献

欢迎新增或完善站点适配器（如 Vimeo、Niconico、Emby 等），只需新增 1 个独立 TypeScript 文件并同步共享 URL 匹配向量。详细规范请查看 [CONTRIBUTING.md](./CONTRIBUTING.md)，完整变更记录见 [CHANGELOG.md](./CHANGELOG.md)。

## 许可协议

[MIT + NO CLAUDE License (MITNC-1.0)](./LICENSE) © GhostTV Contributors
