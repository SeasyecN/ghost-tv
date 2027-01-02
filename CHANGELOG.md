# Changelog

All notable changes to **GhostTV** are documented in this file.

## v0.8.0 (2027-01-02)

### 亮点摘要 / Highlights
- **零轮询睡眠定时器（支持穿透锁定态托盘操控）**：新增纯 Rust 域模块 `ghost-core::sleep_timer`（`1–480` 分钟校验与 `pauseAndHide` / `pauseOnly` / `quitApp` 三种动作）及基于 `Mutex + Condvar` 的零轮询后台调度器（未启用时 0% CPU 与 0 唤醒，到期调用 `window.__GHOST_TV__.pauseOnly()` 避免次日唤出误自动续播）；控制中心与系统托盘同步新增「睡眠定时」控制（`15m / 30m / 45m / 60m / 90m`），顶栏在定时激活期展示零动效倒计时徽章并与控制中心共享时钟消除偏移。
- **配置与收藏安全备份（JSON 导出 / 合并导入 / 覆盖恢复）**：新增纯 Rust 版本化备份模块 `ghost-core::backup`（`ghosttv-config-backup` v1 契约、`256 KB` 上限、严格剔除配对码/Cookie/注册表自启与瞬时锁态）及 `export_config_backup` / `import_config_backup` IPC，支持保留现有收藏与自定义名称的「合并导入」及「覆盖恢复」，导入后主线程原子重注册热键并同步语言、托盘、主题与悬浮配置。
- **Omnibox 多搜索源切换 + 快捷前缀 + 光标躲避触发边距**：`GhostConfig` 新增向后兼容的 `searchEngine`（`bilibili` / `youtube` / `twitch`），地址栏与首页输入框支持按默认搜索源路由及 `b:` / `yt:` / `tw:` 行内直搜前缀；控制中心开放 `dodgePaddingPx`（`0–64 px`）滑块微调光标躲避灵敏边距。
- **本地多集播放列表队列 + 外挂 `.srt` / `.vtt` 字幕**：本地播放器支持多选或拖入多个视频自动按自然数字排序（如 `EP2` 在 `EP10` 前）、自动连播、上下集切换、右上角悬浮播放列表抽屉（不遮挡底部播放条）与精确 `ObjectURL` 回收；支持同批或随时拖入/载入 UTF-8 `.srt` / `.vtt` 外挂字幕（零依赖纯 TS 转 WebVTT、自动同名或语言后缀匹配与开关切换）。
- **系统深浅主题自适应、三层极光 GPU 动效与 Jellyfin/Plex 层叠修复**：新增 `themeMode`（`system` 默认 / `dark` / `light`）双极性语义设计系统（曜石深色 + 柔雾浅色 Windows 11 Mica 风格，自动跟随系统 `prefers-color-scheme` 并同步适配浏览器扩展弹窗），升级三球极光 + 斜向光带、站点自适应顶栏底缘光丝、青紫渐变填充滑块 `--range-progress`、全卡片零重渲染光标聚光灯、分段胶囊控件与磨砂拖拽释放浮层（折叠顶栏保持 **0 活跃动画**，支持 `prefers-reduced-motion`）；同步修复 Jellyfin `video.htmlvideoplayer` 与 Plex `[class*="VideoPlayer-"]` 嵌套固定定位遮挡控件问题及抽屉面板 `flex-shrink: 0` 纵向压缩缺陷。
- **Zero-Polling Sleep Timer, JSON Backup, Multi-Search & Dodge Margin, Local Playlists/Subtitles & System-Adaptive Dark/Light Themes**: Added a zero-polling `Mutex + Condvar` Sleep Timer (`ghost-core::sleep_timer` + tray submenu + shared-clock TopBar/Control Center controls with `pauseOnly()`), versioned JSON config/library backup export & Merge/Replace import (`ghost-core::backup`, strictly excluding secrets), default search engine switching (`bilibili`/`youtube`/`twitch`) + inline `b:`/`yt:`/`tw:` prefixes, `dodgePaddingPx` (`0–64 px`) sensitivity slider, natural-sorted multi-file local video playlists with zero-dependency `.srt → WebVTT` external subtitles, Jellyfin/Plex nested fixed-stacking fixes, and a full System/Dark/Light dual-polarity theme architecture (including the browser extension popup) with 3-orb GPU aurora, gradient-filled range sliders, site-adaptive hairline, cursor spotlights, and frosted drag-drop curtain (0 active animations on collapsed TopBar; full 16/16 layout + 22/22 interactive QA verified).

