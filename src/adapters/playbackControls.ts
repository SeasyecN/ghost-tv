export const PLAYBACK_RATES = [0.75, 1, 1.25, 1.5, 2] as const;

export function stepVolume(current: number, delta: number): number {
  const safeCurrent = Number.isFinite(current) ? current : 1;
  const safeDelta = Number.isFinite(delta) ? delta : 0;
  const clamped = Math.max(0, Math.min(1, safeCurrent + safeDelta));
  return Math.round(clamped * 100) / 100;
}

export function clampPlaybackRate(rate: number): number {
  if (!Number.isFinite(rate)) {
    return 1;
  }
  const clamped = Math.max(0.25, Math.min(4, rate));
  return Math.round(clamped * 100) / 100;
}

export function nextPlaybackRate(current: number): number {
  if (!Number.isFinite(current) || current <= 0) {
    return 1;
  }
  for (const candidate of PLAYBACK_RATES) {
    if (candidate > current + 0.01) {
      return candidate;
    }
  }
  return PLAYBACK_RATES[0];
}

export function formatPlaybackRate(rate: number): string {
  const rounded = Math.round(rate * 100) / 100;
  return `${rounded}x`;
}
