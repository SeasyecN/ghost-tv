export const LOCAL_RESUME_STORAGE_KEY = "ghosttv:local-resume:v1";
const MAX_LOCAL_RESUME_ENTRIES = 30;
const MIN_RESUME_SECONDS = 3;
const END_COMPLETION_MARGIN_SECONDS = 3;

export interface LocalResumeEntry {
  time: number;
  updatedAt: number;
}

export type LocalResumeStore = Record<string, LocalResumeEntry>;

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

export function buildLocalResumeKey(file: {
  name: string;
  size: number;
  lastModified: number;
}): string {
  return `${file.name}:${file.size}:${file.lastModified}`;
}

export function formatResumeTime(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor((whole % 3600) / 60);
  const secs = whole % 60;
  const pad = (v: number) => String(v).padStart(2, "0");
  return hours > 0
    ? `${hours}:${pad(minutes)}:${pad(secs)}`
    : `${pad(minutes)}:${pad(secs)}`;
}

function getDefaultStorage(): StorageLike | null {
  try {
    return typeof window !== "undefined" ? window.localStorage : null;
  } catch {
    return null;
  }
}

function loadStore(storage: StorageLike): LocalResumeStore {
  try {
    const raw = storage.getItem(LOCAL_RESUME_STORAGE_KEY);
    if (!raw) {
      return {};
    }
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
      return {};
    }
    const clean: LocalResumeStore = {};
    for (const [k, v] of Object.entries(parsed)) {
      if (
        v &&
        typeof v === "object" &&
        typeof (v as LocalResumeEntry).time === "number" &&
        Number.isFinite((v as LocalResumeEntry).time) &&
        (v as LocalResumeEntry).time >= 0 &&
        typeof (v as LocalResumeEntry).updatedAt === "number"
      ) {
        clean[k] = {
          time: (v as LocalResumeEntry).time,
          updatedAt: (v as LocalResumeEntry).updatedAt,
        };
      }
    }
    return clean;
  } catch {
    return {};
  }
}

function saveStore(storage: StorageLike, store: LocalResumeStore): void {
  const entries = Object.entries(store).sort(
    (a, b) => b[1].updatedAt - a[1].updatedAt,
  );
  const bounded = Object.fromEntries(entries.slice(0, MAX_LOCAL_RESUME_ENTRIES));
  try {
    storage.setItem(LOCAL_RESUME_STORAGE_KEY, JSON.stringify(bounded));
  } catch {
    // Ignore storage quota or restricted-context failures.
  }
}

export function loadLocalResumeTime(
  key: string,
  storage: StorageLike | null = getDefaultStorage(),
): number | null {
  if (!storage || !key) {
    return null;
  }
  const entry = loadStore(storage)[key];
  if (!entry || entry.time < MIN_RESUME_SECONDS) {
    return null;
  }
  return entry.time;
}

export function saveLocalResumeTime(
  key: string,
  currentTime: number,
  duration: number,
  storage: StorageLike | null = getDefaultStorage(),
  now: number = Date.now(),
): void {
  if (!storage || !key || !Number.isFinite(currentTime)) {
    return;
  }
  const store = loadStore(storage);
  const finished =
    Number.isFinite(duration) &&
    duration > 0 &&
    duration - currentTime <= END_COMPLETION_MARGIN_SECONDS;
  if (finished || currentTime < MIN_RESUME_SECONDS) {
    if (key in store) {
      delete store[key];
      saveStore(storage, store);
    }
    return;
  }
  store[key] = { time: Math.floor(currentTime), updatedAt: now };
  saveStore(storage, store);
}