## v0.7.0 (2026-12-31)

### 亮点摘要 / Highlights
- **系统托盘「穿透锁定态」遥控子菜单**：新增双语实时刷新的 3 组托盘子菜单——**播放控制**（播放/暂停、静音切换、音量 `+10% / -10%`、倍速循环 `0.75x–2x`、弹幕开关）、**`16:9` 尺寸**（迷你 `416×274` / 标准 `560×355` / 中大 `720×445` / 宽屏 `960×580`）与**透明度**（`50% / 75% / 92% / 100%`），在 `window_ops.rs` 抽出共享 `apply_opacity`，锁定穿透态免解锁即可直接调节。
- **观看历史与收藏实时搜索 + 收藏自定义重命名（防覆盖）**：`ghost-core::library::LibraryItem` 新增向后兼容字段 `customTitle` 与 `rename_favorite`（清理控制字符、拒绝空标题、`update_item_title` 跳过已自定义项），接入 `rename_favorite` IPC；`LibraryPanel` 新增按标题/URL/站点名（简称）即时搜索框（条目 `≥4` 条或已有查询时展示）与收藏行内编辑（`Enter` 保存、`Esc` 取消、占位提示 `重命名收藏`）。
- **Kick / 斗鱼 / 抖音纯净模式层叠修复**：修复 Kick `<video id="video-player">` 嵌套在 `#video-holder` / `[data-testid="video-player"]` 内时仍强设 `position: fixed` 遮挡原生控制栏的层叠问题；移除斗鱼过期哈希类名 `.showdanmu-f560d4` 并解耦 `#js-player-main` 与内层 `#__h5player`；补充抖音 `[data-e2e="danmu-switch"]` / `.xgplayer-danmu-switch` 选择器并修复 `.xgplayer .douyin-player` 重复 `fixed` 堆叠。
- **曜石玻璃主题、零开销 GPU 动效与交互走查修复**：统一暗黑曜石玻璃设计令牌（发丝分隔线、顶部 `1px` 内高光、自定义青紫渐变滑块、翡翠呼吸徽章、录键脉冲环、主按钮斜向扫光、零重渲染光标跟随卡片聚光灯及展开/首页懒挂载双色极光）；全部动画仅操作 `transform` / `opacity`（顶栏折叠态 **0 个动画**），支持 `prefers-reduced-motion` 自动降级；修复控制中心 `Escape` 捕获阶段误关抽屉的优先级缺陷、修正错误横幅关闭按钮无障碍标签并优化弹窗 `276px` 横向零溢出。
- **Locked-Mode Tray Submenus, Library Search/Rename, Adapter Stacking Fixes & Obsidian-Glass GPU Motion**: Added bilingual live-updating tray submenus for Playback, 16:9 Size presets, and Opacity (sharing `apply_opacity`); added backward-compatible `customTitle` + `rename_favorite` IPC (protected against `DocumentTitleChanged` overwrites) and instant `title`/URL/site search in `LibraryPanel`; fixed nested `position: fixed` control-bar occlusion on Kick, Douyu, and Douyin while removing Douyu's stale hash class and adding Douyin danmaku selectors; rolled out a cohesive obsidian-glass theme with GPU-composited (`transform`/`opacity`-only) ambient aurora, cursor-spotlight cards, custom sliders, and `prefers-reduced-motion` fallback (0 animations when collapsed); fixed `Escape` capture priority so cancelling hotkey recording, rename, search, or omnibox edits keeps Control Center open, fixed error-banner dismissal accessibility/contrast, and eliminated the 15px horizontal overflow in the expanded extension popup.

## v0.6.0 (2026-12-30)

