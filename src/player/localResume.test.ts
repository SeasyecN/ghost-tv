import { describe, expect, it } from "vitest";
import {
  LOCAL_RESUME_STORAGE_KEY,
  buildLocalResumeKey,
  formatResumeTime,
  loadLocalResumeTime,
  saveLocalResumeTime,
  type StorageLike,
} from "./localResume";

function createMemoryStorage(): StorageLike {
  const map = new Map<string, string>();
  return {
    getItem: (key) => map.get(key) ?? null,
    setItem: (key, value) => {
      map.set(key, value);
    },
  };
}

describe("local video resume storage", () => {
  it("saves, loads, formats, and clears finished positions", () => {
    const storage = createMemoryStorage();
    const key = buildLocalResumeKey({
      name: "demo.mkv",
      size: 1024,
      lastModified: 1700000000,
    });

    expect(loadLocalResumeTime(key, storage)).toBeNull();
    saveLocalResumeTime(key, 1.5, 120, storage, 100);
    expect(loadLocalResumeTime(key, storage)).toBeNull();

    saveLocalResumeTime(key, 83.9, 120, storage, 200);
    expect(loadLocalResumeTime(key, storage)).toBe(83);
    expect(formatResumeTime(83)).toBe("01:23");
    expect(formatResumeTime(3665)).toBe("1:01:05");

    saveLocalResumeTime(key, 118.5, 120, storage, 300);
    expect(loadLocalResumeTime(key, storage)).toBeNull();
  });

  it("bounds stored entries to the 30 most recent videos", () => {
    const storage = createMemoryStorage();
    for (let i = 0; i < 35; i += 1) {
      saveLocalResumeTime(`file-${i}:10:1`, 20 + i, 200, storage, i + 1);
    }
    const raw = storage.getItem(LOCAL_RESUME_STORAGE_KEY);
    expect(raw).not.toBeNull();
    const parsed = JSON.parse(raw ?? "{}") as Record<string, unknown>;
    expect(Object.keys(parsed)).toHaveLength(30);
    expect(loadLocalResumeTime("file-0:10:1", storage)).toBeNull();
    expect(loadLocalResumeTime("file-34:10:1", storage)).toBe(54);
  });
});
