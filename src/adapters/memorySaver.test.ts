import { afterEach, describe, expect, it, vi } from "vitest";
import { bilibiliAdapter } from "./bilibili";
import {
  COMPACT_QUALITY_MAX_WIDTH,
  createCompactQualityController,
  normalizeWatchKey,
  ORIG_SRC_ATTR,
  ORIG_SRCSET_ATTR,
  releaseHiddenImages,
  restoreHiddenImages,
  syncMemorySaverImages,
} from "./memorySaver";
import { twitchAdapter } from "./twitch";
import type { SiteAdapter } from "./types";
import { youtubeAdapter } from "./youtube";

interface FakeElement {
  tagName: string;
  textContent?: string;
  classList?: { contains: (name: string) => boolean };
  click: ReturnType<typeof vi.fn>;
  remove: ReturnType<typeof vi.fn>;
  getAttribute: (name: string) => string | null;
  setAttribute: (name: string, value: string) => void;
  removeAttribute: (name: string) => void;
  hasAttribute: (name: string) => boolean;
  set src(value: string);
  get src(): string;
  readonly srcSetCalls: string[];
  readonly removedAttrs: string[];
}

function createFakeElement(
  tagName: string,
  attrs: Record<string, string> = {},
  extra: { textContent?: string; classes?: string[] } = {},
): FakeElement {
  const store = new Map<string, string>(Object.entries(attrs));
  const srcSetCalls: string[] = [];
  const removedAttrs: string[] = [];
  const classes = new Set(extra.classes ?? []);
  return {
    tagName,
    textContent: extra.textContent,
    classList: { contains: (name: string) => classes.has(name) },
    click: vi.fn(),
    remove: vi.fn(),
    srcSetCalls,
    removedAttrs,
    getAttribute: (name: string) => store.get(name) ?? null,
    setAttribute: (name: string, value: string) => {
      store.set(name, value);
    },
    removeAttribute: (name: string) => {
      removedAttrs.push(name);
      store.delete(name);
    },
    hasAttribute: (name: string) => store.has(name),
    set src(value: string) {
      srcSetCalls.push(value);
      store.set("src", value);
    },
    get src(): string {
      return store.get("src") ?? "";
    },
  };
}

function createFakeRoot(
  map: Record<string, FakeElement[]>,
  throwSelectors: string[] = [],
): ParentNode {
  const invalid = new Set(throwSelectors);
  return {
    querySelectorAll: (selector: string) => {
      if (invalid.has(selector)) {
        throw new Error(`Invalid selector: ${selector}`);
      }
      return (map[selector] ?? []) as unknown as NodeListOf<Element>;
    },
  } as ParentNode;
}

const originalDocument = globalThis.document;
const originalWindow = globalThis.window;
const originalHistory = globalThis.history;

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
  if (originalDocument === undefined) {
    Reflect.deleteProperty(globalThis, "document");
  } else {
    globalThis.document = originalDocument;
  }
  if (originalWindow === undefined) {
    Reflect.deleteProperty(globalThis, "window");
  } else {
    globalThis.window = originalWindow;
  }
  if (originalHistory === undefined) {
    Reflect.deleteProperty(globalThis, "history");
  } else {
    globalThis.history = originalHistory;
  }
});

describe("adapter memorySaverImageSelectors", () => {
  const forbiddenRoots = [
    ".bpx-player-container",
    ".bpx-player-dm-wrap",
    ".bpx-player-video-wrap",
    "#bilibili-player",
    "#live-player",
    "#movie_player",
    "#player",
    ".video-player__container",
  ];

  it("defines non-empty image selectors strictly outside player internals", () => {
    for (const adapter of [bilibiliAdapter, youtubeAdapter, twitchAdapter]) {
      const selectors = adapter.memorySaverImageSelectors ?? [];
      expect(selectors.length).toBeGreaterThan(0);
      for (const selector of selectors) {
        expect(selector).toMatch(/(^|\s)img(\.|$|\s)/i);
        for (const root of forbiddenRoots) {
          expect(selector).not.toContain(root);
        }
      }
    }
  });
});

