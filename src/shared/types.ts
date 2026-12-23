export interface HotkeyMap {
  toggleClickThrough: string;
  bossKey: string;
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

export interface AppStateSnapshot {
  currentUrl: string;
  lastUrl: string;
  isLocalStage: boolean;
  clickThrough: boolean;
  pureMode: boolean;
  cursorDodge: boolean;
  edgeSnap: boolean;
  minimizeToTray: boolean;
  bossPauseMedia: boolean;
  drawerOpen: boolean;
  visible: boolean;
  opacity: number;
  dodgeOpacity: number;
  hotkeys: HotkeyMap;
  hotkeyWarnings: string[];
}

export interface SettingsPatch {
  opacity?: number;
  dodgeOpacity?: number;
  cursorDodge?: boolean;
  pureMode?: boolean;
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

export const DEFAULT_APP_STATE: AppStateSnapshot = {
  currentUrl: "ghosttv://home",
  lastUrl: "ghosttv://home",
  isLocalStage: true,
  clickThrough: false,
  pureMode: true,
  cursorDodge: true,
  edgeSnap: true,
  minimizeToTray: true,
  bossPauseMedia: true,
  drawerOpen: false,
  visible: true,
  opacity: 0.92,
  dodgeOpacity: 0.1,
  hotkeys: {
    toggleClickThrough: "Alt+Shift+G",
    bossKey: "Alt+Shift+H",
    playClipboard: "Alt+Shift+V",
    playPause: "Alt+Shift+P",
    seekBackward: "Alt+Shift+Left",
    seekForward: "Alt+Shift+Right",
    opacityUp: "Alt+Shift+Up",
    opacityDown: "Alt+Shift+Down",
    togglePureMode: "Alt+Shift+T",
    toggleDanmaku: "Alt+Shift+D",
    toggleMute: "Alt+Shift+M",
  },
  hotkeyWarnings: [],
};
