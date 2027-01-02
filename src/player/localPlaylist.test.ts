import { describe, expect, it } from "vitest";
import {
  isSubtitleFilename,
  isVideoFile,
  matchSubtitleIndex,
  sortFilesNaturally,
  srtToVtt,
} from "./localPlaylist";

describe("localPlaylist utilities", () => {
  it("classifies video and subtitle files accurately", () => {
    expect(isVideoFile({ name: "movie.mkv", type: "" })).toBe(true);
    expect(isVideoFile({ name: "clip.mp4", type: "video/mp4" })).toBe(true);
    expect(isVideoFile({ name: "subs.srt", type: "text/plain" })).toBe(false);

    expect(isSubtitleFilename("episode01.srt")).toBe(true);
    expect(isSubtitleFilename("episode01.zh.VTT")).toBe(true);
    expect(isSubtitleFilename("episode01.mp4")).toBe(false);
  });

  it("sorts episode filenames in natural numeric order", () => {
    const sorted = sortFilesNaturally([
      { name: "Show EP10.mp4" },
      { name: "Show EP2.mp4" },
      { name: "Show EP1.mp4" },
      { name: "Show EP11.mp4" },
    ]);
    expect(sorted.map((f) => f.name)).toEqual([
      "Show EP1.mp4",
      "Show EP2.mp4",
      "Show EP10.mp4",
      "Show EP11.mp4",
    ]);
  });

  it("matches exact, language-suffixed, and single-pair subtitles", () => {
    const subs = [
      { name: "Anime.EP01.zh.srt" },
      { name: "Anime.EP02.vtt" },
    ];
    expect(matchSubtitleIndex("Anime.EP01.mkv", subs, 2)).toBe(0);
    expect(matchSubtitleIndex("Anime.EP02.mkv", subs, 2)).toBe(1);
    expect(matchSubtitleIndex("Anime.EP03.mkv", subs, 2)).toBe(-1);

    // Single video + single subtitle dropped together auto-matches regardless of filename.
    expect(
      matchSubtitleIndex("recording.mp4", [{ name: "translated.srt" }], 1),
    ).toBe(0);
  });

  it("converts SRT with BOM and CRLF into valid WebVTT", () => {
    const srt =
      "\uFEFF1\r\n0:00:01,5 --> 00:00:04,250\r\nHello, <i>GhostTV</i>!\r\n\r\n2\r\n00:00:05,000 --> 00:00:08,125\r\nSecond line\r\nThird line\r\n";
    const vtt = srtToVtt(srt);
    expect(vtt.startsWith("WEBVTT\n\n")).toBe(true);
    expect(vtt).toContain("00:00:01.500 --> 00:00:04.250\nHello, <i>GhostTV</i>!");
    expect(vtt).toContain("00:00:05.000 --> 00:00:08.125\nSecond line\nThird line");
    expect(vtt).not.toMatch(/^1$/m);
    expect(vtt).not.toMatch(/^2$/m);
  });

  it("passes existing WebVTT through cleanly", () => {
    const vtt = "\uFEFFWEBVTT\r\n\r\n00:00:01.000 --> 00:00:03.000\r\nAlready VTT\r\n";
    expect(srtToVtt(vtt)).toBe("WEBVTT\n\n00:00:01.000 --> 00:00:03.000\nAlready VTT\n");
  });
});