### 亮点摘要 / Highlights
- **音视频快捷键与 `16:9` 窗口尺寸预设**：新增 3 组向后兼容的全局热键——音量 `+10%`（`Ctrl+Alt+Shift+Equal`）、音量 `-10%`（`Ctrl+Alt+Shift+Minus`）与倍速循环 `0.75x–2x`（`Ctrl+Alt+Shift+S`，直播流自动跳过并给出 OSD 提示），单手小键盘（`NumpadMultiply` / `NumpadDivide` / `Numpad3`）与 F 键方案（`Alt+Equal` / `Alt+Minus` / `Alt+S`）同步支持；`ghost-core::layout` 新增 `WindowSizePreset`（迷你 `416×274` / 标准 `560×355` / 中大 `720×445` / 宽屏 `960×580`）与贴边锚定缩放 `resize_window_in_monitor`（向屏内展开、不越出工作区边界）；控制中心快捷遥控升级为对称 12 键网格（含「重置 1x」）并高亮当前对应的 `16:9` 尺寸档位。
- **零依赖应用内手动检查更新**：新增纯逻辑模块 `ghost-core::updater`（SemVer 2.0.0 比较、GitHub Release 摘要解析与严格官方链接白名单 `https://github.com/SeasyecN/ghost-tv/releases/`）与 Windows 原生 WinHTTP 实现（`winhttp.dll` 零额外 crate，自动遵循系统代理，5s/8s 超时与 256 KB 响应上限）；仅在用户手动点击「检查更新」时触发，绝不后台静默联网或自动下载/执行安装包，发现新版本后一键经系统默认浏览器打开官方 Releases 页面。
- **全流程样式、布局、交互与性能深度优化**：顶栏地址栏非编辑态精简展示域名路径（聚焦保留完整 URL 并支持 `Esc` 精准退出编辑）；控制中心双栏断点优化至 `≥720px` 避免 `560px` 标准窗热键标签挤压换行、`≤480px` 尺寸预设自动 `2×2` 对称排布，首页「更多站点」单行对齐；新增可关闭错误横幅、本地播放器倍速同步、全组件 `:focus-visible` 焦点环、`role="switch"` ARIA 语义及滑块 `45ms` 节流；后端实现 `WebResourceRequested` `AtomicBool` 无锁快路径、配置写盘移出 `AppState.runtime` 互斥锁、悬浮轮询自适应降频（隐身 `200ms` / 交互空闲 `100ms` / 穿透躲避满帧 `33ms`）以及 `document.hidden` 隐藏态暂停注入脚本轮询。
- **CI / Release 流水线升级至 Node 24**：将 `.github/workflows/ci.yml` 与 `release.yml` 升级至支持 Node 24 运行时的 GitHub Actions 主版本标签（`actions/checkout@v7`、`actions/setup-node@v7`、`actions/upload-artifact@v7`、`pnpm/action-setup@v6`、`softprops/action-gh-release@v3`）。
- **Audio/Speed Controls, 16:9 Size Presets, Zero-Dependency Manual Updater & Full-Flow Polish**: Added 3 backward-compatible volume/speed hotkeys (`volumeUp`/`volumeDown`/`cycleSpeed`, with live-stream guards and updated Numpad/F-Key presets), 4 `16:9` monitor-anchored window presets (`Small`/`Medium`/`Large`/`XLarge`) with active-preset highlighting, and a balanced 12-button Quick Controls grid including `1x Speed`; added an opt-in WinHTTP manual update checker (`ghost-core::updater` + `src-tauri/src/updater.rs`) with strict GitHub Releases URL allowlisting and zero auto-download/background network calls; polished responsive TopBar/drawer/home layouts, compact unfocused omnibox display, keyboard focus rings, ARIA switches, and slider throttling; eliminated mutex contention on `WebResourceRequested` and config disk writes, added adaptive idle polling in `OverlayEngine`, paused hidden stage DOM checks, and upgraded CI/Release workflows to Node 24 Actions.

## v0.5.1 (2026-12-27)

