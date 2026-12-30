import { describe, expect, it } from "vitest";
import {
  detectActiveHotkeyPreset,
  FUNCTION_HOTKEYS,
  HOTKEY_PRESETS,
  NUMPAD_HOTKEYS,
} from "./hotkeyPresets";
import { DEFAULT_HOTKEYS } from "./types";

describe("hotkey presets", () => {
  it("defines distinct non-empty shortcuts within each preset", () => {
    for (const [id, map] of Object.entries(HOTKEY_PRESETS)) {
      const values = Object.values(map);
      expect(values.length, `preset ${id} count`).toBe(15);
      for (const combo of values) {
        expect(combo.trim().length, `empty shortcut in ${id}`).toBeGreaterThan(
          0,
        );
      }
      const normalized = new Set(values.map((v) => v.trim().toLowerCase()));
      expect(
        normalized.size,
        `duplicate shortcut in preset ${id}`,
      ).toBe(values.length);
    }
  });

  it("detects matching presets case-insensitively and returns null for custom maps", () => {
    expect(detectActiveHotkeyPreset(DEFAULT_HOTKEYS)).toBe("default");
    expect(detectActiveHotkeyPreset(NUMPAD_HOTKEYS)).toBe("numpad");
    expect(detectActiveHotkeyPreset(FUNCTION_HOTKEYS)).toBe("function");
    expect(
      detectActiveHotkeyPreset({
        ...NUMPAD_HOTKEYS,
        toggleClickThrough: "numpad0",
      }),
    ).toBe("numpad");
    expect(
      detectActiveHotkeyPreset({
        ...DEFAULT_HOTKEYS,
        toggleClickThrough: "F12",
      }),
    ).toBeNull();
  });
});
