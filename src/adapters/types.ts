export type SiteAdapterId =
  | "bilibili"
  | "youtube"
  | "twitch"
  | "douyu"
  | "huya"
  | "douyin"
  | "kick"
  | "jellyfin"
  | "plex"
  | "generic";

export interface SiteAdapter {
  readonly id: SiteAdapterId;
  readonly name: string;
  readonly shortLabel: string;
  readonly accentColor: string;
  readonly homeUrl: string;
  readonly hostPatterns: readonly RegExp[];
  readonly matchUrl?: (url: URL) => boolean;
  readonly watchPathPatterns: readonly RegExp[];
  readonly excludePathPatterns?: readonly RegExp[];
  readonly isWatchUrl?: (url: URL) => boolean;
  readonly pureModeCss: string;
  readonly videoSelectors: readonly string[];
  readonly danmakuToggleSelectors?: readonly string[];
  readonly memorySaverImageSelectors?: readonly string[];
  readonly preferCompactQuality?: (video: HTMLVideoElement) => boolean;
}

export interface ResolvedNavigation {
  url: string;
  adapterId: SiteAdapterId;
  isLocalStage: boolean;
}
