import { RotateCcw } from "lucide-react";
import {
  detectActiveHotkeyPreset,
  HOTKEY_PRESETS,
  type HotkeyPresetId,
} from "../../shared/hotkeyPresets";
import { getMessages, type AppLocale } from "../../shared/i18n";
import { resetHotkeys, updateHotkeys } from "../../shared/tauri";
import { updateSpotlightVars } from "../../shared/theme";
import type {
  AppStateSnapshot,
  HotkeyField,
  HotkeyMap,
} from "../../shared/types";

const HOTKEY_FIELDS: readonly HotkeyField[] = [
  "toggleClickThrough",
  "bossKey",
  "cycleCorner",
  "playClipboard",
  "playPause",
  "seekBackward",
  "seekForward",
  "cycleSpeed",
  "volumeUp",
  "volumeDown",
  "toggleMute",
  "opacityUp",
  "opacityDown",
  "togglePureMode",
  "toggleDanmaku",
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
  locale?: AppLocale;
  hotkeys: HotkeyMap;
  hotkeyWarnings: string[];
  recordingField: HotkeyField | null;
  onRecordingFieldChange: (field: HotkeyField | null) => void;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice: (message: string | null) => void;
}

export function HotkeyRecorderPanel({
  locale = "zh-CN",
  hotkeys,
  hotkeyWarnings,
  recordingField,
  onRecordingFieldChange,
  onStateChange,
  onNotice,
}: HotkeyRecorderPanelProps) {
  const conflictSet = new Set(hotkeyWarnings);
  const t = getMessages(locale);
  const activePreset = detectActiveHotkeyPreset(hotkeys);

  async function handleApplyPreset(presetId: HotkeyPresetId) {
    onRecordingFieldChange(null);
    onNotice(null);
    try {
      const next = await updateHotkeys({ ...HOTKEY_PRESETS[presetId] });
      onStateChange(next);
    } catch {
      onNotice(t.hotkeyPresetAppliedFailed);
    }
  }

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
      onNotice(t.disableHotkeyFailed);
    }
  }

  async function handleResetHotkeys() {
    onRecordingFieldChange(null);
    onNotice(null);
    try {
      const next = await resetHotkeys();
      onStateChange(next);
    } catch {
      onNotice(t.resetHotkeyFailed);
    }
  }

  return (
    <section className="panel spotlight-card" onPointerMove={updateSpotlightVars}>
      <div className="panel-heading-row">
        <div className="panel-heading">{t.hotkeysHeading}</div>
        <button
          type="button"
          className="inline-link-btn"
          title={t.resetHotkeysTitle}
          onClick={() => void handleResetHotkeys()}
        >
          <RotateCcw size={11} />
          {t.resetDefaults}
        </button>
      </div>
      <div className="hotkey-preset-row">
        <span className="hotkey-preset-label">{t.hotkeyPresetLabel}</span>
        <div className="hotkey-preset-pills">
          <button
            type="button"
            className={`adapter-pill ${activePreset === "default" ? "active" : ""}`}
            onClick={() => void handleApplyPreset("default")}
          >
            {t.hotkeyPresetDefault}
          </button>
          <button
            type="button"
            className={`adapter-pill ${activePreset === "numpad" ? "active" : ""}`}
            onClick={() => void handleApplyPreset("numpad")}
          >
            {t.hotkeyPresetNumpad}
          </button>
          <button
            type="button"
            className={`adapter-pill ${activePreset === "function" ? "active" : ""}`}
            onClick={() => void handleApplyPreset("function")}
          >
            {t.hotkeyPresetFunction}
          </button>
        </div>
      </div>
      <div className="hotkey-list">
        {HOTKEY_FIELDS.map((field) => {
          const label = t.hotkeyLabels[field];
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
                  <span className="hotkey-conflict-tag">{t.conflictTag}</span>
                )}
              </span>
              <div className="hotkey-controls">
                <button
                  type="button"
                  className={`kbd-btn ${isRecording ? "recording" : ""} ${isConflict ? "conflict" : ""} ${!combo ? "disabled" : ""}`}
                  title={
                    isRecording ? t.recordingTitle : t.clickToRecordTitle
                  }
                  onClick={() =>
                    onRecordingFieldChange(isRecording ? null : field)
                  }
                >
                  {isRecording ? t.recordingPrompt : combo || t.disabledLabel}
                </button>
                {combo && (
                  <button
                    type="button"
                    className="hotkey-clear-btn"
                    title={t.disableHotkeyTitle}
                    onClick={() => void handleDisableHotkey(field)}
                  >
                    {t.disableLabel}
                  </button>
                )}
              </div>
            </div>
          );
        })}
      </div>
      {hotkeyWarnings.length > 0 && (
        <div className="warning-box">{t.hotkeyConflictWarning}</div>
      )}
    </section>
  );
}
