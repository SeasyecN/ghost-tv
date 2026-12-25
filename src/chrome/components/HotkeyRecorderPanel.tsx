import { RotateCcw } from "lucide-react";
import { resetHotkeys, updateHotkeys } from "../../shared/tauri";
import type {
  AppStateSnapshot,
  HotkeyField,
  HotkeyMap,
} from "../../shared/types";

const HOTKEY_FIELDS: ReadonlyArray<{ field: HotkeyField; label: string }> = [
  { field: "toggleClickThrough", label: "穿透锁定 / 解锁" },
  { field: "bossKey", label: "老板键隐身 / 呼出" },
  { field: "cycleCorner", label: "一键四角瞬移（躲避遮挡）" },
  { field: "playClipboard", label: "一键播剪贴板链接" },
  { field: "playPause", label: "播放 / 暂停" },
  { field: "seekBackward", label: "快退 10 秒" },
  { field: "seekForward", label: "快进 10 秒" },
  { field: "opacityUp", label: "透明度 +10%" },
  { field: "opacityDown", label: "透明度 -10%" },
  { field: "togglePureMode", label: "纯净小电视模式" },
  { field: "toggleDanmaku", label: "B站弹幕开关" },
  { field: "toggleMute", label: "静音切换" },
];

const SPECIAL_CODE_MAP: Record<string, string> = {
  ArrowLeft: "Left",
  ArrowRight: "Right",
  ArrowUp: "Up",
  ArrowDown: "Down",
  Space: "Space",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  Insert: "Insert",
  Delete: "Delete",
  Backquote: "Backquote",
  Minus: "Minus",
  Equal: "Equal",
  BracketLeft: "BracketLeft",
  BracketRight: "BracketRight",
  Backslash: "Backslash",
  Semicolon: "Semicolon",
  Quote: "Quote",
  Comma: "Comma",
  Period: "Period",
  Slash: "Slash",
};

const NUMPAD_SPECIAL_CODES = new Set([
  "NumpadAdd",
  "NumpadSubtract",
  "NumpadMultiply",
  "NumpadDivide",
  "NumpadDecimal",
  "NumpadEnter",
]);

const MEDIA_KEY_CODES = new Set([
  "MediaPlayPause",
  "MediaStop",
  "MediaTrackNext",
  "MediaTrackPrevious",
  "AudioVolumeMute",
  "AudioVolumeUp",
  "AudioVolumeDown",
]);

const NUMPAD_NAV_KEYS = new Set([
  "Insert",
  "Delete",
  "End",
  "ArrowDown",
  "PageDown",
  "ArrowLeft",
  "Clear",
  "ArrowRight",
  "Home",
  "ArrowUp",
  "PageUp",
]);

export function isNumLockOffNumpadEvent(
  event: globalThis.KeyboardEvent,
): boolean {
  const isDigitOrDecimal =
    /^Numpad[0-9]$/.test(event.code) || event.code === "NumpadDecimal";
  if (!isDigitOrDecimal) {
    return false;
  }
  if (
    typeof event.getModifierState === "function" &&
    !event.getModifierState("NumLock")
  ) {
    return true;
  }
  return NUMPAD_NAV_KEYS.has(event.key);
}

