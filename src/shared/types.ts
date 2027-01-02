import type { AppLocale } from "./i18n";

export interface HotkeyMap {
  toggleClickThrough: string;
  bossKey: string;
  cycleCorner: string;
  playClipboard: string;
  playPause: string;
  seekBackward: string;
  seekForward: string;
  opacityUp: string;
  opacityDown: string;
  togglePureMode: string;
  toggleDanmaku: string;
  toggleMute: string;
  volumeUp: string;
  volumeDown: string;
  cycleSpeed: string;
}

export type HotkeyField = keyof HotkeyMap;

export type SearchEngineId = "bilibili" | "youtube" | "twitch";

export type ThemeMode = "system" | "dark" | "light";

export type SleepTimerAction = "pauseAndHide" | "pauseOnly" | "quitApp";

export type BackupImportMode = "merge" | "replace";

export interface LibraryItem {
  url: string;
  title: string;
  updatedAt: number;
  customTitle?: boolean;
}

export interface AppStateSnapshot {
  appVersion: string;
  currentUrl: string;
  lastUrl: string;
  history: LibraryItem[];
  favorites: LibraryItem[];
  isLocalStage: boolean;
  clickThrough: boolean;
  rememberClickThrough: boolean;
  autostart: boolean;
  locale: AppLocale;
  themeMode: ThemeMode;
  searchEngine: SearchEngineId;
  pureMode: boolean;
  memorySaver: boolean;
  cursorDodge: boolean;
  dodgePaddingPx: number;
  restoreGameFocus: boolean;
  edgeSnap: boolean;
  minimizeToTray: boolean;
  bossPauseMedia: boolean;
  drawerOpen: boolean;
  visible: boolean;
  opacity: number;
  dodgeOpacity: number;
  sleepTimerEndsAtMs: number | null;
  sleepTimerAction: SleepTimerAction;
  hotkeys: HotkeyMap;
  hotkeyWarnings: string[];
  handoffPortConflict: boolean;
}

export interface ImportBackupResult {
  snapshot: AppStateSnapshot;
  favoritesCount: number;
  historyCount: number;
}

export interface PairingInfo {
  paired: boolean;
  token: string;
  portConflict: boolean;
}

export interface UpdateCheckInfo {
  currentVersion: string;
  latestVersion: string;
  hasUpdate: boolean;
  releaseUrl: string;
  publishedAt: string | null;
  notes: string[];
}

export interface MonitorInfo {
  index: number;
  label: string;
  width: number;
  height: number;
  scaleFactor: number;
  isPrimary: boolean;
  isCurrent: boolean;
}

export interface SettingsPatch {
  opacity?: number;
  dodgeOpacity?: number;
  dodgePaddingPx?: number;
  cursorDodge?: boolean;
  restoreGameFocus?: boolean;
  rememberClickThrough?: boolean;
  locale?: AppLocale;
  themeMode?: ThemeMode;
  searchEngine?: SearchEngineId;
  pureMode?: boolean;
  memorySaver?: boolean;
  edgeSnap?: boolean;
  minimizeToTray?: boolean;
  bossPauseMedia?: boolean;
}

export type StageMediaAction =
  | "playPause"
  | "seekBack"
  | "seekForward"
  | "toggleMute"
  | "volumeUp"
  | "volumeDown"
  | "cycleSpeed"
  | "resetSpeed"
  | "toggleDanmaku"
  | "reload"
  | "back";

export type WindowSizePresetId = "small" | "medium" | "large" | "xlarge";

export type BrowserExtensionTarget = "edge" | "chrome" | "open_folder";

export interface ExtensionInstallResult {
  dir: string;
  browser: BrowserExtensionTarget;
  launched: boolean;
  clipboardCopied: boolean;
  message: string;
}

export const DEFAULT_HOTKEYS: HotkeyMap = {
  toggleClickThrough: "Ctrl+Alt+Shift+G",
  bossKey: "Ctrl+Alt+Shift+H",
  cycleCorner: "Ctrl+Alt+Shift+C",
  playClipboard: "Ctrl+Alt+Shift+V",
  playPause: "Ctrl+Alt+Shift+P",
  seekBackward: "Ctrl+Alt+Shift+Left",
  seekForward: "Ctrl+Alt+Shift+Right",
  opacityUp: "Ctrl+Alt+Shift+Up",
  opacityDown: "Ctrl+Alt+Shift+Down",
  togglePureMode: "Ctrl+Alt+Shift+T",
  toggleDanmaku: "Ctrl+Alt+Shift+D",
  toggleMute: "Ctrl+Alt+Shift+M",
  volumeUp: "Ctrl+Alt+Shift+Equal",
  volumeDown: "Ctrl+Alt+Shift+Minus",
  cycleSpeed: "Ctrl+Alt+Shift+S",
};

export const DEFAULT_APP_STATE: AppStateSnapshot = {
  appVersion: "0.8.0",
  currentUrl: "ghosttv://home",
  lastUrl: "ghosttv://home",
  history: [],
  favorites: [],
  isLocalStage: true,
  clickThrough: false,
  rememberClickThrough: false,
  autostart: false,
  locale: "zh-CN",
  themeMode: "system",
  searchEngine: "bilibili",
  pureMode: true,
  memorySaver: true,
  cursorDodge: true,
  dodgePaddingPx: 16,
  restoreGameFocus: true,
  edgeSnap: true,
  minimizeToTray: true,
  bossPauseMedia: true,
  drawerOpen: false,
  visible: true,
  opacity: 0.92,
  dodgeOpacity: 0.1,
  sleepTimerEndsAtMs: null,
  sleepTimerAction: "pauseAndHide",
  hotkeys: { ...DEFAULT_HOTKEYS },
  hotkeyWarnings: [],
  handoffPortConflict: false,
};
