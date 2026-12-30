import { describe, expect, it } from "vitest";
import {
  clampPlaybackRate,
  formatPlaybackRate,
  nextPlaybackRate,
  stepVolume,
} from "./playbackControls";

describe("playbackControls helpers", () => {
  it("steps and clamps volume without floating-point drift", () => {
    expect(stepVolume(0.2, 0.1)).toBe(0.3);
    expect(stepVolume(0.3, -0.1)).toBe(0.2);
    expect(stepVolume(0.95, 0.1)).toBe(1);
    expect(stepVolume(0.05, -0.1)).toBe(0);
    expect(stepVolume(Number.NaN, -0.1)).toBe(0.9);
  });

  it("cycles playback rates cleanly across standard steps", () => {
    expect(nextPlaybackRate(1)).toBe(1.25);
    expect(nextPlaybackRate(1.25)).toBe(1.5);
    expect(nextPlaybackRate(1.5)).toBe(2);
    expect(nextPlaybackRate(2)).toBe(0.75);
    expect(nextPlaybackRate(0.75)).toBe(1);
    // Custom intermediate rate advances to the next higher preset
    expect(nextPlaybackRate(1.1)).toBe(1.25);
    expect(nextPlaybackRate(3)).toBe(0.75);
    expect(nextPlaybackRate(Number.NaN)).toBe(1);
  });

  it("clamps and formats playback rates cleanly", () => {
    expect(clampPlaybackRate(1.25)).toBe(1.25);
    expect(clampPlaybackRate(0.1)).toBe(0.25);
    expect(clampPlaybackRate(9)).toBe(4);
    expect(clampPlaybackRate(Number.NaN)).toBe(1);
    expect(formatPlaybackRate(1)).toBe("1x");
    expect(formatPlaybackRate(1.25)).toBe("1.25x");
    expect(formatPlaybackRate(1.5)).toBe("1.5x");
  });
});