export function formatRecordedHotkey(
  event: globalThis.KeyboardEvent,
): string | null {
  if (
    event.key === "Control" ||
    event.key === "Alt" ||
    event.key === "Shift" ||
    event.key === "Meta"
  ) {
    return null;
  }

  if (isNumLockOffNumpadEvent(event)) {
    return null;
  }

  let baseKey: string | null = null;
  let allowSingleKey = false;
  if (/^Key[A-Z]$/.test(event.code)) {
    baseKey = event.code.slice(3);
  } else if (/^Digit[0-9]$/.test(event.code)) {
    baseKey = event.code.slice(5);
  } else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(event.code)) {
    baseKey = event.code;
    allowSingleKey = true;
  } else if (
    /^Numpad[0-9]$/.test(event.code) ||
    NUMPAD_SPECIAL_CODES.has(event.code) ||
    MEDIA_KEY_CODES.has(event.code)
  ) {
    baseKey = event.code;
    allowSingleKey = true;
  } else if (event.code in SPECIAL_CODE_MAP) {
    baseKey = SPECIAL_CODE_MAP[event.code];
  }
  if (!baseKey) {
    return null;
  }

  const parts: string[] = [];
  if (event.ctrlKey) parts.push("Ctrl");
  if (event.altKey) parts.push("Alt");
  if (event.shiftKey) parts.push("Shift");
  if (event.metaKey) parts.push("Super");

  if (parts.length === 0 && !allowSingleKey) {
    return null;
  }

  parts.push(baseKey);
  return parts.join("+");
}

interface HotkeyRecorderPanelProps {
  hotkeys: HotkeyMap;
  hotkeyWarnings: string[];
  recordingField: HotkeyField | null;
  onRecordingFieldChange: (field: HotkeyField | null) => void;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice: (message: string | null) => void;
}

export function HotkeyRecorderPanel({
  hotkeys,
  hotkeyWarnings,
  recordingField,
  onRecordingFieldChange,
  onStateChange,
  onNotice,
}: HotkeyRecorderPanelProps) {
  const conflictSet = new Set(hotkeyWarnings);

  async function handleDisableHotkey(field: HotkeyField) {
    onRecordingFieldChange(null);
    onNotice(null);
    try {
      const next = await updateHotkeys({
        ...hotkeys,
        [field]: "",
      });
      onStateChange(next);
    } catch {
      onNotice("禁用快捷键失败，请稍后重试。");
    }
  }

  async function handleResetHotkeys() {
    onRecordingFieldChange(null);
    onNotice(null);
    try {
      const next = await resetHotkeys();
      onStateChange(next);
    } catch {
      onNotice("恢复默认快捷键失败，请稍后重试。");
    }
  }

  return (
    <section className="panel">
      <div className="panel-heading-row">
        <div className="panel-heading">游戏内全局热键（点击录键）</div>
        <button
          type="button"
          className="inline-link-btn"
          title="恢复全部默认 Ctrl+Alt+Shift+* 热键"
          onClick={() => void handleResetHotkeys()}
        >
          <RotateCcw size={11} />
          恢复默认
        </button>
      </div>
      <div className="hotkey-list">
        {HOTKEY_FIELDS.map(({ field, label }) => {
          const combo = hotkeys[field];
          const isRecording = recordingField === field;
          const isConflict = conflictSet.has(field);
          return (
            <div
              className={`hotkey-item ${isConflict ? "conflict" : ""}`}
              key={field}
            >
              <span className="hotkey-label">
                {label}
                {isConflict && (
                  <span className="hotkey-conflict-tag">冲突</span>
                )}
              </span>
              <div className="hotkey-controls">
                <button
                  type="button"
                  className={`kbd-btn ${isRecording ? "recording" : ""} ${isConflict ? "conflict" : ""} ${!combo ? "disabled" : ""}`}
                  title={
                    isRecording
                      ? "按组合键完成录制，按 Esc 取消"
                      : "点击后按下新的组合键"
                  }
                  onClick={() =>
                    onRecordingFieldChange(isRecording ? null : field)
                  }
                >
                  {isRecording ? "按键中...(Esc)" : combo || "已禁用"}
                </button>
                {combo && (
                  <button
                    type="button"
                    className="hotkey-clear-btn"
                    title="禁用此热键"
                    onClick={() => void handleDisableHotkey(field)}
                  >
                    禁用
                  </button>
                )}
              </div>
            </div>
          );
        })}
      </div>
      {hotkeyWarnings.length > 0 && (
        <div className="warning-box">
          标红热键可能与其他软件冲突或格式无效，点击对应按钮即可重新录键或禁用，也可通过系统托盘菜单随时操作。
        </div>
      )}
    </section>
  );
}
