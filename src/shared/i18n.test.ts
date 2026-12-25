import { describe, expect, it } from "vitest";
import { getMessages, MESSAGES } from "./i18n";
import { formatRelativeTime } from "./libraryUtils";
import { formatClipboardError, formatExtensionInstallError } from "./tauri";

describe("i18n dictionaries and localized formatters", () => {
  it("keeps identical keys and non-empty strings across zh-CN and en-US", () => {
    const zh = MESSAGES["zh-CN"];
    const en = MESSAGES["en-US"];

    expect(Object.keys(en).sort()).toEqual(Object.keys(zh).sort());
    expect(Object.keys(en.hotkeyLabels).sort()).toEqual(
      Object.keys(zh.hotkeyLabels).sort(),
    );
    expect(Object.keys(en.hotkeyStripLabels).sort()).toEqual(
      Object.keys(zh.hotkeyStripLabels).sort(),
    );

    for (const [key, val] of Object.entries(en)) {
      if (typeof val === "string") {
        expect(val.trim().length, `empty en-US key: ${key}`).toBeGreaterThan(0);
      }
    }
    for (const [key, val] of Object.entries(zh)) {
      if (typeof val === "string") {
        expect(val.trim().length, `empty zh-CN key: ${key}`).toBeGreaterThan(0);
      }
    }
  });

  it("formats relative times and fallback errors in both locales", () => {
    expect(formatRelativeTime(1000, 1020, "zh-CN")).toBe("刚刚");
    expect(formatRelativeTime(1000, 1020, "en-US")).toBe("just now");
    expect(formatRelativeTime(1000, 1180, "en-US")).toBe("3m ago");
    expect(formatRelativeTime(1000, 1180, "zh-CN")).toBe("3 分钟前");
    expect(formatRelativeTime(1000, 8200, "en-US")).toBe("2h ago");
    expect(formatRelativeTime(1000, 173800, "en-US")).toBe("2d ago");

    expect(formatClipboardError("error: panic", "en-US")).toBe(
      getMessages("en-US").clipboardFallbackError,
    );
    expect(formatClipboardError("Custom English error.", "en-US")).toBe(
      "Custom English error.",
    );
    expect(formatExtensionInstallError("Custom English error.", "zh-CN")).toBe(
      getMessages("zh-CN").extensionInstallFallbackError,
    );
  });
});
