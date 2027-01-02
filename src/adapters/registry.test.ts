import { describe, expect, it } from "vitest";
import { douyinAdapter } from "./douyin";
import { douyuAdapter } from "./douyu";
import { huyaAdapter } from "./huya";
import { jellyfinAdapter } from "./jellyfin";
import { kickAdapter } from "./kick";
import { plexAdapter } from "./plex";
import {
  isAuthHost,
  isWatchPage,
  matchAdapter,
  resolveNavigationInput,
} from "./registry";
import vectors from "./watch-page-vectors.json";

describe("site adapter registry", () => {
  it("matches supported sites by hostname and instance URL rules", () => {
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
    expect(matchAdapter("https://www.douyu.com/123456").id).toBe("douyu");
    expect(matchAdapter("https://v.douyu.com/show/abcDEF-123").id).toBe("douyu");
    expect(matchAdapter("https://www.huya.com/660000").id).toBe("huya");
    expect(matchAdapter("https://live.douyin.com/1234567890").id).toBe("douyin");
    expect(matchAdapter("https://www.douyin.com/video/7123456789012345678").id).toBe(
      "douyin",
    );
    expect(matchAdapter("https://kick.com/xqc").id).toBe("kick");
    expect(matchAdapter("http://192.168.1.10:8096/web/index.html#!/home").id).toBe(
      "jellyfin",
    );
    expect(
      matchAdapter("https://media.example.com/jellyfin/web/index.html#!/movies").id,
    ).toBe("jellyfin");
    expect(matchAdapter("https://app.plex.tv/desktop/").id).toBe("plex");
    expect(
      matchAdapter("http://192.168.1.10:32400/web/index.html#!/server/abc/details").id,
    ).toBe("plex");
    expect(
      matchAdapter("https://plex.example.com/web/index.html#!/server/abc/play?key=1").id,
    ).toBe("plex");
    expect(matchAdapter("https://example.com/web/index.html#!/login").id).toBe(
      "generic",
    );
    expect(matchAdapter("https://example.com/movie").id).toBe("generic");
  });

  it("distinguishes watch pages from browse/profile pages via shared vectors", () => {
    for (const url of [
      ...vectors.watchPages,
      ...vectors.shortLinkWatchPages,
      ...vectors.selfHostedWatchPages,
    ]) {
      expect(isWatchPage(url), `expected watch page: ${url}`).toBe(true);
    }
    for (const url of [
      ...vectors.nonWatchPages,
      ...vectors.selfHostedNonWatchPages,
    ]) {
      expect(isWatchPage(url), `expected non-watch page: ${url}`).toBe(false);
    }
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

    expect(resolveNavigationInput("lofi beats", "youtube")).toEqual({
      url: "https://www.youtube.com/results?search_query=lofi%20beats",
      adapterId: "youtube",
      isLocalStage: false,
    });

    expect(resolveNavigationInput("valorant", "twitch")).toEqual({
      url: "https://www.twitch.tv/search?term=valorant",
      adapterId: "twitch",
      isLocalStage: false,
    });

    // Inline quick prefixes override default search engine.
    expect(resolveNavigationInput("yt: elden ring", "bilibili")).toEqual({
      url: "https://www.youtube.com/results?search_query=elden%20ring",
      adapterId: "youtube",
      isLocalStage: false,
    });
    expect(resolveNavigationInput("tw: faker", "bilibili")).toEqual({
      url: "https://www.twitch.tv/search?term=faker",
      adapterId: "twitch",
      isLocalStage: false,
    });
    expect(resolveNavigationInput("b: 黑神话", "youtube")).toEqual({
      url: "https://search.bilibili.com/all?keyword=%E9%BB%91%E7%A5%9E%E8%AF%9D",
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

  it("keeps Huya pure-mode CSS safe for body.sidebar-min and native player controls", () => {
    // Regression guard: Huya places `.sidebar-min` directly on <body>.
    const cssWithoutComments = huyaAdapter.pureModeCss.replace(
      /\/\*[\s\S]*?\*\//g,
      "",
    );
    expect(cssWithoutComments).not.toMatch(/\.sidebar-min\b/);
    expect(cssWithoutComments).toContain("#videoContainer");
    expect(cssWithoutComments).toContain("#player-ctrl-wrap");
    expect(cssWithoutComments).toContain("#matchComponent2");
  });

  it("keeps Kick, Douyu, and Douyin pure-mode stacking safe and selectors maintainable", () => {
    const kickCss = kickAdapter.pureModeCss.replace(/\/\*[\s\S]*?\*\//g, "");
    expect(kickCss).toContain("#video-holder #video-player");
    expect(kickCss).toContain('[data-testid="video-player"] #video-player');
    expect(kickCss).toContain("inset: auto !important");

    expect(douyuAdapter.danmakuToggleSelectors).not.toContain(".showdanmu-f560d4");
    expect(douyuAdapter.danmakuToggleSelectors).toContain('[class*="showdanmu-"]');
    const douyuCss = douyuAdapter.pureModeCss.replace(/\/\*[\s\S]*?\*\//g, "");
    expect(douyuCss).toContain(":not(#js-player-main *)");

    expect(douyinAdapter.danmakuToggleSelectors).toContain('[data-e2e="danmu-switch"]');
    const douyinCss = douyinAdapter.pureModeCss.replace(/\/\*[\s\S]*?\*\//g, "");
    expect(douyinCss).toContain(".xgplayer .douyin-player");
  });

  it("avoids promoting nested video wrappers to fixed z-index on Jellyfin and Plex", () => {
    const jellyfinCss = jellyfinAdapter.pureModeCss.replace(/\/\*[\s\S]*?\*\//g, "");
    expect(jellyfinCss).not.toMatch(/video\.htmlvideoplayer\s*\{[^}]*position:\s*fixed/i);
    expect(jellyfinCss).toContain(".videoPlayerContainer");

    const plexCss = plexAdapter.pureModeCss.replace(/\/\*[\s\S]*?\*\//g, "");
    expect(plexCss).not.toMatch(/\[class\*="VideoPlayer-"\]\s*\{[^}]*position:\s*fixed/i);
    expect(plexCss).toContain('[class*="FullPlayer-"]');
  });
});