describe("youtubeAdapter.preferCompactQuality", () => {
  const dummyVideo = {} as HTMLVideoElement;

  function stubMoviePlayer(player: Record<string, unknown> | null) {
    vi.stubGlobal("document", {
      getElementById: (id: string) => (id === "movie_player" ? player : null),
    });
  }

  it.each(["hd1080", "hd1440", "hd2160", "highres"])(
    "switches %s down to hd720 once when hd720 is available",
    (level) => {
      const setPlaybackQualityRange = vi.fn();
      stubMoviePlayer({
        getPlaybackQuality: () => level,
        getAvailableQualityLevels: () => [level, "hd720", "large"],
        setPlaybackQualityRange,
      });

      expect(youtubeAdapter.preferCompactQuality?.(dummyVideo)).toBe(true);
      expect(setPlaybackQualityRange).toHaveBeenCalledTimes(1);
      expect(setPlaybackQualityRange).toHaveBeenCalledWith("hd720", "hd720");
    },
  );

  it.each(["hd720", "large", "medium", "small", "auto"])(
    "does nothing when current quality is %s",
    (level) => {
      const setPlaybackQualityRange = vi.fn();
      stubMoviePlayer({
        getPlaybackQuality: () => level,
        getAvailableQualityLevels: () => ["hd1080", "hd720", "large", "medium"],
        setPlaybackQualityRange,
      });

      expect(youtubeAdapter.preferCompactQuality?.(dummyVideo)).toBe(false);
      expect(setPlaybackQualityRange).not.toHaveBeenCalled();
    },
  );

  it("returns false when hd720 is unavailable or #movie_player is missing", () => {
    const setPlaybackQualityRange = vi.fn();
    stubMoviePlayer({
      getPlaybackQuality: () => "hd1080",
      getAvailableQualityLevels: () => ["hd1080", "large"],
      setPlaybackQualityRange,
    });
    expect(youtubeAdapter.preferCompactQuality?.(dummyVideo)).toBe(false);
    expect(setPlaybackQualityRange).not.toHaveBeenCalled();

    stubMoviePlayer(null);
    expect(youtubeAdapter.preferCompactQuality?.(dummyVideo)).toBe(false);
  });
});

describe("bilibiliAdapter.preferCompactQuality", () => {
  const dummyVideo = {} as HTMLVideoElement;

  function stubBilibiliDom(activeLabel: string | null, items: FakeElement[]) {
    vi.stubGlobal("document", {
      querySelector: (selector: string) =>
        selector === ".bpx-player-ctrl-quality-result" && activeLabel !== null
          ? { textContent: activeLabel }
          : null,
      querySelectorAll: (selector: string) =>
        selector === ".bpx-player-ctrl-quality-menu-item" ? items : [],
    });
  }

  it.each([
    "1080P 高码率",
    "1080P60",
    "1080P 高清",
    "4K 超清",
    "8K 超高清",
    "HDR 真彩",
    "杜比视界",
  ])("clicks explicit 720P item once when active quality is %s", (label) => {
    const item1080 = createFakeElement(
      "LI",
      {},
      { textContent: label, classes: ["bpx-state-active"] },
    );
    const item720 = createFakeElement("LI", {}, { textContent: "720P 高清" });
    stubBilibiliDom(label, [item1080, item720]);

    expect(bilibiliAdapter.preferCompactQuality?.(dummyVideo)).toBe(true);
    expect(item720.click).toHaveBeenCalledTimes(1);
    expect(item1080.click).not.toHaveBeenCalled();
  });

  it.each(["720P 高清", "480P 清晰", "360P 流畅", "高清", "超清", "自动"])(
    "does not click when active label is %s",
    (label) => {
      const item720 = createFakeElement("LI", {}, { textContent: "720P 高清" });
      stubBilibiliDom(label, [item720]);

      expect(bilibiliAdapter.preferCompactQuality?.(dummyVideo)).toBe(false);
      expect(item720.click).not.toHaveBeenCalled();
    },
  );

  it("returns false when 720P option is absent, already active, or player missing", () => {
    const item480 = createFakeElement("LI", {}, { textContent: "480P 清晰" });
    stubBilibiliDom("1080P 高清", [item480]);
    expect(bilibiliAdapter.preferCompactQuality?.(dummyVideo)).toBe(false);
    expect(item480.click).not.toHaveBeenCalled();

    const active720 = createFakeElement(
      "LI",
      {},
      { textContent: "720P 高清", classes: ["bpx-state-active"] },
    );
    stubBilibiliDom("1080P 高清", [active720]);
    expect(bilibiliAdapter.preferCompactQuality?.(dummyVideo)).toBe(false);
    expect(active720.click).not.toHaveBeenCalled();

    stubBilibiliDom(null, [createFakeElement("LI", {}, { textContent: "720P" })]);
    expect(bilibiliAdapter.preferCompactQuality?.(dummyVideo)).toBe(false);
  });
});