### 亮点摘要 / Highlights
- **零注入 Win32 置顶 Z-order 守护（修复 [#3](https://github.com/SeasyecN/ghost-tv/issues/3)）**：新增纯逻辑状态机 `ghost-core::topmost::TopmostGuard` 与 Win32 `ensure_topmost_if_occluded`，在检测到前景切入外部无边框游戏（如 LOL 对局新窗口 `League of Legends.exe`）时立即探测并在 `450ms` 后二次复核，平时按 `750ms` 轻量巡检，仅在丢失 `WS_EX_TOPMOST` 或被非自身/非瞬态菜单窗口覆盖时以 `SWP_NOACTIVATE` 重申置顶（连续 3 次抗拒自动退避至 `2.5s`，零注入、不抢焦点、不遮挡托盘/右键菜单）；同时修复老板键/托盘重新呼出窗口时跳过置顶的问题。
- **虎牙纯净模式实机修复 & 扩展白名单扩至虎牙 / 斗鱼（响应 [#2](https://github.com/SeasyecN/ghost-tv/issues/2)）**：实机核查虎牙直播间与赛事房 DOM 后，移除会误伤 `body.sidebar-min` 的隐藏规则，改为仅提升 `#videoContainer` 铺满视口、隐藏赛事横幅与礼物栏并保留悬停呼出原生画质/音量/弹幕栏；同步将安全 Cookie 白名单（`ghost-core::session` 与伴侣扩展 `manifest.json`/`handoff.js`）扩展至 `.huya.com` 与 `.douyu.com`，并在扩展弹窗明确标注当前站点是否支持登录态同步及浏览模式登录指引。
- **应用内 30 秒新手教程、直观鼠标遥控与单手热键预设（响应 [#2](https://github.com/SeasyecN/ghost-tv/issues/2)）**：首页头部与顶栏 `?` 按钮及抽屉「控制中心 | 新手教程」页签提供双语 4 步快速上手指南（含无边框窗口、管理员权限一致性、高清登录与解锁说明）；顶栏新增播放/暂停与静音按钮（窄窗自动隐藏确保 `320px` 零溢出），控制中心顶部新增「鼠标快捷遥控」面板（含 `cycle_corner` IPC 与一键切浏览模式登录）与透明度 `-10% / +10%` 步进按钮；热键面板新增一键切换 **默认防冲突 / 单手小键盘 / 单手 F 键** 预设；双语 README 顶部同步补充 30 秒上手指南。
- **Topmost Z-Order Guard, Huya/Douyu Session Sync, Quick Guide & One-Handed Presets**: Added a zero-injection Win32 topmost Z-order guard (`ghost-core::topmost` + `ensure_topmost_if_occluded`) with foreground-change follow-up, transient-menu filtering, backoff, and show-restore topmost reassertion to keep GhostTV above borderless games like League of Legends; fixed Huya pure-mode CSS (`body.sidebar-min` removal, `#videoContainer` framing, preserved `#player-ctrl-wrap`); expanded mutually authenticated cookie sync to `.huya.com` and `.douyu.com` with explicit popup status hints; added an in-app 30-second Quick Guide, top-bar/drawer mouse remote controls (`cycle_corner` IPC, opacity steppers), and one-click Numpad/F-Key hotkey presets.

## v0.5.0 (2026-12-25)

### 亮点摘要 / Highlights
- **Windows 开机自启（零额外依赖）& 记住穿透锁定状态**：新增 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\GhostTV` 写入/移除（免管理员权限、启动时同步注册表实时状态、失败明确报错而不静默翻开开关），并新增默认关闭的「启动时记住穿透锁定状态」（仅在启用且状态变更时落盘，系统托盘始终可随时解锁）。
- **多显示器目标屏幕切换**：`ghost-core::layout` 新增 `center_window_on_monitor`（兼容负坐标与超大窗口钳制）与 `find_current_monitor_index`（中心包含 → 最大重叠 → 最近中心距）；设置抽屉新增「目标显示器」药丸与刷新按钮一键居中移屏，托盘菜单新增动态「移至下一块屏幕」避免热插拔导致菜单索引失效。
- **零依赖中英文 i18n 资源层与实时切换（`zh-CN` / `en-US`）**：新增 `Locale` 配置（持久化于 `config.json`，兼容旧配置默认简体中文）、Rust `src-tauri/src/i18n.rs` 与类型化前端词典 `src/shared/i18n.ts`（含键一致性单测）；设置面板顶部提供并排 `中文 | English` 切换，实时刷新顶栏、抽屉、首页、托盘菜单与 tooltip、OSD Toast（含注入桥 `setLocale`）、显示器标签、扩展安装提示及 IPC 错误文案。
- **Autostart, Remember Click-Through, Multi-Monitor Switcher & Bilingual i18n**: Added zero-dependency Windows `HKCU\...\Run` autostart with explicit error feedback and opt-in `rememberClickThrough` startup lock restore; added pure-Rust multi-monitor placement, `get_monitors`/`move_to_monitor` IPC, settings switcher, and dynamic tray "Move to Next Display"; added zero-dependency `zh-CN` / `en-US` localization across the UI, tray menu (live `set_text`), OSD toasts (bridge `setLocale`), display labels, extension installer, and IPC errors with key-parity tests.

## v0.4.0 (2026-12-25)

### 亮点摘要 / Highlights
- **新增 6 个站点适配器（斗鱼 / 虎牙 / 抖音网页版 / Kick / Jellyfin / Plex）**：覆盖桌面端适配器（含自建实例 `matchUrl` 检测）、共享 `watch-page-vectors.json` 校验、`ghost-core` `resource_filter` 端口与 `#` 路由解析、首页紧凑「更多站点」药丸栏（保留顶部 2×2 主力卡片）以及浏览器扩展悬浮 `👻 摸鱼` 胶囊（仅扩展 5 个公网固定域与 `app.plex.tv`，**Cookie 白名单仍严格限定 `.bilibili.com` / `.youtube.com` / `.twitch.tv`，不添加 `<all_urls>`**）。
- **观看历史与快捷收藏**：新增 `ghost-core::library` 模块、WebView2 `DocumentTitleChanged` 标题采集与 5 个 IPC 命令；首页与设置抽屉共用 `LibraryPanel`（支持最近观看、收藏置顶、删除、二次确认清空），顶栏新增收藏星标，统一去重常见追踪查询参数（`vd_source`、`trackid` 等）并清理 `-bilibili` 后缀，同时过滤 OAuth/搜索等非内容页写入 `lastUrl`。
- **本地视频续播 & 热键录制增强**：本地视频播放器支持最多 30 条断点续播记录，首页热键速览扩充至 8 项；热键录制器新增支持 `NumpadEnter` 与媒体键。
- **安全与稳定性加固（P1 / P2）**：插件释放路径按原始 `/` 段显式拒绝 `.` 与 `..`；Windows `handoff-pairing.json` 写入时启用受保护 `D:P` DACL 并在启动时自动升级历史文件 ACL；`/handoff` 强制校验 `Content-Type: application/json`（否则返回 `415`）；拆分 `chrome.json` / `stage-local.json` 能力文件（不设 `windows`、禁 `remote`、仅 `local: true`）并收紧 CSP；`ActivePageUrlTracker` 在导航失败/取消时回滚而不覆盖新导航；TopBar 在 320px 最小宽度下保持全部按钮可见；统一托盘、OSD 与报错文案为简体中文。
- **New Site Adapters, Library, Local Resume & Security Hardening**: Added Douyu, Huya, Douyin Web, Kick, Jellyfin, and Plex adapters with shared watch-page vectors and companion pill support (cookie whitelist unchanged and no `<all_urls>`); added Watch History & Favorites with tracking-param deduplication and non-content `lastUrl` filtering; added local video resume and `NumpadEnter`/media-key hotkey recording; hardened extension path checks, Windows pairing-file `D:P` DACL (including startup upgrade), mandatory `Content-Type: application/json`, split local-only capabilities + strict CSP, failed-navigation filter URL rollback, 320px TopBar layout, `zh-CN` copy, and CI verification for `CHANGELOG.md` sync, `src-tauri` tests, and capability isolation.

## v0.3.3 (2026-12-25)

### 亮点摘要 / Highlights
- **WebView2 全局内存与缓存瘦身**：保持 `chrome` 与 `stage` 共用单一 WebView2 环境不变，关闭 `BackForwardCache`、`Prerender2` 与后台遥测（防止连续刷视频后历史页面常驻内存）；磁盘与媒体缓存从 64 MB 收紧至 24 MB，V8 堆限制调至 160 MB 并启用 `--optimize-for-size`。
- **「游戏省内存模式」开关（默认开启）& 原生观看页轻量拦截**：在设置面板新增「游戏省内存模式」，开启后视频 `stage` WebView2 同步启用原生 `MEMORY_USAGE_TARGET_LEVEL_LOW`；仅对 `IMAGE / XHR / FETCH / PING` 注册轻量 `WebResourceRequested` 拦截（视频流 `MEDIA` 零经过），在纯净模式观看页拦截广告埋点与隐藏侧栏推荐图/头像，同时严格保护视频流、字幕、弹幕、B站头像弹幕/封面、YouTube 观看记录（`/api/stats/watchtime`）与登录验证码。
- **模块化站点适配器位图释放 & 小窗优先 720P**：安全移除隐藏区域 `<img>` 与 `<picture><source srcset>` 的图片源以释放已解码位图（跳过 `data:` 占位图、不破坏 Vue/Polymer DOM，关闭模式自动恢复）；小窗（宽度 ≤ 960px）对每个视频仅在播放器就绪后温和尝试一次切 720P，绝不与用户手动选高画质冲突。
- **Codex 审查边界加固**：解锁后若用户手动 Alt+Tab 切往其他软件再重锁不再强行抢回旧游戏焦点；窗口宽度贴满屏幕时四角切换自动跳过重合坐标不卡死；NumLock 关闭时拒绝误录小键盘数字/小数点键并给出明确提示。
- **WebView2 Memory Saver, Watch-Page Filtering & Edge-Case Hardening**: Disabled `BackForwardCache`/`Prerender2`, tightened disk/media caches to 24 MB and V8 heap to 160 MB (`--optimize-for-size`), added a default-on Game Memory Saver toggle (`MEMORY_USAGE_TARGET_LEVEL_LOW` on `stage`, watch-page `WebResourceRequested` filtering with strict playback/danmaku/watch-history allowlists, safe `<img>`/`<picture>` bitmap release, and single-shot compact-window 720P hint), plus focus-restore, coincident-corner, and NumLock-off hotkey recorder fixes.

## v0.3.2 (2026-12-24)

### 亮点摘要 / Highlights
- **FPS / 3D 锁视角智能识别，消除光标躲避误触发**：结合标准 Win32 `GetCursorInfo` 与 `GetClipCursor`（100% 零注入），在游戏隐藏光标或将光标锁定于极小中心区域（≤ 8×8 px）时自动暂停光标躲避，彻底解决对枪/甩镜头时小电视乱闪或卡死在 10% 透明的问题；按 `Esc / Tab / Alt / M` 呼出背包或菜单恢复鼠标后，光标躲避瞬间自动恢复生效。
- **解锁自动唤出鼠标 → 重锁免 Alt+Tab 秒回游戏**：新增「解锁唤出鼠标，重锁回游戏」焦点闭环（默认开启，可在设置面板随时关闭）。在 FPS/3D 锁视角下按解锁热键时自动记录当前前台游戏窗口并激活小电视以释放游戏鼠标锁；操作完重新锁定穿透后自动归还焦点给游戏（校验窗口存活、可见且未最小化）。
- **纯键盘「一键四角瞬移」& 小键盘单键录键**：新增全局热键 `Ctrl + Alt + Shift + C`（同步加入托盘菜单），在不抢游戏焦点、不退出穿透锁定的前提下按「右上 → 右下 → 左下 → 左上」顺时针切角躲避游戏 HUD/小地图遮挡；热键录制器扩展支持 `Numpad0–9` 及小键盘运算键，功能键与小键盘均支持单键直接录制，方便单手游戏操作。
- **FPS/3D Locked-Camera Polish & Corner Cycling**: Added zero-injection `GetCursorInfo`/`GetClipCursor` hidden-cursor & camera-lock detection to prevent false dodge flickering, automatic focus capture/restore when unlocking/relocking click-through (`restoreGameFocus`, default on), a keyboard-only clockwise `cycleCorner` hotkey (`Ctrl+Alt+Shift+C`) + tray action, and single-key Numpad support in the hotkey recorder.

## v0.3.1 (2026-12-24)

### 亮点摘要 / Highlights
- **安全加固：本地环回双向认证 & 端口冲突显式告警**：为 `127.0.0.1:17892` 交接服务引入本机持久化 256 位随机配对密钥（Windows `BCryptGenRandom`，绝不写入 `config.json`/日志/Git）。浏览器扩展在发送任何 Cookie 前强制先通过 `GET /health?nonce=...` 的 `HMAC-SHA256` 挑战响应验证对端身份；服务端在读取 body 前校验 `Host`、扩展 `Origin` 与 `X-GhostTV-Token`，对整条 TCP 连接设置绝对截止时间防止慢连接占槽 DoS，并在端口被占用时显式提示用户。内置一键安装自动写入本机 `pairing.json` 全程无感，设置抽屉同时提供配对码复制/重新生成以兼容手动解压 zip。
- **安全加固：消除裸 EXE 劫持与网页脚本伪造点击**：`explorer.exe` 改用 `GetWindowsDirectoryW` 绝对路径，Edge/Chrome 仅接受可信绝对路径及经校验的 `App Paths` 注册表项；扩展悬浮胶囊改用 `closed` Shadow DOM、校验 `event.isTrusted` 并增加防连点节流。
- **并发与状态机全面修复**：统一主线程按代次调度布局、显隐与 WebView2 `TrySuspend` 回调，仅在真实 `visible -> hidden` 转换时推进 `visibility_seq`；`OverlayEngine` 采用单写者 + `alpha_gen` 并在写入前重申 `WS_EX_LAYERED`；`pending_seek` 绑定目标 URL、导航代次与 WebView2 `NavigationId`/`IsSuccess`；支持 HTTP/URI 同 `requestId` 去重、同 URL 注入 Cookie 后 `Reload()`、显式解除已有 Ghost 锁，并完整反馈 Cookie 写入成功/过滤/失败数量；冷启动轮询延长至约 12 秒并在收到确认 ACK 后再暂停原视频。
- **低冲突默认热键 & 实时录键器**：默认全局热键升级为低冲突的 `Ctrl + Alt + Shift + *`，设置抽屉新增点击录键、单条禁用、一键恢复默认与逐条冲突高亮。
- **Security, Concurrency Hardening & Hotkey Recorder**: Added mutual `HMAC-SHA256` pairing auth with absolute TCP deadlines and port-conflict warnings, eliminated bare-executable search-path hijacking, hardened the companion extension (`closed` Shadow DOM, `isTrusted` checks, ACK-before-pause, 12s cold-start retries, Cookie failure reporting), serialized main-thread layout/visibility/alpha/navigation state machines, and upgraded defaults to `Ctrl+Alt+Shift+*` with an interactive hotkey recorder.

## v0.3.0 (2026-12-23)

### 亮点摘要 / Highlights
- **浏览器视频站 Session 一键同步 & 免弹窗直连**：浏览器扩展通过官方 `chrome.cookies` API 仅读取当前视频页对应的白名单域名（`.bilibili.com` / `.youtube.com` / `.twitch.tv`，严禁 `.google.com` 或读取/解密硬盘 Cookie 数据库），经本机写专用环回交接服务（`127.0.0.1:17892`，强制校验扩展 `Origin`）直写 WebView2 原生 `CookieManager`，运行中秒切续播且彻底消灭 Edge「是否打开 GhostTV？」系统弹窗；未运行时自动回退 `ghosttv://` 冷启动并在就绪后补发登录态同步。
- **软件内置浏览器扩展 + 一键拉起安装**：安装版与单文件绿色便携版均已直接内嵌浏览器扩展源码（免下载 zip）；在首页或设置抽屉点击「一键安装 Edge 插件 / 安装 Chrome 插件」即可自动释放插件到 `%LOCALAPPDATA%\GhostTV\browser-extension\`、复制路径并拉起浏览器扩展页。
- **Browser Session Sync, Popup-Free Direct Connect & Built-in Extension Installer**: Added loopback handoff (`127.0.0.1:17892`) with strict extension-origin checks and whitelisted WebView2 `CookieManager` injection, plus a bundled browser companion installer embedded directly inside both the NSIS installer and portable `.exe`.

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
