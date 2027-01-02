/**
 * Pure utilities for local video playlists (natural sorting, file classification)
 * and zero-dependency SRT -> WebVTT subtitle conversion.
 */

const VIDEO_EXT_RE = /\.(?:mp4|webm|mkv|mov|m4v|ogv|avi)$/i;
const SUBTITLE_EXT_RE = /\.(?:srt|vtt)$/i;
const LANG_SUFFIX_RE = /\.(?:zh|zh-cn|zh-tw|chs|cht|sc|tc|en|en-us|ja|jp|ko|kr|fr|de|es)$/i;
const SRT_TIMECODE_RE =
  /^(\d{1,2}:\d{2}:\d{2})[,.](\d{1,3})\s*-->\s*(\d{1,2}:\d{2}:\d{2})[,.](\d{1,3})(.*)$/;

const naturalCollator = new Intl.Collator(undefined, {
  numeric: true,
  sensitivity: "base",
});

export function isSubtitleFilename(name: string): boolean {
  return SUBTITLE_EXT_RE.test(name.trim());
}

export function isVideoFile(file: { name: string; type?: string }): boolean {
  if (file.type && file.type.toLowerCase().startsWith("video/")) {
    return true;
  }
  return VIDEO_EXT_RE.test(file.name.trim());
}

export function fileStem(name: string): string {
  const trimmed = name.trim();
  const dot = trimmed.lastIndexOf(".");
  return (dot > 0 ? trimmed.slice(0, dot) : trimmed).toLowerCase();
}

function baseMediaStem(name: string): string {
  return fileStem(name).replace(LANG_SUFFIX_RE, "");
}

export function sortFilesNaturally<T extends { name: string }>(
  files: readonly T[],
): T[] {
  return [...files].sort((a, b) => naturalCollator.compare(a.name, b.name));
}

export function matchSubtitleIndex(
  videoName: string,
  subtitles: readonly { name: string }[],
  totalVideos: number,
): number {
  if (subtitles.length === 0) {
    return -1;
  }
  const exactStem = fileStem(videoName);
  const exactIdx = subtitles.findIndex((sub) => fileStem(sub.name) === exactStem);
  if (exactIdx !== -1) {
    return exactIdx;
  }

  const baseStem = baseMediaStem(videoName);
  const langIdx = subtitles.findIndex(
    (sub) => baseMediaStem(sub.name) === baseStem,
  );
  if (langIdx !== -1) {
    return langIdx;
  }

  if (totalVideos === 1 && subtitles.length === 1) {
    return 0;
  }
  return -1;
}

function padHours(hms: string): string {
  const parts = hms.split(":");
  if (parts.length === 3 && parts[0].length === 1) {
    return `0${parts[0]}:${parts[1]}:${parts[2]}`;
  }
  return hms;
}

function padMillis(ms: string): string {
  return ms.padEnd(3, "0").slice(0, 3);
}

/**
 * Converts SubRip (.srt) text into standard WebVTT (.vtt), or passes existing
 * WebVTT through cleanly after BOM/newline normalization.
 */
export function srtToVtt(raw: string): string {
  const normalized = raw
    .replace(/^\uFEFF/, "")
    .replace(/\r\n/g, "\n")
    .replace(/\r/g, "\n");

  if (/^\s*WEBVTT(?:\s|$)/i.test(normalized)) {
    return normalized.trimStart();
  }

  const lines = normalized.split("\n");
  const out: string[] = ["WEBVTT", ""];

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    const trimmed = line.trim();

    // Skip SRT numeric cue index when followed by a timestamp line.
    if (
      /^\d+$/.test(trimmed) &&
      i + 1 < lines.length &&
      SRT_TIMECODE_RE.test(lines[i + 1].trim())
    ) {
      continue;
    }

    const match = SRT_TIMECODE_RE.exec(trimmed);
    if (match) {
      const start = `${padHours(match[1])}.${padMillis(match[2])}`;
      const end = `${padHours(match[3])}.${padMillis(match[4])}`;
      const settings = match[5] ?? "";
      out.push(`${start} --> ${end}${settings}`);
      continue;
    }

    out.push(line);
  }

  return `${out.join("\n").trimEnd()}\n`;
}