describe("hidden image bitmap release and restore", () => {
  it("clears src/srcset via removeAttribute without removing nodes or assigning empty src", () => {
    const remoteImg = createFakeElement("IMG", {
      src: "https://i0.hdslb.com/bfs/archive/abc.jpg",
      srcset: "https://i0.hdslb.com/bfs/archive/abc.jpg 1x",
    });
    const dataImg = createFakeElement("IMG", {
      src: "data:image/png;base64,AAAA",
    });
    const nonImg = createFakeElement("VIDEO", {
      src: "https://cdn.example.com/video.mp4",
    });

    const root = createFakeRoot(
      {
        "#comment img": [remoteImg, dataImg, nonImg],
      },
      [":bad[selector"],
    );

    const count = releaseHiddenImages([":bad[selector", "#comment img"], root);
    expect(count).toBe(1);

    expect(remoteImg.remove).not.toHaveBeenCalled();
    expect(remoteImg.srcSetCalls).toEqual([]);
    expect(remoteImg.removedAttrs).toEqual(["src", "srcset"]);
    expect(remoteImg.getAttribute("src")).toBeNull();
    expect(remoteImg.getAttribute("srcset")).toBeNull();
    expect(remoteImg.getAttribute(ORIG_SRC_ATTR)).toBe(
      "https://i0.hdslb.com/bfs/archive/abc.jpg",
    );
    expect(remoteImg.getAttribute(ORIG_SRCSET_ATTR)).toBe(
      "https://i0.hdslb.com/bfs/archive/abc.jpg 1x",
    );

    // Inline data: placeholders are preserved untouched so they never break on restore
    expect(dataImg.removedAttrs).toEqual([]);
    expect(dataImg.getAttribute("src")).toBe("data:image/png;base64,AAAA");
    expect(dataImg.getAttribute(ORIG_SRC_ATTR)).toBeNull();

    expect(nonImg.removedAttrs).toEqual([]);
    expect(nonImg.getAttribute("src")).toBe("https://cdn.example.com/video.mp4");
  });

  it("releases and restores <picture><source srcset> alongside hidden <img>", () => {
    const sourceEl = createFakeElement("SOURCE", {
      srcset: "https://i0.hdslb.com/bfs/archive/cover.avif 1x",
    });
    const pictureEl = {
      tagName: "PICTURE",
      querySelectorAll: (sel: string) => (sel === "source" ? [sourceEl] : []),
    };
    const imgEl = createFakeElement("IMG", {
      src: "https://i0.hdslb.com/bfs/archive/cover.jpg",
    });
    (imgEl as unknown as { closest: (s: string) => unknown }).closest = (
      s: string,
    ) => (s === "picture" ? pictureEl : null);

    const backupSelector = `[${ORIG_SRC_ATTR}], [${ORIG_SRCSET_ATTR}]`;
    const root = createFakeRoot({
      ".rec-list img": [imgEl],
      [backupSelector]: [imgEl, sourceEl],
    });

    expect(releaseHiddenImages([".rec-list img"], root)).toBe(1);
    expect(imgEl.getAttribute("src")).toBeNull();
    expect(sourceEl.getAttribute("srcset")).toBeNull();
    expect(sourceEl.getAttribute(ORIG_SRCSET_ATTR)).toBe(
      "https://i0.hdslb.com/bfs/archive/cover.avif 1x",
    );

    expect(restoreHiddenImages(root)).toBe(2);
    expect(imgEl.getAttribute("src")).toBe(
      "https://i0.hdslb.com/bfs/archive/cover.jpg",
    );
    expect(sourceEl.getAttribute("srcset")).toBe(
      "https://i0.hdslb.com/bfs/archive/cover.avif 1x",
    );
    expect(sourceEl.getAttribute(ORIG_SRCSET_ATTR)).toBeNull();
  });

  it("restores saved attrs when memorySaver=false, pureMode=false, or not a watch page", () => {
    const img = createFakeElement("IMG", {
      src: "https://i.ytimg.com/vi/other/hqdefault.jpg",
    });
    const freshImg = createFakeElement("IMG", {
      [ORIG_SRC_ATTR]: "https://i.ytimg.com/vi/old/hqdefault.jpg",
      src: "https://i.ytimg.com/vi/new/hqdefault.jpg",
    });
    const backupSelector = `[${ORIG_SRC_ATTR}], [${ORIG_SRCSET_ATTR}]`;
    const root = createFakeRoot({
      "#secondary img": [img],
      [backupSelector]: [img, freshImg],
    });

    expect(
      syncMemorySaverImages({
        enabled: false,
        pureMode: true,
        isWatch: true,
        selectors: ["#secondary img"],
        root,
      }),
    ).toBe(0);
    expect(img.getAttribute("src")).toBe(
      "https://i.ytimg.com/vi/other/hqdefault.jpg",
    );
    // freshImg keeps its newer live src while clearing stale backup metadata
    expect(freshImg.getAttribute("src")).toBe(
      "https://i.ytimg.com/vi/new/hqdefault.jpg",
    );
    expect(freshImg.getAttribute(ORIG_SRC_ATTR)).toBeNull();

    expect(
      syncMemorySaverImages({
        enabled: true,
        pureMode: true,
        isWatch: true,
        selectors: ["#secondary img"],
        root,
      }),
    ).toBe(1);
    expect(img.getAttribute("src")).toBeNull();

    expect(
      syncMemorySaverImages({
        enabled: true,
        pureMode: false,
        isWatch: true,
        selectors: ["#secondary img"],
        root,
      }),
    ).toBe(1);
    expect(img.getAttribute("src")).toBe(
      "https://i.ytimg.com/vi/other/hqdefault.jpg",
    );
    expect(img.getAttribute(ORIG_SRC_ATTR)).toBeNull();

    // Non-watch page also restores rather than releasing
    releaseHiddenImages(["#secondary img"], root);
    expect(
      syncMemorySaverImages({
        enabled: true,
        pureMode: true,
        isWatch: false,
        selectors: ["#secondary img"],
        root,
      }),
    ).toBe(1);
    expect(img.getAttribute("src")).toBe(
      "https://i.ytimg.com/vi/other/hqdefault.jpg",
    );

    expect(restoreHiddenImages(createFakeRoot({}))).toBe(0);
  });
});

