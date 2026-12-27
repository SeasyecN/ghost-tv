# GhostTV

[English](./README.md) | **简体中文**

> **面向游戏玩家的无边框、零注入、鼠标穿透悬浮小电视。**  
> 边打游戏边刷 B站（保留原生弹幕）、YouTube、Twitch、斗鱼、虎牙、抖音网页版、Kick、Plex、自建 Jellyfin 或本地视频——免 Alt-Tab 切屏、不挡操作、零防作弊风险。

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-38bdf8.svg)](./LICENSE)
[![Built with Tauri v2](https://img.shields.io/badge/Tauri-v2-a855f7.svg)](https://v2.tauri.app/)

## 下载安装

前往 **[GitHub Releases 最新版本](https://github.com/SeasyecN/ghost-tv/releases/latest)** 直接下载 Windows 发行包：

| 下载文件 | 说明 |
| --- | --- |
| `GhostTV_*_x64-setup.exe` | **安装版（推荐）** — 自动创建开始菜单快捷方式、注册 `ghosttv://` 协议，并内置浏览器插件一键安装器。 |
| `GhostTV_*_x64_portable.exe` | **绿色免安装便携版** — 单文件即开即用，首次启动自动注册 `ghosttv://` 并内置浏览器扩展源码。 |
| `GhostTV_*_browser-extension.zip` | **Edge / Chrome 一键摸鱼扩展**（可选独立压缩包）— 安装版与便携版均已内置，无需单独下载（[加载指南](./extensions/browser-companion/README.md)）。 |

> **提示**：每个版本均附带 `SHA256SUMS.txt` 可用于校验文件完整性。

## 30 秒新手上手

1. **游戏显示模式设为「无边框窗口」**：GhostTV 严格零注入（100% 防作弊安全），内置防覆盖置顶守护；独占全屏会遮挡置顶窗，请在游戏内切换为无边框窗口（若 WeGame/游戏勾选了「以管理员身份运行」，需保持与 GhostTV 相同权限级别）。
2. **选视频并开启高清画质（登录态）**：
   - **推荐**：点首页或设置里的 **「一键安装 Edge / Chrome 插件」**，在浏览器看视频/直播时点右上角 `👻 摸鱼` 或扩展弹窗，即可免弹窗直连并安全同步 **B站 / YouTube / Twitch / 虎牙 / 斗鱼** 登录态。
   - **无插件手动登录**：若客户端内直播默认标清，点击顶栏 **电视图标（纯净模式）** 切回「浏览模式」登录一次，登录态会自动持久保存在本地，之后切回纯净模式即可常看高清。
3. **直观鼠标按钮 & 单手热键预设**：按住左上角 `GhostTV` 拖动窗口；顶栏自带播放/静音/纯净切换与 `?` 新手教程，点击滑块图标打开「控制中心」可使用完整鼠标遥控按钮，并可在全局热键中一键切换 **单手小键盘** 或 **单手 F 键** 预设。
4. **一键幽灵穿透 & 随时解锁**：点顶栏紫色 **「穿透」** 隐藏顶栏并让点击直穿进游戏；按穿透快捷键（默认 `Ctrl + Alt + Shift + G`）或**右键右下角系统托盘图标**即可随时解锁。

## 为什么做 GhostTV？

浏览器自带的画中画（PiP）在打游戏时痛点拉满：**不能鼠标穿透、会遮挡小地图/技能栏、丢失 B站原生弹幕、快进或暂停还得 Alt-Tab 切出游戏**。

**GhostTV** 基于 Tauri v2 + 系统原生 WebView2 打造（安装包仅约 10 MB），专为「边打游戏边刷视频」场景设计：

- **100% 防作弊安全（严格零注入）**：仅使用标准操作系统置顶透明窗口 API（`WS_EX_LAYERED`、`WS_EX_TRANSPARENT`、`WS_EX_NOACTIVATE`），**不注入 DLL、不 Hook DirectX/Vulkan、不读取游戏进程内存**。配合游戏的「无边框窗口模式」即可安心悬浮使用。
- **原生网页播放 & 完整 B站弹幕**：不是阉割版 `<iframe>`，直接运行系统 WebView2 并持久化登录态，完整保留高画质、登录记录与 B站原生弹幕。
- **一键幽灵穿透锁定**：开启穿透模式后顶部控制栏自动折叠隐藏（0px），呈现 100% 纯粹视频画面，所有鼠标点击直接穿透至底层游戏且不抢占键盘焦点。
- **光标靠近自动虚化躲避 & FPS/3D 锁视角优化**：在穿透锁定状态下，鼠标移近小电视区域时画面会丝滑淡出至极低透明度，移开后自动恢复，绝不挡小地图或捡装备。在 FPS / 3D 游戏隐藏光标或锁定视角时会自动暂停躲避；解锁穿透自动唤出鼠标，重新锁定自动切回游戏，免 Alt-Tab 切换。
- **模块化站点适配器**：内置 `Bilibili / YouTube / Twitch / 斗鱼 / 虎牙 / 抖音网页版 / Kick / Plex / 自建 Jellyfin / Generic` 适配器（[src/adapters/](./src/adapters/)），进入观看页自动隐藏顶栏、侧边栏与评论区，切回首页或搜索页自动恢复正常浏览。
- **观看历史与快捷收藏**：首页与设置抽屉共用观看历史/收藏面板，支持顶栏星标收藏、置顶、删除与清空，自动采集页面标题、去重常见追踪查询参数，并过滤 OAuth/搜索等非内容页写入 `lastUrl`。
- **多显示器切换、开机自启与中英文界面（`zh-CN` / `en-US`）**：设置面板与托盘菜单（「移至下一块屏幕」）支持一键跨屏居中移动；支持零依赖 Windows 当前用户开机自启（`HKCU\...\Run`，免管理员）与可选的「启动时记住穿透锁定状态」；内置实时 `中文 / English` 切换，同步更新界面、托盘菜单、OSD 提示、显示器标签与报错文案。
- **游戏内免切屏全局热键 & 本地播放器**：全局热键控制播放、四角瞬移、快进退、透明度、弹幕开关与老板键隐身（支持功能键、小键盘/`NumpadEnter` 与媒体键录制，单手即可操作）；首页也支持直接拖入本地 `MP4 / WebM / MKV` 视频并自动断点续播。

## 浏览器一键摸鱼

刷到想看的视频，3 种方式零门槛一键丢进 GhostTV 悬浮穿透播放（支持自动同步当前播放秒数）：

1. **软件内置 Edge / Chrome 一键摸鱼扩展**（免下载 zip，安装版与单文件便携版均已直接内嵌）：
   - 在 GhostTV **首页** 或 **设置抽屉 → 一键摸鱼 · 浏览器直连** 点击 **「一键安装 Edge 插件」** / **「安装 Chrome 插件」**，程序会自动释放扩展至 `%LOCALAPPDATA%\GhostTV\browser-extension\`、复制路径到剪贴板并拉起 `edge://extensions`（或 `chrome://extensions`），只需打开 **「开发人员模式」→「加载解压缩的扩展」→ `Ctrl+V` 回车** 即可完成安装。
   - 在 **B站 / YouTube / Twitch / 斗鱼 / 虎牙 / 抖音网页版 / Kick / `app.plex.tv`** 播放页右上角自动注入半透明 `👻 摸鱼` 胶囊按钮（Shadow DOM 隔离、兼容 SPA 切页；不申请 `<all_urls>`，自建 Jellyfin/Plex 可通过弹窗或右键 `activeTab` 发送），并提供暗黑玻璃弹窗与右键菜单 **「用 GhostTV 悬浮播放」**。
   - **本地环回免弹窗直连 & 双向认证安全 Session 同步**：弹窗默认开启「同步当前站点登录态」。发送 Cookie 前，插件会先向 `http://127.0.0.1:17892/health?nonce=...` 发起随机 `HMAC-SHA256` 双向身份校验（一键安装自动写入本机 `pairing.json`，手动 zip 用户可在设置抽屉复制配对码粘贴），确认对方是真正的 GhostTV 后才携带 `X-GhostTV-Token` 发送白名单域名 Cookie（`.bilibili.com` / `.youtube.com` / `.twitch.tv` / `.huya.com` / `.douyu.com`，严禁 `.google.com` 或读取硬盘 Cookie 数据库），直写 WebView2 原生 `CookieManager` 并秒切续播。若 GhostTV 尚未运行，则自动回退 `ghosttv://` 冷启动，待确认就绪后再暂停原视频并补发登录态。
2. **免安装书签脚本（Bookmarklet）**：在 GhostTV **设置抽屉** 中获取一行书签脚本并拖到浏览器书签栏，无需安装扩展，任意浏览器点一下即可发送当前视频。
3. **剪贴板全局热键（`Ctrl + Alt + Shift + V`）**：复制任意 B站 / YouTube / Twitch 或视频网址，无论在桌面还是游戏内按下 `Ctrl + Alt + Shift + V` 即可立即加载播放。

> **老板键自动暂停 / 恢复**：按下 `Ctrl + Alt + Shift + H` 一键隐身时会自动暂停视频，再次呼出时自动恢复播放，再也不用担心隐身后还外放声音。

## 默认全局热键

所有热键均可在设置抽屉内点击**实时录键**、单独**禁用**或**一键恢复默认**，若与其他软件冲突会逐条标红提示。

| 功能 | 默认快捷键 |
| --- | --- |
| 切换鼠标穿透锁定 / 解锁 | `Ctrl + Alt + Shift + G` |
| 老板键（一键隐身自动暂停 / 呼出恢复） | `Ctrl + Alt + Shift + H` |
| 一键四角瞬移（躲避遮挡） | `Ctrl + Alt + Shift + C` |
| 播放剪贴板中的视频链接 | `Ctrl + Alt + Shift + V` |
| 播放 / 暂停 | `Ctrl + Alt + Shift + P` |
| 快退 / 快进 10 秒 | `Ctrl + Alt + Shift + Left` / `Right` |
| 透明度增加 / 降低（±10%） | `Ctrl + Alt + Shift + Up` / `Down` |
| 切换纯净小电视模式 | `Ctrl + Alt + Shift + T` |
| 切换 B站弹幕开关 | `Ctrl + Alt + Shift + D` |
| 静音 / 取消静音 | `Ctrl + Alt + Shift + M` |

## 项目架构

```text
ghost-tv/
├── src/
│   ├── adapters/        # 9 个站点适配器（bilibili / youtube / twitch / douyu / huya / douyin / kick / plex / jellyfin）+ generic、共享向量与注入桥
│   ├── chrome/          # 40px 顶部控制条与设置/快捷键/历史收藏抽屉（仅本地 IPC）
│   ├── player/          # 快捷启动首页（更多站点栏、历史收藏、本地续播）与本地视频播放器
│   └── shared/          # Tauri IPC 类型封装、中英文 i18n、共享 LibraryPanel 与暗黑玻璃主题
├── src-tauri/
│   ├── crates/ghost-core/  # 平台无关纯逻辑层（配置、library、布局、磁吸、躲避、resource_filter）
│   └── src/
│       ├── overlay/     # Win32 透明/穿透/无焦点与 30Hz 光标自动躲避引擎
│       ├── hotkeys.rs   # 全局热键注册与分发
│       └── lib.rs       # 单窗口非重叠双 Webview（chrome + stage）与托盘管理
├── extensions/
│   └── browser-companion/ # Edge / Chrome Manifest V3 一键摸鱼浏览器扩展
└── scripts/
    └── build-stage-bridge.mjs  # 将 src/adapters/runtime.ts 编译为 src-tauri/generated/stage-bridge.js
```

### 权限隔离与低内存优化
GhostTV 在单个无边框系统窗口中维护两个**非重叠**子 Webview：
- `chrome`：仅加载本地应用界面（`index.html`，由 `capabilities/chrome.json` 隔离，`local: true`、不设 `windows` 通配、禁 `remote`），拥有调用 GhostTV 控制命令的权限。
- `stage`：加载外部视频站点或本地首页（`player.html`，由 `capabilities/stage-local.json` 与严格 CSP 约束）。**远端视频页面永远无法调用 Tauri 特权 IPC**，Rust 仅通过单向 `eval` 向注入桥发送播放控制指令。
- 在 Windows 上，两个 Webview 共用**同一套 WebView2 环境**（复用同一组 Browser/GPU/Network 进程，收紧至 24 MB 磁盘/媒体缓存、V8 `optimize-for-size` 与 160 MB 堆上限，并禁用 BackForwardCache / Prerender2 / 遥测特性，同时保留独立的渲染进程以维持安全隔离）；40px `chrome` 顶栏默认启用低内存目标级别，穿透锁定隐藏顶栏或老板键/托盘隐藏窗口时自动挂起闲置渲染进程（`TrySuspend`），解锁或唤回时立即恢复（`Resume`）。此外默认开启可选的**游戏省内存模式**（`memory_saver`）：在纯净模式下调低 `stage` 的 WebView2 内存目标级别，通过原生 `WebResourceRequested` 过滤（仅针对观看页的 `IMAGE` / `XHR` / `FETCH` / `PING`，并在导航失败/取消时自动回滚活跃过滤 URL）拦截隐藏推荐图与已知统计上报、对音视频流零额外开销，安全释放隐藏 DOM 图片位图，并在小窗模式下温和倾向 720P 以节省内存与显存。
- 浏览器扩展本地交接服务仅绑定回环地址 `127.0.0.1:17892`，使用受保护 Windows `D:P` DACL 文件持久化 256 位随机配对密钥（启动时自动升级历史文件 ACL），完成双向认证（`GET /health?nonce=...` 的 `HMAC-SHA256` 挑战响应 + `POST /handoff` 在读取 body 前常量时间校验 `X-GhostTV-Token`），强制要求 `Content-Type: application/json`（否则返回 `415`），对每条连接施加总超时截止时间并在端口冲突时显式告警；同时严格校验 `Host` / 扩展 `Origin` 与视频域 Cookie 白名单，无任何 GET 读取接口，绝不读取/解密硬盘浏览器数据库，也绝不将密钥或 Cookie 写入日志、`config.json` 或 `ghosttv://` 链接。

## 本地开发与构建

### 环境要求
- Node.js 22+ 与 `pnpm`
- Rust 工具链（`rustup` / `cargo`）
- **Windows 原生构建**：Visual Studio C++ Build Tools + WebView2 Runtime（Windows 10/11 通常已预装）
- **Linux / WSL2 交叉编译 Windows**：`sudo apt install lld llvm clang nsis`、`rustup target add x86_64-pc-windows-msvc`、`cargo install --locked cargo-xwin`

### 常用命令

```bash
pnpm install
node scripts/bump-version.mjs --check  # 校验版本号与 CHANGELOG 同步
pnpm build:bridge     # 将站点适配器打包为 stage-bridge.js
pnpm lint             # ESLint 检查
pnpm typecheck        # TypeScript 类型检查
pnpm test             # 运行前端适配器、共享向量与工具单元测试
cargo test --manifest-path src-tauri/crates/ghost-core/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
pnpm tauri dev        # 本地启动桌面开发模式（Windows）
pnpm build:win        # 从 Linux / WSL2 交叉编译 Windows NSIS 安装包
```

## 参与贡献（新增站点适配器）

为 GhostTV 适配一个新视频网站（如 Vimeo、Niconico、Emby 等）只需新增 1 个独立 TypeScript 文件并同步共享 URL 匹配向量。详细步骤请查看 [CONTRIBUTING.md](./CONTRIBUTING.md)。

## 许可协议

[MIT + NO CLAUDE License (MITNC-1.0)](./LICENSE) © GhostTV Contributors
