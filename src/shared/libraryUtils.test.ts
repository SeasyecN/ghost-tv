import { describe, expect, it } from "vitest";
import {
  filterLibraryItems,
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

  it("filters library items by title, URL, or site name", () => {
    const items = [
      {
        url: "https://www.bilibili.com/video/BV1xx411c7mD",
        title: "黑神话悟空Boss战",
        updatedAt: 100,
      },
      {
        url: "https://www.douyu.com/660000",
        title: "LOL S赛主台",
        updatedAt: 110,
      },
      {
        url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        title: "Rust Conf Keynote",
        updatedAt: 120,
      },
    ];
    const siteOf = (url: string) =>
      url.includes("bilibili")
        ? "Bilibili B站"
        : url.includes("douyu")
          ? "斗鱼"
          : "YouTube YT";

    expect(filterLibraryItems(items, "  ", siteOf)).toHaveLength(3);
    expect(filterLibraryItems(items, "bv1xx", siteOf)).toEqual([items[0]]);
    expect(filterLibraryItems(items, "b站", siteOf)).toEqual([items[0]]);
    expect(filterLibraryItems(items, "斗鱼", siteOf)).toEqual([items[1]]);
    expect(filterLibraryItems(items, "rust", siteOf)).toEqual([items[2]]);
    expect(filterLibraryItems(items, "twitch", siteOf)).toEqual([]);
  });
});
