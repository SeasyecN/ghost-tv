import { describe, expect, it } from "vitest";
import {
  isAuthHost,
  isWatchPage,
  matchAdapter,
  resolveNavigationInput,
} from "./registry";

describe("site adapter registry", () => {
  it("matches supported sites by hostname", () => {
    expect(matchAdapter("https://www.bilibili.com/video/BV1xx411c7mD").id).toBe(
      "bilibili",
    );
    expect(matchAdapter("https://live.bilibili.com/21452505").id).toBe(
      "bilibili",
    );
    expect(matchAdapter("https://www.youtube.com/watch?v=dQw4w9WgXcQ").id).toBe(
      "youtube",
    );
    expect(matchAdapter("https://youtu.be/dQw4w9WgXcQ").id).toBe("youtube");
    expect(matchAdapter("https://www.twitch.tv/shroud").id).toBe("twitch");
    expect(matchAdapter("https://example.com/movie").id).toBe("generic");
  });

  it("distinguishes watch pages from browse/profile pages", () => {
    expect(isWatchPage("https://www.bilibili.com/video/BV1GJ411x7h7")).toBe(
      true,
    );
    expect(isWatchPage("https://www.bilibili.com/bangumi/play/ep12345")).toBe(
      true,
    );
    expect(isWatchPage("https://live.bilibili.com/6")).toBe(true);
    expect(isWatchPage("https://www.bilibili.com/")).toBe(false);
    expect(isWatchPage("https://space.bilibili.com/123456")).toBe(false);

    expect(isWatchPage("https://www.youtube.com/watch?v=abc123")).toBe(true);
    expect(isWatchPage("https://youtu.be/abc12345")).toBe(true);
    expect(isWatchPage("https://www.youtube.com/results?search_query=rust")).toBe(
      false,
    );

    expect(isWatchPage("https://www.twitch.tv/caedrel")).toBe(true);
    expect(isWatchPage("https://www.twitch.tv/videos/2199912345")).toBe(true);
    expect(isWatchPage("https://www.twitch.tv/directory/following")).toBe(
      false,
    );
  });

  it("resolves BV/av shortcuts, bare domains, and search queries safely", () => {
    expect(resolveNavigationInput("BV1xx411c7mD")).toEqual({
      url: "https://www.bilibili.com/video/BV1xx411c7mD",
      adapterId: "bilibili",
      isLocalStage: false,
    });

    expect(resolveNavigationInput("av170001")).toEqual({
      url: "https://www.bilibili.com/video/av170001",
      adapterId: "bilibili",
      isLocalStage: false,
    });

    expect(resolveNavigationInput("youtube.com/watch?v=123")).toEqual({
      url: "https://youtube.com/watch?v=123",
      adapterId: "youtube",
      isLocalStage: false,
    });

    expect(resolveNavigationInput("黑神话 悟空 攻略")).toEqual({
      url: "https://search.bilibili.com/all?keyword=%E9%BB%91%E7%A5%9E%E8%AF%9D%20%E6%82%9F%E7%A9%BA%20%E6%94%BB%E7%95%A5",
      adapterId: "bilibili",
      isLocalStage: false,
    });

    expect(resolveNavigationInput("")).toEqual({
      url: "ghosttv://home",
      adapterId: "generic",
      isLocalStage: true,
    });
  });

  it("rejects unsafe URL schemes", () => {
    expect(() => resolveNavigationInput("javascript:alert(1)")).toThrow();
    expect(() => resolveNavigationInput("file:///etc/passwd")).toThrow();
    expect(() => resolveNavigationInput("data:text/html,<h1>x</h1>")).toThrow();
  });

  it("identifies OAuth login hosts so popups are not hijacked", () => {
    expect(isAuthHost("passport.bilibili.com")).toBe(true);
    expect(isAuthHost("accounts.google.com")).toBe(true);
    expect(isAuthHost("www.bilibili.com")).toBe(false);
  });
});
