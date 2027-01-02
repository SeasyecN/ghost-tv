export type AppLocale = "zh-CN" | "en-US";
export type SearchEngineLocaleKey = "bilibili" | "youtube" | "twitch";

export interface Messages {
  readonly localeName: string;
  readonly dragWindow: string;
  readonly back: string;
  readonly reload: string;
  readonly homeLocalVideo: string;
  readonly currentAdapter: string;
  readonly omniboxPlaceholder: string;
  readonly omniboxPlaceholderFor: (engine: SearchEngineLocaleKey) => string;
  readonly openUrlFailed: string;
  readonly favoritePage: string;
  readonly unfavoritePage: string;
  readonly favoriteUpdateFailed: string;
  readonly pureMode: string;
  readonly pureModeHintTitle: string;
  readonly playPauseTitle: string;
  readonly toggleMuteTitle: string;
  readonly quickGuideBtnTitle: string;
  readonly opacityChipTitle: string;
  readonly lockClickThroughTitle: string;
  readonly ghostLabel: string;
  readonly settingsAndHotkeys: string;
  readonly hideToTrayTitle: string;
  readonly hideWindowTitle: string;
  readonly quitAppTitle: string;
  readonly drawerTitle: string;
  readonly drawerTabSettings: string;
  readonly drawerTabGuide: string;
  readonly anticheatBadge: string;
  readonly closeDrawer: string;
  readonly dismissNoticeTitle: string;
  readonly quickControlsHeading: string;
  readonly quickBtnPlayPause: string;
  readonly quickBtnSeekBack: string;
  readonly quickBtnSeekForward: string;
  readonly quickBtnVolDown: string;
  readonly quickBtnVolUp: string;
  readonly quickBtnMute: string;
  readonly quickBtnSpeed: string;
  readonly quickBtnResetSpeed: string;
  readonly quickBtnDanmaku: string;
  readonly quickBtnCorner: string;
  readonly quickBtnBrowseMode: string;
  readonly quickBtnPureMode: string;
  readonly quickBtnLock: string;
  readonly sizePresetLabel: string;
  readonly sizePresetSmall: string;
  readonly sizePresetMedium: string;
  readonly sizePresetLarge: string;
  readonly sizePresetXLarge: string;
  readonly resizeWindowFailed: string;
  readonly sleepTimerLabel: string;
  readonly sleepTimerOff: string;
  readonly sleepTimerActionPauseHide: string;
  readonly sleepTimerActionPauseOnly: string;
  readonly sleepTimerActionQuit: string;
  readonly sleepTimerRemaining: (minutes: number) => string;
  readonly sleepTimerChipTitle: (minutes: number) => string;
  readonly sleepTimerFailed: string;
  readonly quickBrowseLoginTip: string;
  readonly opacityDownBtn: string;
  readonly opacityUpBtn: string;
  readonly numLockOffNotice: string;
  readonly saveHotkeyFailed: string;
  readonly hotkeyPresetLabel: string;
  readonly hotkeyPresetDefault: string;
  readonly hotkeyPresetNumpad: string;
  readonly hotkeyPresetFunction: string;
  readonly hotkeyPresetAppliedFailed: string;
  readonly guideHeading: string;
  readonly guideSub: string;
  readonly guideStep1Title: string;
  readonly guideStep1Desc: string;
  readonly guideStep2Title: string;
  readonly guideStep2Desc: string;
  readonly guideStep3Title: string;
  readonly guideStep3Desc: string;
  readonly guideStep4Title: string;
  readonly guideStep4DescPrefix: string;
  readonly guideStep4DescSuffix: string;
  readonly guideGoControlsBtn: string;
  readonly guideToggleHomeBtn: string;
  readonly guideCloseHomeBtn: string;
  readonly overlaySection: string;
  readonly languageLabel: string;
  readonly languageSub: string;
  readonly themeLabel: string;
  readonly themeSub: string;
  readonly themeSystem: string;
  readonly themeDark: string;
  readonly themeLight: string;
  readonly searchEngineLabel: string;
  readonly searchEngineSub: string;
  readonly searchEngineBilibili: string;
  readonly searchEngineYouTube: string;
  readonly searchEngineTwitch: string;
  readonly windowOpacity: string;
  readonly cursorDodgeLabel: string;
  readonly cursorDodgeSub: string;
  readonly cursorDodgeAria: string;
  readonly dodgeOpacityLabel: string;
  readonly dodgePaddingLabel: string;
  readonly restoreFocusLabel: string;
  readonly restoreFocusSub: string;
  readonly restoreFocusAria: string;
  readonly pureModeLabel: string;
  readonly pureModeSub: string;
  readonly pureModeAria: string;
  readonly memorySaverLabel: string;
  readonly memorySaverSub: string;
  readonly memorySaverAria: string;
  readonly edgeSnapLabel: string;
  readonly edgeSnapSub: string;
  readonly edgeSnapAria: string;
  readonly minimizeToTrayLabel: string;
  readonly minimizeToTraySub: string;
  readonly minimizeToTrayAria: string;
  readonly bossPauseLabel: string;
  readonly bossPauseSub: string;
  readonly bossPauseAria: string;
  readonly autostartLabel: string;
  readonly autostartSub: string;
  readonly autostartAria: string;
  readonly autostartFailed: string;
  readonly rememberLockLabel: string;
  readonly rememberLockSub: string;
  readonly rememberLockAria: string;
  readonly targetDisplayLabel: string;
  readonly refresh: string;
  readonly listMonitorsFailed: string;
  readonly moveMonitorFailed: string;
  readonly moveMonitorTitlePrefix: string;
  readonly singleMonitorHint: string;
  readonly hotkeysHeading: string;
  readonly resetHotkeysTitle: string;
  readonly resetDefaults: string;
  readonly conflictTag: string;
  readonly recordingPrompt: string;
  readonly recordingTitle: string;
  readonly clickToRecordTitle: string;
  readonly disabledLabel: string;
  readonly disableLabel: string;
  readonly disableHotkeyTitle: string;
  readonly disableHotkeyFailed: string;
  readonly resetHotkeyFailed: string;
  readonly hotkeyConflictWarning: string;
  readonly hotkeyLabels: {
    readonly toggleClickThrough: string;
    readonly bossKey: string;
    readonly cycleCorner: string;
    readonly playClipboard: string;
    readonly playPause: string;
    readonly seekBackward: string;
    readonly seekForward: string;
    readonly opacityUp: string;
    readonly opacityDown: string;
    readonly togglePureMode: string;
    readonly toggleDanmaku: string;
    readonly toggleMute: string;
    readonly volumeUp: string;
    readonly volumeDown: string;
    readonly cycleSpeed: string;
  };
  readonly portConflictWarning: string;
  readonly companionHeading: string;
  readonly preparing: string;
  readonly installEdgeBtn: string;
  readonly installChromeBtn: string;
  readonly openFolderBtn: string;
  readonly companionQuickTip: string;
  readonly copiedBookmarklet: string;
  readonly copyBookmarkletFailed: string;
  readonly bookmarkletBtn: string;
  readonly playClipboardPrefix: string;
  readonly pairingMissingNotice: string;
  readonly copyPairingFailed: string;
  readonly readPairingFailed: string;
  readonly pairingCopiedNotice: string;
  readonly copiedPairingBtn: string;
  readonly copyPairingBtn: string;
  readonly regenPairingBtn: string;
  readonly regenPairingCopied: string;
  readonly regenPairingNoCopy: string;
  readonly regenPairingFailed: string;
  readonly adaptersHeading: string;
  readonly localHomePill: string;
  readonly resetWindowBtn: string;
  readonly quitGhostTvBtn: string;
  readonly currentVersionPrefix: string;
  readonly checkUpdatesBtn: string;
  readonly checkingUpdatesBtn: string;
  readonly updateUpToDatePrefix: string;
  readonly updateAvailablePrefix: string;
  readonly openReleasePageBtn: string;
  readonly checkUpdatesFailed: string;
  readonly openReleaseFailed: string;
  readonly backupHeading: string;
  readonly backupSub: string;
  readonly exportBackupBtn: string;
  readonly importMergeBtn: string;
  readonly importReplaceBtn: string;
  readonly backupExportedNotice: (filename: string) => string;
  readonly exportBackupFailed: string;
  readonly importBackupSuccess: (favorites: number, history: number) => string;
  readonly importBackupFailed: string;
  readonly historyTab: string;
  readonly favoritesTab: string;
  readonly confirmClearBtn: string;
  readonly clearHistoryBtn: string;
  readonly clearHistoryFailed: string;
  readonly emptyHistory: string;
  readonly emptyFavorites: string;
  readonly openPageFailed: string;
  readonly pinnedTitle: string;
  readonly pinTitle: string;
  readonly pinFailed: string;
  readonly unfavoriteTitle: string;
  readonly addFavoriteTitle: string;
  readonly removeFavoriteTitle: string;
  readonly removeHistoryTitle: string;
  readonly removeItemFailed: string;
  readonly librarySearchPlaceholder: string;
  readonly librarySearchClearTitle: string;
  readonly libraryNoMatches: string;
  readonly renameFavoriteTitle: string;
  readonly renameSaveTitle: string;
  readonly renameCancelTitle: string;
  readonly renameEmptyError: string;
  readonly renameFailed: string;
  readonly playerTitle: string;
  readonly playerSub: string;
  readonly playClipboardTitlePrefix: string;
  readonly playClipboardBtn: string;
  readonly resumeLastBtn: string;
  readonly playerPlaceholder: string;
  readonly playBtn: string;
  readonly invalidUrlFallback: string;
  readonly siteDescBilibili: string;
  readonly siteDescYoutube: string;
  readonly siteDescTwitch: string;
  readonly siteDescDefault: string;
  readonly localVideoTitle: string;
  readonly localVideoDesc: string;
  readonly localPlaylistBtn: string;
  readonly localPrevBtn: string;
  readonly localNextBtn: string;
  readonly localSubtitleBtn: string;
  readonly localSubtitleOn: string;
  readonly localSubtitleOff: string;
  readonly localSubtitleLoaded: (name: string) => string;
  readonly localSubtitleLoadFailed: string;
  readonly localAddFilesBtn: string;
  readonly localRemoveTrackTitle: string;
  readonly localNoPlayableDrop: string;
  readonly localDropHintTitle: string;
  readonly localDropHintSub: string;
  readonly extraSitesLabel: string;
  readonly selfHostedSuffix: string;
  readonly selfHostedTitlePrefix: string;
  readonly selfHostedTitleSuffix: string;
  readonly companionBarTitle: string;
  readonly companionBarSub: string;
  readonly chromeBtn: string;
  readonly hotkeyStripDrag: string;
  readonly resumePrefix: string;
  readonly clipboardFallbackError: string;
  readonly extensionInstallFallbackError: string;
  readonly hotkeyStripLabels: {
    readonly toggleClickThrough: string;
    readonly bossKey: string;
    readonly cycleCorner: string;
    readonly playClipboard: string;
    readonly playPause: string;
    readonly togglePureMode: string;
    readonly toggleDanmaku: string;
    readonly toggleMute: string;
  };
  readonly relativeJustNow: string;
  readonly relativeMinutesAgo: (n: number) => string;
  readonly relativeHoursAgo: (n: number) => string;
  readonly relativeDaysAgo: (n: number) => string;
}

