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
}

export type HotkeyField = keyof HotkeyMap;

export interface LibraryItem {
  url: string;
  title: string;
  updatedAt: number;
}

export interface AppStateSnapshot {
  currentUrl: string;
  lastUrl: string;
  history: LibraryItem[];
  favorites: LibraryItem[];
  isLocalStage: boolean;
  clickThrough: boolean;
  rememberClickThrough: boolean;
  autostart: boolean;
  locale: AppLocale;
  pureMode: boolean;
  memorySaver: boolean;
  cursorDodge: boolean;
  restoreGameFocus: boolean;
  edgeSnap: boolean;
  minimizeToTray: boolean;
  bossPauseMedia: boolean;
  drawerOpen: boolean;
  visible: boolean;
  opacity: number;
  dodgeOpacity: number;
  hotkeys: HotkeyMap;
  hotkeyWarnings: string[];
  handoffPortConflict: boolean;
}

export interface PairingInfo {
  paired: boolean;
  token: string;
  portConflict: boolean;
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
  cursorDodge?: boolean;
  restoreGameFocus?: boolean;
  rememberClickThrough?: boolean;
  locale?: AppLocale;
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
  | "toggleDanmaku"
  | "reload"
  | "back";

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
};

export const DEFAULT_APP_STATE: AppStateSnapshot = {
  currentUrl: "ghosttv://home",
  lastUrl: "ghosttv://home",
  history: [],
  favorites: [],
  isLocalStage: true,
  clickThrough: false,
  rememberClickThrough: false,
  autostart: false,
  locale: "zh-CN",
  pureMode: true,
  memorySaver: true,
  cursorDodge: true,
  restoreGameFocus: true,
  edgeSnap: true,
  minimizeToTray: true,
  bossPauseMedia: true,
  drawerOpen: false,
  visible: true,
  opacity: 0.92,
  dodgeOpacity: 0.1,
  hotkeys: { ...DEFAULT_HOTKEYS },
  hotkeyWarnings: [],
  handoffPortConflict: false,
};
