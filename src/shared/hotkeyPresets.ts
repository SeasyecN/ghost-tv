import { DEFAULT_HOTKEYS, type HotkeyField, type HotkeyMap } from "./types";

export type HotkeyPresetId = "default" | "numpad" | "function";

export const NUMPAD_HOTKEYS: HotkeyMap = {
  toggleClickThrough: "Numpad0",
  bossKey: "NumpadDecimal",
  cycleCorner: "Numpad7",
  playClipboard: "Numpad9",
  playPause: "Numpad5",
  seekBackward: "Numpad4",
  seekForward: "Numpad6",
  opacityUp: "NumpadAdd",
  opacityDown: "NumpadSubtract",
  togglePureMode: "Numpad8",
  toggleDanmaku: "Numpad2",
  toggleMute: "Numpad1",
  volumeUp: "NumpadMultiply",
  volumeDown: "NumpadDivide",
  cycleSpeed: "Numpad3",
};

export const FUNCTION_HOTKEYS: HotkeyMap = {
  toggleClickThrough: "F8",
  bossKey: "F9",
  cycleCorner: "F10",
  playClipboard: "Ctrl+Alt+V",
  playPause: "MediaPlayPause",
  seekBackward: "Alt+Left",
  seekForward: "Alt+Right",
  opacityUp: "Alt+Up",
  opacityDown: "Alt+Down",
  togglePureMode: "F7",
  toggleDanmaku: "Alt+D",
  toggleMute: "F6",
  volumeUp: "Alt+Equal",
  volumeDown: "Alt+Minus",
  cycleSpeed: "Alt+S",
};

export const HOTKEY_PRESETS: Record<HotkeyPresetId, HotkeyMap> = {
  default: DEFAULT_HOTKEYS,
  numpad: NUMPAD_HOTKEYS,
  function: FUNCTION_HOTKEYS,
};

const ALL_FIELDS: readonly HotkeyField[] = [
  "toggleClickThrough",
  "bossKey",
  "cycleCorner",
  "playClipboard",
  "playPause",
  "seekBackward",
  "seekForward",
  "opacityUp",
  "opacityDown",
  "togglePureMode",
  "toggleDanmaku",
  "toggleMute",
  "volumeUp",
  "volumeDown",
  "cycleSpeed",
];

function matchesHotkeyMap(a: HotkeyMap, b: HotkeyMap): boolean {
  return ALL_FIELDS.every(
    (field) => a[field].trim().toLowerCase() === b[field].trim().toLowerCase(),
  );
}

export function detectActiveHotkeyPreset(
  hotkeys: HotkeyMap,
): HotkeyPresetId | null {
  if (matchesHotkeyMap(hotkeys, DEFAULT_HOTKEYS)) {
    return "default";
  }
  if (matchesHotkeyMap(hotkeys, NUMPAD_HOTKEYS)) {
    return "numpad";
  }
  if (matchesHotkeyMap(hotkeys, FUNCTION_HOTKEYS)) {
    return "function";
  }
  return null;
}