const ZH_CN: Messages = {
  localeName: "中文",
  dragWindow: "拖动移动窗口",
  back: "返回",
  reload: "刷新当前页",
  homeLocalVideo: "首页 / 本地视频",
  currentAdapter: "当前适配器：",
  omniboxPlaceholder: "粘贴链接 / BV号 / 搜 B站...",
  omniboxPlaceholderFor: (engine) =>
    engine === "youtube"
      ? "粘贴链接 / BV号 / 搜 YouTube (yt:/tw:/b:)..."
      : engine === "twitch"
        ? "粘贴链接 / BV号 / 搜 Twitch (yt:/tw:/b:)..."
        : "粘贴链接 / BV号 / 搜 B站 (yt:/tw:)...",
  openUrlFailed: "无法打开该地址。",
  favoritePage: "收藏当前页面",
  unfavoritePage: "取消收藏当前页面",
  favoriteUpdateFailed: "更新收藏失败。",
  pureMode: "纯净小电视模式",
  pureModeHintTitle: "纯净小电视模式（关闭可切回浏览模式登录账号/切换画质）",
  playPauseTitle: "播放 / 暂停",
  toggleMuteTitle: "静音 / 取消静音",
  quickGuideBtnTitle: "新手 30 秒操作教程",
  opacityChipTitle: "滚轮调节透明度，点击打开设置",
  lockClickThroughTitle: "锁定鼠标穿透并隐藏顶栏",
  ghostLabel: "穿透",
  settingsAndHotkeys: "设置、快捷按钮与热键",
  hideToTrayTitle: "隐身到托盘",
  hideWindowTitle: "隐藏到系统托盘",
  quitAppTitle: "退出 GhostTV",
  drawerTitle: "GhostTV 控制中心",
  drawerTabSettings: "控制中心",
  drawerTabGuide: "新手教程",
  anticheatBadge: "零注入 · 防作弊安全",
  closeDrawer: "返回画面 (Esc)",
  dismissNoticeTitle: "关闭提示",
  quickControlsHeading: "鼠标快捷遥控",
  quickBtnPlayPause: "播放 / 暂停",
  quickBtnSeekBack: "快退 10 秒",
  quickBtnSeekForward: "快进 10 秒",
  quickBtnVolDown: "音量 -10%",
  quickBtnVolUp: "音量 +10%",
  quickBtnMute: "静音切换",
  quickBtnSpeed: "倍速切换",
  quickBtnResetSpeed: "重置 1x",
  quickBtnDanmaku: "弹幕开关",
  quickBtnCorner: "四角瞬移",
  quickBtnBrowseMode: "切浏览模式",
  quickBtnPureMode: "切纯净模式",
  quickBtnLock: "穿透锁定",
  sizePresetLabel: "16:9 尺寸：",
  sizePresetSmall: "迷你",
  sizePresetMedium: "标准",
  sizePresetLarge: "中大",
  sizePresetXLarge: "宽屏",
  resizeWindowFailed: "调整窗口尺寸失败，请稍后重试。",
  sleepTimerLabel: "睡眠定时：",
  sleepTimerOff: "关闭",
  sleepTimerActionPauseHide: "暂停并隐身",
  sleepTimerActionPauseOnly: "仅暂停",
  sleepTimerActionQuit: "退出应用",
  sleepTimerRemaining: (m) => `剩余约 ${m} 分钟`,
  sleepTimerChipTitle: (m) => `睡眠定时运行中（剩余约 ${m} 分钟），点击管理`,
  sleepTimerFailed: "设置睡眠定时失败，请稍后重试。",
  quickBrowseLoginTip:
    "直播显示标清或需要登录？点击「切浏览模式」即可显示网页登录按钮，登录一次后自动记住高画质。",
  opacityDownBtn: "-10%",
  opacityUpBtn: "+10%",
  numLockOffNotice: "请先开启小键盘 NumLock 后再录制小键盘数字或小数点键。",
  saveHotkeyFailed: "保存快捷键失败，请稍后重试。",
  hotkeyPresetLabel: "快捷预设：",
  hotkeyPresetDefault: "默认防冲突",
  hotkeyPresetNumpad: "单手小键盘",
  hotkeyPresetFunction: "单手 F 键",
  hotkeyPresetAppliedFailed: "应用快捷键预设失败，请稍后重试。",
  guideHeading: "30 秒快速上手",
  guideSub: "零注入防作弊安全 · 四步玩转悬浮小电视",
  guideStep1Title: "1. 游戏切为「无边框窗口」",
  guideStep1Desc:
    "独占全屏会盖住所有零注入置顶窗口，请在游戏内选「无边框窗口模式」。若游戏或 WeGame 以管理员权限运行，请关闭其管理员启动或同步以管理员运行 GhostTV。",
  guideStep2Title: "2. 虎牙/B站等看高清与自动登录",
  guideStep2Desc:
    "安装内置浏览器插件可一键发送并安全同步 B站 / YouTube / Twitch / 虎牙 / 斗鱼 登录态。若客户端内打开直播仍为标清，点顶栏电视图标切回「浏览模式」登录一次即可持久记住高画质。",
  guideStep3Title: "3. 直观鼠标按钮与窗口调节",
  guideStep3Desc:
    "拖动左上角 GhostTV 移动窗口（靠近边缘自动磁吸）；顶栏自带播放/静音/纯净切换，点滑块图标打开控制中心可使用全部鼠标遥控按钮；悬停顶栏百分比滚动滚轮可调透明度。",
  guideStep4Title: "4. 幽灵穿透锁定与随时解锁",
  guideStep4DescPrefix: "点紫色「穿透」锁定后顶栏隐藏、点击直穿进游戏。随时按 ",
  guideStep4DescSuffix:
    " 或右键右下角系统托盘图标即可解锁。觉得默认四键太长？在「控制中心 → 全局热键」可一键切换到单手小键盘或 F 功能键方案。",
  guideGoControlsBtn: "去选单手热键 / 装插件",
  guideToggleHomeBtn: "新手教程",
  guideCloseHomeBtn: "收起教程",
  overlaySection: "悬浮与幽灵躲避",
  languageLabel: "界面语言",
  languageSub: "同步切换控制中心、首页、托盘与提示文案",
  themeLabel: "外观主题",
  themeSub: "自动跟随 Windows 系统深浅主题，或手动锁定",
  themeSystem: "跟随系统",
  themeDark: "曜石深色",
  themeLight: "柔雾浅色",
  searchEngineLabel: "默认搜索源",
  searchEngineSub: "地址栏直接输关键词时使用（也支持 b: / yt: / tw: 前缀）",
  searchEngineBilibili: "B站",
  searchEngineYouTube: "YouTube",
  searchEngineTwitch: "Twitch",
  windowOpacity: "窗口透明度",
  cursorDodgeLabel: "光标靠近自动虚化躲避",
  cursorDodgeSub: "穿透模式下鼠标移入画面自动变极淡",
  cursorDodgeAria: "切换光标自动躲避",
  dodgeOpacityLabel: "躲避时透明底限",
  dodgePaddingLabel: "躲避触发边距",
  restoreFocusLabel: "解锁唤出鼠标，重锁回游戏",
  restoreFocusSub: "FPS/3D 锁视角下，解锁穿透自动切出鼠标，重新锁定免 Alt+Tab 回到游戏",
  restoreFocusAria: "切换解锁唤出鼠标与重锁回游戏",
  pureModeLabel: "纯净小电视模式",
  pureModeSub: "自动隐藏侧边栏与评论区，保留原生弹幕",
  pureModeAria: "切换纯净模式",
  memorySaverLabel: "游戏省内存模式",
  memorySaverSub: "纯净模式下拦截隐藏推荐图与上报、开启低内存目标，小窗优先 720P 节省内存与显存",
  memorySaverAria: "切换游戏省内存模式",
  edgeSnapLabel: "贴边磁吸定位",
  edgeSnapSub: "拖到屏幕边缘与四角自动吸附",
  edgeSnapAria: "切换贴边磁吸",
  minimizeToTrayLabel: "点关闭时最小化到托盘",
  minimizeToTraySub: "随时从右下角托盘唤回",
  minimizeToTrayAria: "切换托盘常驻",
  bossPauseLabel: "老板键联动暂停/恢复",
  bossPauseSub: "隐身时自动暂停视频，呼出时自动续播",
  bossPauseAria: "切换老板键联动暂停与恢复",
  autostartLabel: "开机自动启动",
  autostartSub: "写入当前用户启动项（HKCU Run，免管理员权限）",
  autostartAria: "切换开机自动启动",
  autostartFailed: "更新开机自启设置失败，请稍后重试。",
  rememberLockLabel: "启动时记住穿透锁定状态",
  rememberLockSub: "下次启动自动恢复退出前是否处于鼠标穿透锁定（可在托盘随时解锁）",
  rememberLockAria: "切换启动时记住穿透锁定状态",
  targetDisplayLabel: "目标显示器",
  refresh: "刷新",
  listMonitorsFailed: "获取显示器列表失败，请稍后重试。",
  moveMonitorFailed: "移动窗口到目标显示器失败。",
  moveMonitorTitlePrefix: "将 GhostTV 移至",
  singleMonitorHint: "当前仅检测到 1 台显示器，接入外接屏后可一键切换（托盘也支持「移至下一块屏幕」）。",
  hotkeysHeading: "游戏内全局热键（点击录键）",
  resetHotkeysTitle: "恢复全部默认 Ctrl+Alt+Shift+* 热键",
  resetDefaults: "恢复默认",
  conflictTag: "冲突",
  recordingPrompt: "按键中...(Esc)",
  recordingTitle: "按组合键完成录制，按 Esc 取消",
  clickToRecordTitle: "点击后按下新的组合键",
  disabledLabel: "已禁用",
  disableLabel: "禁用",
  disableHotkeyTitle: "禁用此热键",
  disableHotkeyFailed: "禁用快捷键失败，请稍后重试。",
  resetHotkeyFailed: "恢复默认快捷键失败，请稍后重试。",
  hotkeyConflictWarning:
    "标红热键可能与其他软件冲突或格式无效，点击对应按钮即可重新录键或禁用，也可通过系统托盘菜单随时操作。",
  hotkeyLabels: {
    toggleClickThrough: "穿透锁定 / 解锁",
    bossKey: "老板键隐身 / 呼出",
    cycleCorner: "一键四角瞬移（躲避遮挡）",
    playClipboard: "一键播剪贴板链接",
    playPause: "播放 / 暂停",
    seekBackward: "快退 10 秒",
    seekForward: "快进 10 秒",
    opacityUp: "透明度 +10%",
    opacityDown: "透明度 -10%",
    togglePureMode: "纯净小电视模式",
    toggleDanmaku: "弹幕开关",
    toggleMute: "静音切换",
    volumeUp: "音量 +10%",
    volumeDown: "音量 -10%",
    cycleSpeed: "倍速循环（0.75x–2x）",
  },
  portConflictWarning:
    "本地直连端口 17892 已被其他程序占用，为保护登录态安全已停止直连接收 Cookie。关闭占用程序并重启 GhostTV 即可恢复；期间仍可使用剪贴板热键或 ghosttv:// 播放。",
  companionHeading: "一键摸鱼 · 浏览器直连",
  preparing: "正在准备...",
  installEdgeBtn: "一键安装 Edge 插件",
  installChromeBtn: "安装 Chrome 插件",
  openFolderBtn: "打开插件目录",
  companionQuickTip:
    "① 点击上方按钮自动释放内置插件、复制目录并拉起浏览器扩展页 → ② 打开「开发人员模式」→「加载解压缩的扩展」→ Ctrl+V 回车（支持免弹窗直连，以及 B站/YouTube/Twitch/虎牙/斗鱼 登录态安全同步）。",
  copiedBookmarklet: "已复制书签代码 ✓",
  copyBookmarkletFailed: "复制书签代码失败，请稍后重试。",
  bookmarkletBtn: "免安装书签脚本 (Bookmarklet)",
  playClipboardPrefix: "直接播剪贴板链接",
  pairingMissingNotice: "本地配对凭证尚未生成，请点击「重新生成配对码」。",
  copyPairingFailed: "复制配对码失败，请稍后重试。",
  readPairingFailed: "读取配对码失败，请稍后重试。",
  pairingCopiedNotice: "已复制配对码：仅用于手动解压 zip 的浏览器扩展，勿泄露给陌生网页。",
  copiedPairingBtn: "已复制配对码 ✓",
  copyPairingBtn: "复制配对码（手动 zip 插件）",
  regenPairingBtn: "重新生成配对码",
  regenPairingCopied: "已重新生成并复制配对码；内置一键安装插件已同步更新，手动 zip 插件请重新粘贴。",
  regenPairingNoCopy: "已重新生成配对码；内置一键安装插件已同步更新，手动 zip 插件请重新复制粘贴。",
  regenPairingFailed: "重新生成配对码失败，请检查本地应用目录权限。",
  adaptersHeading: "内置站点适配器 · 一键切换",
  localHomePill: "本地视频 / 首页",
  resetWindowBtn: "重置窗口位置与尺寸",
  quitGhostTvBtn: "完全退出 GhostTV",
  currentVersionPrefix: "当前版本 v",
  checkUpdatesBtn: "检查更新",
  checkingUpdatesBtn: "检查中...",
  updateUpToDatePrefix: "已是最新版本 v",
  updateAvailablePrefix: "发现新版本 v",
  openReleasePageBtn: "前往 GitHub 下载",
  checkUpdatesFailed: "检查更新失败，请检查网络后重试。",
  openReleaseFailed: "打开下载页面失败，请手动访问 GitHub Releases。",
  backupHeading: "配置与收藏备份（JSON）",
  backupSub: "安全导出/迁移设置、15 组热键与收藏历史（绝不含配对码与 Cookie）",
  exportBackupBtn: "导出配置备份",
  importMergeBtn: "合并导入备份",
  importReplaceBtn: "覆盖恢复备份",
  backupExportedNotice: (filename) => `已导出配置备份：${filename}`,
  exportBackupFailed: "导出配置备份失败，请稍后重试。",
  importBackupSuccess: (favorites, history) =>
    `已导入配置备份（当前共 ${favorites} 条收藏、${history} 条观看历史）。`,
  importBackupFailed: "导入配置备份失败，请确认 JSON 备份文件完整有效。",
  historyTab: "最近观看",
  favoritesTab: "快捷收藏",
  confirmClearBtn: "再次点击确认清空",
  clearHistoryBtn: "清空历史",
  clearHistoryFailed: "清空观看历史失败，请稍后重试。",
  emptyHistory: "暂无观看记录，打开任意视频、直播或自建媒体站页面后会自动记录。",
  emptyFavorites: "暂无收藏，观看视频时点击顶栏星标或历史记录旁的星标即可收藏。",
  openPageFailed: "打开视频页面失败。",
  pinnedTitle: "已置顶",
  pinTitle: "置顶到最前",
  pinFailed: "置顶收藏失败。",
  unfavoriteTitle: "取消收藏",
  addFavoriteTitle: "加入快捷收藏",
  removeFavoriteTitle: "移除收藏",
  removeHistoryTitle: "删除该条记录",
  removeItemFailed: "移除记录失败。",
  librarySearchPlaceholder: "搜索标题、链接或站点...",
  librarySearchClearTitle: "清空搜索",
  libraryNoMatches: "未找到匹配的记录。",
  renameFavoriteTitle: "重命名收藏",
  renameSaveTitle: "保存名称 (Enter)",
  renameCancelTitle: "取消 (Esc)",
  renameEmptyError: "收藏名称不能为空。",
  renameFailed: "重命名收藏失败，请稍后重试。",
  playerTitle: "GhostTV 小电视",
  playerSub: "游戏无边框悬浮 · 鼠标穿透 · 光标靠近自动虚化躲避",
  playClipboardTitlePrefix: "读取剪贴板中的视频链接并立即播放",
  playClipboardBtn: "一键播剪贴板",
  resumeLastBtn: "继续上次",
  playerPlaceholder: "粘贴视频/直播/Jellyfin/Plex 链接、BV号或搜索词...",
  playBtn: "播放",
  invalidUrlFallback: "请输入有效的 http/https 链接。",
  siteDescBilibili: "保留原画与原生弹幕 · 支持视频/番剧/直播",
  siteDescYoutube: "自动纯净满窗 · 支持长视频与直播",
  siteDescTwitch: "隐藏侧栏聊天 · 极简游戏直播小窗",
  siteDescDefault: "自动适配纯视频悬浮",
  localVideoTitle: "本地视频",
  localVideoDesc: "支持多选或拖入 MP4 / WebM / MKV 及 .srt / .vtt 字幕",
  localPlaylistBtn: "播放列表",
  localPrevBtn: "上一集",
  localNextBtn: "下一集",
  localSubtitleBtn: "外挂字幕",
  localSubtitleOn: "字幕开",
  localSubtitleOff: "字幕关",
  localSubtitleLoaded: (name) => `已载入字幕：${name}`,
  localSubtitleLoadFailed: "读取字幕文件失败，请确认其为 UTF-8 编码的 .srt 或 .vtt 文件。",
  localAddFilesBtn: "添加视频 / 字幕",
  localRemoveTrackTitle: "从播放列表移除",
  localNoPlayableDrop: "请拖入视频文件（MP4 / WebM / MKV / MOV）或外挂字幕（.srt / .vtt）。",
  localDropHintTitle: "松开即可播放或加载字幕",
  localDropHintSub: "支持多选视频队列（MP4 / WebM / MKV / MOV）与 .srt / .vtt 字幕",
  extraSitesLabel: "更多站点",
  selfHostedSuffix: "（地址栏输入）",
  selfHostedTitlePrefix: "请在上方地址栏直接输入自建 ",
  selfHostedTitleSuffix: " 服务地址",
  companionBarTitle: "内置浏览器插件 · 一键摸鱼免弹窗直连",
  companionBarSub:
    "自动复制目录并拉起扩展页：开启「开发人员模式」→「加载解压缩的扩展」→ Ctrl+V 回车",
  chromeBtn: "Chrome",
  hotkeyStripDrag: "支持直接拖入本地视频",
  resumePrefix: "已续播",
  clipboardFallbackError: "剪贴板中未检测到可播放的视频链接，请先复制视频/直播/自建媒体站链接或 BV 号。",
  extensionInstallFallbackError: "准备浏览器插件文件失败，请稍后重试。",
  hotkeyStripLabels: {
    toggleClickThrough: "穿透锁定",
    bossKey: "老板键",
    cycleCorner: "四角瞬移",
    playClipboard: "播剪贴板",
    playPause: "播放/暂停",
    togglePureMode: "纯净模式",
    toggleDanmaku: "弹幕开关",
    toggleMute: "静音切换",
  },
  relativeJustNow: "刚刚",
  relativeMinutesAgo: (n) => `${n} 分钟前`,
  relativeHoursAgo: (n) => `${n} 小时前`,
  relativeDaysAgo: (n) => `${n} 天前`,
};