describe("compact quality controller", () => {
  it("normalizes watch URLs by stripping hash and volatile params", () => {
    expect(
      normalizeWatchKey("https://www.youtube.com/watch?v=abc123&t=42#top"),
    ).toBe("https://www.youtube.com/watch?v=abc123");
    expect(
      normalizeWatchKey("https://www.bilibili.com/video/BV1xx411c7mD?p=2&spm_id_from=1"),
    ).toBe("https://www.bilibili.com/video/BV1xx411c7mD?p=2");
  });

  it("gates by innerWidth <= 960 and invokes preferCompactQuality at most once per watch URL", () => {
    const preferCompactQuality = vi.fn(() => true);
    const adapter = { ...youtubeAdapter, preferCompactQuality } as SiteAdapter;
    const controller = createCompactQualityController(
      COMPACT_QUALITY_MAX_WIDTH,
      3,
    );
    const findVideo = () => ({}) as HTMLVideoElement;

    // Wide window skips without consuming attempts
    expect(
      controller.maybeApply({
        url: "https://www.youtube.com/watch?v=abc123",
        enabled: true,
        pureMode: true,
        isWatch: true,
        innerWidth: 1280,
        adapter,
        findVideo,
      }),
    ).toBe(false);
    expect(preferCompactQuality).not.toHaveBeenCalled();

    // Compact window triggers once
    expect(
      controller.maybeApply({
        url: "https://www.youtube.com/watch?v=abc123&t=10",
        enabled: true,
        pureMode: true,
        isWatch: true,
        innerWidth: 960,
        adapter,
        findVideo,
      }),
    ).toBe(true);
    expect(preferCompactQuality).toHaveBeenCalledTimes(1);

    // Same watch URL (even with different timestamp/hash) never triggers again
    expect(
      controller.maybeApply({
        url: "https://www.youtube.com/watch?v=abc123&t=99#comments",
        enabled: true,
        pureMode: true,
        isWatch: true,
        innerWidth: 480,
        adapter,
        findVideo,
      }),
    ).toBe(false);
    expect(preferCompactQuality).toHaveBeenCalledTimes(1);

    // New video URL triggers once
    expect(
      controller.maybeApply({
        url: "https://www.youtube.com/watch?v=def456",
        enabled: true,
        pureMode: true,
        isWatch: true,
        innerWidth: 480,
        adapter,
        findVideo,
      }),
    ).toBe(true);
    expect(preferCompactQuality).toHaveBeenCalledTimes(2);
  });

  it("caps retry attempts when preferCompactQuality keeps returning false", () => {
    const preferCompactQuality = vi.fn(() => false);
    const adapter = { ...bilibiliAdapter, preferCompactQuality } as SiteAdapter;
    const controller = createCompactQualityController(960, 2);
    const findVideo = () => ({}) as HTMLVideoElement;
    const params = {
      url: "https://www.bilibili.com/video/BV1xx411c7mD",
      enabled: true,
      pureMode: true,
      isWatch: true,
      innerWidth: 500,
      adapter,
      findVideo,
    };

    expect(controller.maybeApply(params)).toBe(false);
    expect(controller.maybeApply(params)).toBe(false);
    expect(controller.maybeApply(params)).toBe(false);
    expect(preferCompactQuality).toHaveBeenCalledTimes(2);
  });

  it("does not burn retry attempts before video mounts and reaches readyState >= 1", () => {
    const preferCompactQuality = vi.fn(() => true);
    const adapter = { ...youtubeAdapter, preferCompactQuality } as SiteAdapter;
    const controller = createCompactQualityController(960, 2);
    let currentVideo: HTMLVideoElement | null = null;
    const params = {
      url: "https://www.youtube.com/watch?v=slowLoad1",
      enabled: true,
      pureMode: true,
      isWatch: true,
      innerWidth: 500,
      adapter,
      findVideo: () => currentVideo,
    };

    for (let i = 0; i < 5; i++) {
      expect(controller.maybeApply(params)).toBe(false);
    }
    currentVideo = { readyState: 0 } as HTMLVideoElement;
    for (let i = 0; i < 5; i++) {
      expect(controller.maybeApply(params)).toBe(false);
    }
    expect(preferCompactQuality).not.toHaveBeenCalled();

    currentVideo = { readyState: 2 } as HTMLVideoElement;
    expect(controller.maybeApply(params)).toBe(true);
    expect(preferCompactQuality).toHaveBeenCalledTimes(1);
  });
});

