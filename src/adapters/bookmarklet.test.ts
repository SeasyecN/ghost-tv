import { describe, expect, it, vi } from "vitest";
import { buildDeepLinkUrl, buildOneClickBookmarklet } from "./bookmarklet";

interface MockVideo {
  paused: boolean;
  ended: boolean;
  currentTime: number;
  width: number;
  height: number;
  pause: ReturnType<typeof vi.fn>;
  getBoundingClientRect: () => { width: number; height: number };
}

function createMockVideo(overrides?: Partial<MockVideo>): MockVideo {
  const width = overrides?.width ?? 1280;
  const height = overrides?.height ?? 720;
  return {
    paused: false,
    ended: false,
    currentTime: 0,
    width,
    height,
    pause: vi.fn(),
    getBoundingClientRect: () => ({ width, height }),
    ...overrides,
  };
}

function runBookmarklet(
  uri: string,
  pageUrl: string,
  videos: MockVideo[],
): { location: { protocol: string; href: string } } {
  const parsed = new URL(pageUrl);
  const mockLocation = {
    protocol: parsed.protocol,
    href: pageUrl,
  };
  const mockDocument = {
    querySelectorAll: (selector: string) =>
      selector === "video" ? videos : [],
  };

  const script = uri.replace(/^javascript:/, "");
  const executor = new Function("location", "document", script) as (
    location: { protocol: string; href: string },
    document: { querySelectorAll: (selector: string) => MockVideo[] },
  ) => void;
  executor(mockLocation, mockDocument);
  return { location: mockLocation };
}

describe("buildDeepLinkUrl", () => {
  it("constructs an encoded ghosttv://play deep link", () => {
    const url = "https://www.bilibili.com/video/BV1xx411c7mD?p=2&spm_id=abc";
    expect(buildDeepLinkUrl(url)).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}`,
    );
  });

  it("appends integer start timestamp when startSeconds > 0", () => {
    const url = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
    expect(buildDeepLinkUrl(url, { startSeconds: 125.9 })).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}&t=125`,
    );
    expect(buildDeepLinkUrl(url, { startSeconds: 0 })).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}`,
    );
    expect(buildDeepLinkUrl(url, { startSeconds: -10 })).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}`,
    );
    expect(buildDeepLinkUrl(url, { startSeconds: 0.7 })).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}`,
    );
    expect(buildDeepLinkUrl(url, { startSeconds: Number.NaN })).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}`,
    );
  });

  it("appends ghost=1 only when autoGhost is true", () => {
    const url = "https://www.twitch.tv/caedrel";
    expect(buildDeepLinkUrl(url, { autoGhost: true })).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}&ghost=1`,
    );
    expect(
      buildDeepLinkUrl(url, { startSeconds: 42, autoGhost: true }),
    ).toBe(`ghosttv://play?url=${encodeURIComponent(url)}&t=42&ghost=1`);
    expect(buildDeepLinkUrl(url, { autoGhost: false })).toBe(
      `ghosttv://play?url=${encodeURIComponent(url)}`,
    );
  });

  it("rejects non-HTTP(S) and malformed URLs", () => {
    expect(() => buildDeepLinkUrl("javascript:alert(1)")).toThrow();
    expect(() => buildDeepLinkUrl("file:///etc/passwd")).toThrow();
    expect(() => buildDeepLinkUrl("not a url")).toThrow();
  });
});

describe("buildOneClickBookmarklet", () => {
  it("returns a compact single-line javascript: IIFE URI", () => {
    const basic = buildOneClickBookmarklet();
    const withGhost = buildOneClickBookmarklet({ autoGhost: true });

    expect(basic.startsWith("javascript:(function(){")).toBe(true);
    expect(basic.endsWith("})();")).toBe(true);
    expect(basic).not.toContain("\n");
    expect(basic).not.toContain("&ghost=1");

    expect(withGhost.startsWith("javascript:(function(){")).toBe(true);
    expect(withGhost.endsWith("})();")).toBe(true);
    expect(withGhost).not.toContain("\n");
    expect(withGhost).toContain("&ghost=1");
  });

  it("reads timestamp, pauses primary video, and navigates with ghost=1", () => {
    const targetUrl = "https://www.bilibili.com/video/BV1GJ411x7h7?p=3";
    const previewVideo = createMockVideo({
      paused: true,
      currentTime: 5,
      width: 240,
      height: 135,
    });
    const mainVideo = createMockVideo({
      paused: false,
      currentTime: 187.8,
      width: 1280,
      height: 720,
    });

    const bookmarklet = buildOneClickBookmarklet({ autoGhost: true });
    const { location } = runBookmarklet(bookmarklet, targetUrl, [
      previewVideo,
      mainVideo,
    ]);

    expect(mainVideo.pause).toHaveBeenCalledTimes(1);
    expect(previewVideo.pause).not.toHaveBeenCalled();
    expect(location.href).toBe(
      buildDeepLinkUrl(targetUrl, { startSeconds: 187, autoGhost: true }),
    );
  });

  it("omits t and ghost parameters when video is at 0s and autoGhost is false", () => {
    const targetUrl = "https://www.youtube.com/watch?v=abc123&list=PL42";
    const video = createMockVideo({ paused: false, currentTime: 0.4 });

    const bookmarklet = buildOneClickBookmarklet({ autoGhost: false });
    const { location } = runBookmarklet(bookmarklet, targetUrl, [video]);

    expect(video.pause).toHaveBeenCalledTimes(1);
    expect(location.href).toBe(buildDeepLinkUrl(targetUrl));
  });

  it("falls back to largest visible paused video and handles pages without video", () => {
    const targetUrl = "https://www.bilibili.com/bangumi/play/ep12345";
    const smallPaused = createMockVideo({
      paused: true,
      currentTime: 12,
      width: 160,
      height: 90,
    });
    const largePaused = createMockVideo({
      paused: true,
      currentTime: 95.2,
      width: 960,
      height: 540,
    });

    const bookmarklet = buildOneClickBookmarklet();
    const withVideos = runBookmarklet(bookmarklet, targetUrl, [
      smallPaused,
      largePaused,
    ]);
    expect(largePaused.pause).toHaveBeenCalledTimes(1);
    expect(withVideos.location.href).toBe(
      buildDeepLinkUrl(targetUrl, { startSeconds: 95 }),
    );

    const withoutVideos = runBookmarklet(bookmarklet, targetUrl, []);
    expect(withoutVideos.location.href).toBe(buildDeepLinkUrl(targetUrl));
  });

  it("ignores non-HTTP(S) pages safely", () => {
    const pageUrl = "chrome://settings/passwords";
    const video = createMockVideo({ currentTime: 50 });
    const bookmarklet = buildOneClickBookmarklet({ autoGhost: true });

    const { location } = runBookmarklet(bookmarklet, pageUrl, [video]);
    expect(video.pause).not.toHaveBeenCalled();
    expect(location.href).toBe(pageUrl);
  });
});