const EN_US: Messages = {
  localeName: "English",
  dragWindow: "Drag to move window",
  back: "Back",
  reload: "Reload page",
  homeLocalVideo: "Home / Local Video",
  currentAdapter: "Adapter: ",
  omniboxPlaceholder: "Paste URL / BV ID / search Bilibili...",
  omniboxPlaceholderFor: (engine) =>
    engine === "youtube"
      ? "Paste URL / BV ID / search YouTube (b:/yt:/tw:)..."
      : engine === "twitch"
        ? "Paste URL / BV ID / search Twitch (b:/yt:/tw:)..."
        : "Paste URL / BV ID / search Bilibili (yt:/tw:)...",
  openUrlFailed: "Unable to open that URL.",
  favoritePage: "Add to favorites",
  unfavoritePage: "Remove from favorites",
  favoriteUpdateFailed: "Failed to update favorite.",
  pureMode: "Pure TV Mode",
  pureModeHintTitle: "Pure TV Mode (turn off for Browse Mode to sign in or switch quality)",
  playPauseTitle: "Play / Pause",
  toggleMuteTitle: "Mute / Unmute",
  quickGuideBtnTitle: "30-Second Quick Guide",
  opacityChipTitle: "Scroll to adjust opacity, click to open Settings",
  lockClickThroughTitle: "Lock click-through & collapse bar",
  ghostLabel: "Ghost",
  settingsAndHotkeys: "Settings, Quick Controls & Hotkeys",
  hideToTrayTitle: "Hide to tray",
  hideWindowTitle: "Hide to system tray",
  quitAppTitle: "Quit GhostTV",
  drawerTitle: "GhostTV Control Center",
  drawerTabSettings: "Controls",
  drawerTabGuide: "Quick Guide",
  anticheatBadge: "Zero-Injection · Anti-Cheat Safe",
  closeDrawer: "Back to Video (Esc)",
  dismissNoticeTitle: "Dismiss notice",
  quickControlsHeading: "Quick Mouse Controls",
  quickBtnPlayPause: "Play / Pause",
  quickBtnSeekBack: "-10s",
  quickBtnSeekForward: "+10s",
  quickBtnVolDown: "Vol -10%",
  quickBtnVolUp: "Vol +10%",
  quickBtnMute: "Mute",
  quickBtnSpeed: "Speed",
  quickBtnResetSpeed: "1x Speed",
  quickBtnDanmaku: "Danmaku",
  quickBtnCorner: "Next Corner",
  quickBtnBrowseMode: "Browse Mode",
  quickBtnPureMode: "Pure Mode",
  quickBtnLock: "Ghost Lock",
  sizePresetLabel: "16:9 Size:",
  sizePresetSmall: "Mini",
  sizePresetMedium: "Standard",
  sizePresetLarge: "Large",
  sizePresetXLarge: "Cinema",
  resizeWindowFailed: "Failed to resize window. Please try again.",
  sleepTimerLabel: "Sleep Timer:",
  sleepTimerOff: "Off",
  sleepTimerActionPauseHide: "Pause & Hide",
  sleepTimerActionPauseOnly: "Pause Only",
  sleepTimerActionQuit: "Quit App",
  sleepTimerRemaining: (m) => `~${m}m left`,
  sleepTimerChipTitle: (m) => `Sleep timer active (~${m}m left) · Click to manage`,
  sleepTimerFailed: "Failed to update sleep timer. Please try again.",
  quickBrowseLoginTip:
    "Stuck on SD quality or need to sign in? Switch to Browse Mode to reveal the site's login button — your session persists automatically.",
  opacityDownBtn: "-10%",
  opacityUpBtn: "+10%",
  numLockOffNotice: "Enable NumLock before recording Numpad digits or decimal key.",
  saveHotkeyFailed: "Failed to save hotkey. Please try again.",
  hotkeyPresetLabel: "Presets:",
  hotkeyPresetDefault: "Safe Default",
  hotkeyPresetNumpad: "Numpad",
  hotkeyPresetFunction: "F-Keys",
  hotkeyPresetAppliedFailed: "Failed to apply hotkey preset. Please try again.",
  guideHeading: "30-Second Quick Start",
  guideSub: "Zero-injection & anti-cheat safe · 4 steps to get started",
  guideStep1Title: "1. Use Borderless Windowed in Games",
  guideStep1Desc:
    "Exclusive fullscreen covers zero-injection overlays — set your game to Borderless Windowed. If your game launcher runs as Administrator, run GhostTV at the same privilege level (or disable admin launch for the game).",
  guideStep2Title: "2. HD Quality & Auto Sign-In",
  guideStep2Desc:
    "Install the built-in browser extension to send videos and securely sync login cookies for Bilibili, YouTube, Twitch, Huya, and Douyu. Or toggle off Pure Mode (TV icon) once to sign in directly — cookies persist automatically.",
  guideStep3Title: "3. Mouse Controls & Window Positioning",
  guideStep3Desc:
    "Drag the GhostTV badge to move (auto-snaps to screen edges). Use the top bar or Control Center Quick Controls for playback, mute, danmaku, and corner cycling, or scroll on the opacity chip.",
  guideStep4Title: "4. Click-Through Lock & Easy Unlock",
  guideStep4DescPrefix:
    "Click Ghost in the top bar to collapse chrome and pass clicks through to your game. Press ",
  guideStep4DescSuffix:
    " or right-click the system tray icon anytime to unlock. Prefer one-handed keys? Switch to the Numpad or F-Keys preset in Controls.",
  guideGoControlsBtn: "Open Controls & Presets",
  guideToggleHomeBtn: "Quick Guide",
  guideCloseHomeBtn: "Hide Guide",
  overlaySection: "Overlay & Ghost Dodge",
  languageLabel: "Language",
  languageSub: "Updates UI, home screen, tray menu, and OSD toasts",
  themeLabel: "Appearance",
  themeSub: "Automatically adapts to Windows light/dark theme or locks a palette",
  themeSystem: "System",
  themeDark: "Obsidian",
  themeLight: "Daylight",
  searchEngineLabel: "Default Search",
  searchEngineSub: "Used for omnibox keywords (also supports b: / yt: / tw: prefixes)",
  searchEngineBilibili: "Bilibili",
  searchEngineYouTube: "YouTube",
  searchEngineTwitch: "Twitch",
  windowOpacity: "Window Opacity",
  cursorDodgeLabel: "Auto-fade on cursor hover",
  cursorDodgeSub: "Smoothly fades out when your cursor nears the window while locked",
  cursorDodgeAria: "Toggle cursor auto-dodge",
  dodgeOpacityLabel: "Hover Fade Floor",
  dodgePaddingLabel: "Hover Trigger Margin",
  restoreFocusLabel: "Unlock cursor, re-lock back to game",
  restoreFocusSub: "In FPS/3D locked-camera games, unlocking shows the cursor and re-locking returns focus",
  restoreFocusAria: "Toggle focus restore on unlock/re-lock",
  pureModeLabel: "Pure TV Mode",
  pureModeSub: "Hides sidebars & comments while keeping native danmaku",
  pureModeAria: "Toggle pure TV mode",
  memorySaverLabel: "Game Memory Saver",
  memorySaverSub: "Blocks hidden thumbnails/trackers, lowers WebView2 memory target & hints 720P in small windows",
  memorySaverAria: "Toggle game memory saver",
  edgeSnapLabel: "Edge Snap",
  edgeSnapSub: "Automatically snaps near screen edges and corners",
  edgeSnapAria: "Toggle edge snap",
  minimizeToTrayLabel: "Minimize to tray on close",
  minimizeToTraySub: "Restore anytime from the system tray icon",
  minimizeToTrayAria: "Toggle minimize to tray",
  bossPauseLabel: "Boss key auto-pause/resume",
  bossPauseSub: "Pauses video when hidden and resumes when shown",
  bossPauseAria: "Toggle boss key pause/resume",
  autostartLabel: "Launch at Windows startup",
  autostartSub: "Adds a per-user HKCU Run entry (no admin required)",
  autostartAria: "Toggle launch at startup",
  autostartFailed: "Failed to update startup setting. Please try again.",
  rememberLockLabel: "Remember click-through lock on restart",
  rememberLockSub: "Restores previous lock state on launch (always unlockable from tray)",
  rememberLockAria: "Toggle remember click-through lock",
  targetDisplayLabel: "Target Display",
  refresh: "Refresh",
  listMonitorsFailed: "Failed to list displays. Please try again.",
  moveMonitorFailed: "Failed to move window to target display.",
  moveMonitorTitlePrefix: "Center GhostTV on ",
  singleMonitorHint: "Only 1 display detected. Connect another monitor to switch (tray also has Move to Next Display).",
  hotkeysHeading: "Global Hotkeys (click to record)",
  resetHotkeysTitle: "Reset all hotkeys to Ctrl+Alt+Shift+*",
  resetDefaults: "Reset",
  conflictTag: "Conflict",
  recordingPrompt: "Press keys...(Esc)",
  recordingTitle: "Press a shortcut combination, or Esc to cancel",
  clickToRecordTitle: "Click to record a new shortcut",
  disabledLabel: "Disabled",
  disableLabel: "Disable",
  disableHotkeyTitle: "Disable this hotkey",
  disableHotkeyFailed: "Failed to disable hotkey. Please try again.",
  resetHotkeyFailed: "Failed to reset hotkeys. Please try again.",
  hotkeyConflictWarning:
    "Highlighted hotkeys conflict with another app or are invalid. Click to rebind/disable, or use the tray menu.",
  hotkeyLabels: {
    toggleClickThrough: "Toggle Click-Through",
    bossKey: "Boss Key Hide / Show",
    cycleCorner: "Cycle Corner Position",
    playClipboard: "Play Clipboard URL",
    playPause: "Play / Pause",
    seekBackward: "Seek Backward 10s",
    seekForward: "Seek Forward 10s",
    opacityUp: "Opacity +10%",
    opacityDown: "Opacity -10%",
    togglePureMode: "Pure TV Mode",
    toggleDanmaku: "Toggle Danmaku",
    toggleMute: "Toggle Mute",
    volumeUp: "Volume +10%",
    volumeDown: "Volume -10%",
    cycleSpeed: "Cycle Playback Speed",
  },
  portConflictWarning:
    "Loopback port 17892 is in use by another app. Direct cookie sync is paused for safety; clipboard hotkey and ghosttv:// links still work.",
  companionHeading: "One-Click Browser Companion",
  preparing: "Preparing...",
  installEdgeBtn: "Install Edge Extension",
  installChromeBtn: "Chrome Extension",
  openFolderBtn: "Open Folder",
  companionQuickTip:
    "Click above to extract the bundled extension, copy its path, and open the extensions page → enable Developer mode → Load unpacked → Ctrl+V + Enter (supports popup-free handoff and secure login sync for Bilibili/YouTube/Twitch/Huya/Douyu).",
  copiedBookmarklet: "Bookmarklet copied ✓",
  copyBookmarkletFailed: "Failed to copy bookmarklet. Please try again.",
  bookmarkletBtn: "Zero-Install Bookmarklet",
  playClipboardPrefix: "Play Clipboard URL",
  pairingMissingNotice: "Local pairing token not found. Click Regenerate Pairing Code.",
  copyPairingFailed: "Failed to copy pairing code.",
  readPairingFailed: "Failed to read pairing code.",
  pairingCopiedNotice: "Pairing code copied: use only in the standalone zip extension. Do not share it.",
  copiedPairingBtn: "Copied Pairing Code ✓",
  copyPairingBtn: "Copy Pairing Code (manual zip)",
  regenPairingBtn: "Regenerate Code",
  regenPairingCopied: "Regenerated and copied pairing code; built-in extension updated. Re-paste in manual zip installs.",
  regenPairingNoCopy: "Regenerated pairing code; built-in extension updated. Re-copy and paste into manual zip installs.",
  regenPairingFailed: "Failed to regenerate pairing code. Check app directory permissions.",
  adaptersHeading: "Built-in Site Adapters",
  localHomePill: "Local Video / Home",
  resetWindowBtn: "Reset Window Position & Size",
  quitGhostTvBtn: "Quit GhostTV",
  currentVersionPrefix: "Version v",
  checkUpdatesBtn: "Check for Updates",
  checkingUpdatesBtn: "Checking...",
  updateUpToDatePrefix: "Up to date: v",
  updateAvailablePrefix: "Update available: v",
  openReleasePageBtn: "Download on GitHub",
  checkUpdatesFailed: "Failed to check for updates. Check your network and try again.",
  openReleaseFailed: "Failed to open release page. Open GitHub Releases manually.",
  backupHeading: "Config & Library Backup (JSON)",
  backupSub: "Export or restore settings, 15 hotkeys, and favorites/history (excludes pairing tokens & cookies)",
  exportBackupBtn: "Export Backup",
  importMergeBtn: "Merge Import",
  importReplaceBtn: "Replace Import",
  backupExportedNotice: (filename) => `Backup exported: ${filename}`,
  exportBackupFailed: "Failed to export backup. Please try again.",
  importBackupSuccess: (favorites, history) =>
    `Backup imported (${favorites} favorites, ${history} history items).`,
  importBackupFailed: "Failed to import backup. Check that the JSON file is valid.",
  historyTab: "Recent",
  favoritesTab: "Favorites",
  confirmClearBtn: "Click again to clear",
  clearHistoryBtn: "Clear History",
  clearHistoryFailed: "Failed to clear watch history.",
  emptyHistory: "No watch history yet. Open any video, stream, or self-hosted media page to record it.",
  emptyFavorites: "No favorites yet. Click the star in the top bar or next to a history item.",
  openPageFailed: "Failed to open video page.",
  pinnedTitle: "Pinned",
  pinTitle: "Pin to top",
  pinFailed: "Failed to pin favorite.",
  unfavoriteTitle: "Remove from favorites",
  addFavoriteTitle: "Add to favorites",
  removeFavoriteTitle: "Remove favorite",
  removeHistoryTitle: "Remove history item",
  removeItemFailed: "Failed to remove item.",
  librarySearchPlaceholder: "Filter by title, URL, or site...",
  librarySearchClearTitle: "Clear search",
  libraryNoMatches: "No matching items found.",
  renameFavoriteTitle: "Rename favorite",
  renameSaveTitle: "Save name (Enter)",
  renameCancelTitle: "Cancel (Esc)",
  renameEmptyError: "Favorite title cannot be empty.",
  renameFailed: "Failed to rename favorite. Please try again.",
  playerTitle: "GhostTV",
  playerSub: "Borderless overlay · Click-through · Auto-fade on hover",
  playClipboardTitlePrefix: "Play video URL from clipboard",
  playClipboardBtn: "Play Clipboard",
  resumeLastBtn: "Resume Last",
  playerPlaceholder: "Paste video/stream/Jellyfin/Plex URL, BV ID, or search...",
  playBtn: "Play",
  invalidUrlFallback: "Please enter a valid http/https URL.",
  siteDescBilibili: "Native HD & danmaku · Videos / Bangumi / Live",
  siteDescYoutube: "Auto pure-view · Videos & Live",
  siteDescTwitch: "Chat hidden · Minimal live stream overlay",
  siteDescDefault: "Auto pure-view floating player",
  localVideoTitle: "Local Video",
  localVideoDesc: "Pick or drop multiple MP4 / WebM / MKV videos & .srt / .vtt subtitles",
  localPlaylistBtn: "Playlist",
  localPrevBtn: "Previous",
  localNextBtn: "Next",
  localSubtitleBtn: "Subtitles",
  localSubtitleOn: "CC On",
  localSubtitleOff: "CC Off",
  localSubtitleLoaded: (name) => `Subtitles loaded: ${name}`,
  localSubtitleLoadFailed: "Failed to read subtitle file. Ensure it is UTF-8 .srt or .vtt.",
  localAddFilesBtn: "Add Videos / Subtitles",
  localRemoveTrackTitle: "Remove from playlist",
  localNoPlayableDrop: "Drop video files (MP4 / WebM / MKV / MOV) or subtitle files (.srt / .vtt).",
  localDropHintTitle: "Release to Play or Load Subtitles",
  localDropHintSub: "Supports multi-video playlists (MP4 / WebM / MKV / MOV) and .srt / .vtt tracks",
  extraSitesLabel: "More Sites",
  selfHostedSuffix: " (enter URL)",
  selfHostedTitlePrefix: "Enter your self-hosted ",
  selfHostedTitleSuffix: " URL in the address bar above",
  companionBarTitle: "Built-in Extension · Popup-free Direct Send",
  companionBarSub:
    "Copies folder path & opens extensions page: Developer mode → Load unpacked → Ctrl+V + Enter",
  chromeBtn: "Chrome",
  hotkeyStripDrag: "Drag & drop local videos",
  resumePrefix: "Resumed",
  clipboardFallbackError: "No playable URL found in clipboard. Copy a video, stream, self-hosted URL, or BV ID first.",
  extensionInstallFallbackError: "Failed to prepare browser extension files. Please try again.",
  hotkeyStripLabels: {
    toggleClickThrough: "Click-through",
    bossKey: "Boss key",
    cycleCorner: "Corner",
    playClipboard: "Clipboard",
    playPause: "Play/Pause",
    togglePureMode: "Pure mode",
    toggleDanmaku: "Danmaku",
    toggleMute: "Mute",
  },
  relativeJustNow: "just now",
  relativeMinutesAgo: (n) => `${n}m ago`,
  relativeHoursAgo: (n) => `${n}h ago`,
  relativeDaysAgo: (n) => `${n}d ago`,
};

export const MESSAGES: Record<AppLocale, Messages> = {
  "zh-CN": ZH_CN,
  "en-US": EN_US,
};

export function getMessages(locale: AppLocale = "zh-CN"): Messages {
  return MESSAGES[locale] ?? ZH_CN;
}
