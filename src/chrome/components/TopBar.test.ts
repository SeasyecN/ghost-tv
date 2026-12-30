import { describe, expect, it } from "vitest";
import { formatCompactDisplayUrl } from "./TopBar";

describe("formatCompactDisplayUrl", () => {
  it("strips scheme and www prefix for compact omnibox display", () => {
    expect(formatCompactDisplayUrl("https://www.huya.com/660000")).toBe(
      "huya.com/660000",
    );
    expect(
      formatCompactDisplayUrl("https://www.bilibili.com/video/BV1xx411c7mD?p=2"),
    ).toBe("bilibili.com/video/BV1xx411c7mD?p=2");
    expect(formatCompactDisplayUrl("https://www.youtube.com/")).toBe(
      "youtube.com",
    );
  });

  it("preserves non-default ports and non-www subdomains", () => {
    expect(formatCompactDisplayUrl("http://192.168.1.10:8096/web/index.html")).toBe(
      "192.168.1.10:8096/web/index.html",
    );
    expect(formatCompactDisplayUrl("https://live.bilibili.com/12345")).toBe(
      "live.bilibili.com/12345",
    );
  });

  it("returns empty string for home or blank input", () => {
    expect(formatCompactDisplayUrl("ghosttv://home")).toBe("");
    expect(formatCompactDisplayUrl("   ")).toBe("");
  });
});