describe("runtime bridge memorySaver integration", () => {
  it("toggles memorySaver cleanly and invokes compact quality once on compact watch pages", async () => {
    vi.resetModules();
    vi.useFakeTimers();

    const hiddenImg = createFakeElement("IMG", {
      src: "https://i.ytimg.com/vi/other123/hqdefault.jpg",
    });
    const setPlaybackQualityRange = vi.fn();
    const fakePlayer = {
      getPlaybackQuality: () => "hd1080",
      getAvailableQualityLevels: () => ["hd1080", "hd720"],
      setPlaybackQualityRange,
    };
    const fakeVideo = {
      paused: false,
      ended: false,
      readyState: 4,
      muted: false,
      volume: 1,
      getBoundingClientRect: () => ({ width: 480, height: 270 }),
    };

    const styleEl = createFakeElement("STYLE");
    const docEl = createFakeElement("HTML");
    const headEl = { appendChild: vi.fn() };
    const fakeDoc = {
      readyState: "complete",
      documentElement: docEl,
      head: headEl,
      body: docEl,
      getElementById: (id: string) => {
        if (id === "movie_player") return fakePlayer;
        if (id === "ghosttv-pure-mode-style") return styleEl;
        return null;
      },
      createElement: () => styleEl,
      addEventListener: vi.fn(),
      querySelectorAll: (selector: string) => {
        if (selector === "#secondary img") return [hiddenImg];
        if (selector === `[${ORIG_SRC_ATTR}], [${ORIG_SRCSET_ATTR}]`) {
          return [hiddenImg];
        }
        if (selector.includes("video")) return [fakeVideo];
        return [];
      },
    };

    const fakeHistory = {
      pushState: vi.fn(),
      replaceState: vi.fn(),
    };

    const fakeWindow: Record<string, unknown> = {
      innerWidth: 640,
      location: { href: "https://www.youtube.com/watch?v=main123" },
      addEventListener: vi.fn(),
      setInterval: vi.fn((cb: () => void, ms: number) => setInterval(cb, ms)),
      setTimeout: vi.fn((cb: () => void, ms: number) => setTimeout(cb, ms)),
      clearTimeout: vi.fn((id: ReturnType<typeof setTimeout>) =>
        clearTimeout(id),
      ),
    };
    fakeWindow.top = fakeWindow;
    fakeWindow.self = fakeWindow;

    vi.stubGlobal("document", fakeDoc);
    vi.stubGlobal("history", fakeHistory);
    vi.stubGlobal("window", fakeWindow);

    await import("./runtime");

    const bridge = fakeWindow.__GHOST_TV__ as {
      setMemorySaver: (enabled: boolean, silent?: boolean) => boolean;
      getState: () => { memorySaver: boolean; pureMode: boolean };
    };

    // Fail-closed until Rust explicitly syncs saved memorySaver preference
    expect(bridge).toBeDefined();
    expect(bridge.getState().memorySaver).toBe(false);
    expect(hiddenImg.getAttribute("src")).toBe(
      "https://i.ytimg.com/vi/other123/hqdefault.jpg",
    );
    expect(setPlaybackQualityRange).not.toHaveBeenCalled();

    // Once Rust syncs memorySaver=true, hidden images release and compact quality fires once
    expect(bridge.setMemorySaver(true, true)).toBe(true);
    expect(bridge.getState().memorySaver).toBe(true);
    expect(hiddenImg.getAttribute("src")).toBeNull();
    expect(hiddenImg.getAttribute(ORIG_SRC_ATTR)).toBe(
      "https://i.ytimg.com/vi/other123/hqdefault.jpg",
    );
    expect(setPlaybackQualityRange).toHaveBeenCalledTimes(1);
    expect(setPlaybackQualityRange).toHaveBeenCalledWith("hd720", "hd720");

    // Periodic interval does not re-trigger compact quality on the same video
    vi.advanceTimersByTime(3200);
    expect(setPlaybackQualityRange).toHaveBeenCalledTimes(1);

    // Turning memorySaver off silently restores hidden image
    expect(bridge.setMemorySaver(false, true)).toBe(false);
    expect(fakeWindow.__GHOST_TV_MEMORY_SAVER__).toBe(false);
    expect(bridge.getState().memorySaver).toBe(false);
    expect(hiddenImg.getAttribute("src")).toBe(
      "https://i.ytimg.com/vi/other123/hqdefault.jpg",
    );
  });
});
