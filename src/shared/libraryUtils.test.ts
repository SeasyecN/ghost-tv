import { describe, expect, it } from "vitest";
import {
  formatRelativeTime,
  isFavoriteUrl,
  stripUrlFragment,
} from "./libraryUtils";

describe("libraryUtils", () => {
  it("strips fragments and matches favorite URLs", () => {
    expect(
      stripUrlFragment("https://www.bilibili.com/video/BV1xx411c7mD#reply"),
    ).toBe("https://www.bilibili.com/video/BV1xx411c7mD");

    const favorites = [
      {
        url: "https://www.bilibili.com/video/BV1xx411c7mD",
        title: "Demo",
        updatedAt: 100,
      },
    ];
    expect(
      isFavoriteUrl(
        favorites,
        "https://www.bilibili.com/video/BV1xx411c7mD#t=20",
      ),
    ).toBe(true);
    expect(
      isFavoriteUrl(
        favorites,
        "https://www.bilibili.com/video/BV1xx411c7mD?t=10&trackid=abc&vd_source=xyz",
      ),
    ).toBe(true);
    expect(
      isFavoriteUrl(
        favorites,
        "https://www.bilibili.com/video/BV1xx411c7mD?p=2&vd_source=xyz",
      ),
    ).toBe(false);
    expect(
      isFavoriteUrl(favorites, "https://www.youtube.com/watch?v=abc"),
    ).toBe(false);
  });

  it("formats relative timestamps in Chinese", () => {
    const now = 1_700_000_000;
    expect(formatRelativeTime(0, now)).toBe("");
    expect(formatRelativeTime(now - 10, now)).toBe("刚刚");
    expect(formatRelativeTime(now - 180, now)).toBe("3 分钟前");
    expect(formatRelativeTime(now - 7200, now)).toBe("2 小时前");
    expect(formatRelativeTime(now - 86_400 * 5, now)).toBe("5 天前");
  });
});
