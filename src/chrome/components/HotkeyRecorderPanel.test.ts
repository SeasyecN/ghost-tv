import { describe, expect, it } from "vitest";
import {
  formatRecordedHotkey,
  isNumLockOffNumpadEvent,
} from "./HotkeyRecorderPanel";

function createKeyEvent(
  overrides: Partial<globalThis.KeyboardEvent>,
): globalThis.KeyboardEvent {
  return {
    key: "",
    code: "",
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    ...overrides,
  } as globalThis.KeyboardEvent;
}

const ALL_NUMPAD_CODES = [
  "Numpad0",
  "Numpad1",
  "Numpad2",
  "Numpad3",
  "Numpad4",
  "Numpad5",
  "Numpad6",
  "Numpad7",
  "Numpad8",
  "Numpad9",
  "NumpadAdd",
  "NumpadSubtract",
  "NumpadMultiply",
  "NumpadDivide",
  "NumpadDecimal",
  "NumpadEnter",
] as const;

const MEDIA_KEY_CODES = [
  "MediaPlayPause",
  "MediaStop",
  "MediaTrackNext",
  "MediaTrackPrevious",
  "AudioVolumeMute",
  "AudioVolumeUp",
  "AudioVolumeDown",
] as const;

describe("formatRecordedHotkey", () => {
  it("returns null for modifier-only key events", () => {
    expect(
      formatRecordedHotkey(
        createKeyEvent({ key: "Control", code: "ControlLeft", ctrlKey: true }),
      ),
    ).toBeNull();
    expect(
      formatRecordedHotkey(
        createKeyEvent({ key: "Alt", code: "AltLeft", altKey: true }),
      ),
    ).toBeNull();
    expect(
      formatRecordedHotkey(
        createKeyEvent({ key: "Shift", code: "ShiftRight", shiftKey: true }),
      ),
    ).toBeNull();
    expect(
      formatRecordedHotkey(
        createKeyEvent({ key: "Meta", code: "MetaLeft", metaKey: true }),
      ),
    ).toBeNull();
  });

  it("rejects regular keys without modifiers", () => {
    expect(
      formatRecordedHotkey(createKeyEvent({ key: "c", code: "KeyC" })),
    ).toBeNull();
    expect(
      formatRecordedHotkey(createKeyEvent({ key: "1", code: "Digit1" })),
    ).toBeNull();
    expect(
      formatRecordedHotkey(
        createKeyEvent({ key: "ArrowLeft", code: "ArrowLeft" }),
      ),
    ).toBeNull();
    expect(
      formatRecordedHotkey(createKeyEvent({ key: " ", code: "Space" })),
    ).toBeNull();
  });

  it("formats modified key combinations in canonical order", () => {
    expect(
      formatRecordedHotkey(
        createKeyEvent({
          key: "C",
          code: "KeyC",
          ctrlKey: true,
          altKey: true,
          shiftKey: true,
        }),
      ),
    ).toBe("Ctrl+Alt+Shift+C");
    expect(
      formatRecordedHotkey(
        createKeyEvent({
          key: "5",
          code: "Digit5",
          ctrlKey: true,
          shiftKey: true,
        }),
      ),
    ).toBe("Ctrl+Shift+5");
    expect(
      formatRecordedHotkey(
        createKeyEvent({
          key: " ",
          code: "Space",
          altKey: true,
        }),
      ),
    ).toBe("Alt+Space");
  });

  it("maps Meta to Super and arrow keys to short names", () => {
    expect(
      formatRecordedHotkey(
        createKeyEvent({
          key: "k",
          code: "KeyK",
          metaKey: true,
        }),
      ),
    ).toBe("Super+K");
    expect(
      formatRecordedHotkey(
        createKeyEvent({
          key: "k",
          code: "KeyK",
          ctrlKey: true,
          altKey: true,
          shiftKey: true,
          metaKey: true,
        }),
      ),
    ).toBe("Ctrl+Alt+Shift+Super+K");
    expect(
      formatRecordedHotkey(
        createKeyEvent({
          key: "ArrowLeft",
          code: "ArrowLeft",
          ctrlKey: true,
          altKey: true,
          shiftKey: true,
        }),
      ),
    ).toBe("Ctrl+Alt+Shift+Left");
  });

  it("allows function keys alone and with modifiers", () => {
    expect(
      formatRecordedHotkey(createKeyEvent({ key: "F1", code: "F1" })),
    ).toBe("F1");
    expect(
      formatRecordedHotkey(createKeyEvent({ key: "F8", code: "F8" })),
    ).toBe("F8");
    expect(
      formatRecordedHotkey(createKeyEvent({ key: "F24", code: "F24" })),
    ).toBe("F24");
    expect(
      formatRecordedHotkey(
        createKeyEvent({
          key: "F8",
          code: "F8",
          ctrlKey: true,
          shiftKey: true,
        }),
      ),
    ).toBe("Ctrl+Shift+F8");
  });

  it("allows all supported numpad keys alone and with modifiers", () => {
    for (const code of ALL_NUMPAD_CODES) {
      expect(formatRecordedHotkey(createKeyEvent({ key: code, code }))).toBe(
        code,
      );
      expect(
        formatRecordedHotkey(
          createKeyEvent({
            key: code,
            code,
            ctrlKey: true,
            altKey: true,
          }),
        ),
      ).toBe(`Ctrl+Alt+${code}`);
    }
  });

  it("rejects numpad digit and decimal keys when NumLock is off", () => {
    const numLockOffZero = createKeyEvent({
      key: "Insert",
      code: "Numpad0",
      getModifierState: (mod: string) => mod !== "NumLock",
    });
    expect(isNumLockOffNumpadEvent(numLockOffZero)).toBe(true);
    expect(formatRecordedHotkey(numLockOffZero)).toBeNull();

    const numLockOffDecimal = createKeyEvent({
      key: "Delete",
      code: "NumpadDecimal",
      getModifierState: () => false,
    });
    expect(isNumLockOffNumpadEvent(numLockOffDecimal)).toBe(true);
    expect(formatRecordedHotkey(numLockOffDecimal)).toBeNull();

    const numLockOnZero = createKeyEvent({
      key: "0",
      code: "Numpad0",
      getModifierState: (mod: string) => mod === "NumLock",
    });
    expect(isNumLockOffNumpadEvent(numLockOnZero)).toBe(false);
    expect(formatRecordedHotkey(numLockOnZero)).toBe("Numpad0");

    // Numpad operator keys do not depend on NumLock state
    const numpadAdd = createKeyEvent({
      key: "+",
      code: "NumpadAdd",
      getModifierState: () => false,
    });
    expect(isNumLockOffNumpadEvent(numpadAdd)).toBe(false);
    expect(formatRecordedHotkey(numpadAdd)).toBe("NumpadAdd");
  });

  it("allows media keys alone and with modifiers", () => {
    for (const code of MEDIA_KEY_CODES) {
      expect(formatRecordedHotkey(createKeyEvent({ key: code, code }))).toBe(
        code,
      );
      expect(
        formatRecordedHotkey(
          createKeyEvent({ key: code, code, ctrlKey: true }),
        ),
      ).toBe(`Ctrl+${code}`);
    }
  });

  it("returns null for unsupported keys", () => {
    const unsupported = [
      "Escape",
      "Enter",
      "Tab",
      "CapsLock",
      "F0",
      "F25",
      "",
    ];
    for (const code of unsupported) {
      expect(
        formatRecordedHotkey(
          createKeyEvent({ key: code, code, ctrlKey: true }),
        ),
      ).toBeNull();
    }
  });
});
