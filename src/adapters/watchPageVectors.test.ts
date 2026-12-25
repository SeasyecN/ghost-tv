import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import vm from "node:vm";
import { describe, expect, it } from "vitest";
import vectors from "./watch-page-vectors.json";

function loadExtensionIsSupportedWatchPage(): (href: string) => boolean {
  const source = readFileSync(
    resolve(__dirname, "../../extensions/browser-companion/content.js"),
    "utf8",
  );
  // Extract the pure URL predicate directly from content.js so tests verify the exact shipped code.
  const match = source.match(
    /function isSupportedWatchPage\(href\)\s*\{[\s\S]*?\n {2}\}/,
  );
  if (!match) {
    throw new Error("Could not locate isSupportedWatchPage in content.js");
  }
  const fn = vm.runInNewContext(`(${match[0]})`, { URL }) as (
    href: string,
  ) => boolean;
  return fn;
}

describe("browser companion watch-page parity", () => {
  const isSupportedWatchPage = loadExtensionIsSupportedWatchPage();

  it("matches all shared watchPages vectors", () => {
    for (const url of vectors.watchPages) {
      expect(isSupportedWatchPage(url), `expected watch page: ${url}`).toBe(
        true,
      );
    }
  });

  it("rejects all shared nonWatchPages vectors", () => {
    for (const url of vectors.nonWatchPages) {
      expect(isSupportedWatchPage(url), `expected non-watch page: ${url}`).toBe(
        false,
      );
    }
  });

  it("does not auto-match arbitrary self-hosted instances in content.js", () => {
    for (const url of [
      ...vectors.selfHostedWatchPages,
      ...vectors.selfHostedNonWatchPages,
    ]) {
      expect(
        isSupportedWatchPage(url),
        `expected self-hosted URL excluded from content.js pill: ${url}`,
      ).toBe(false);
    }
  });
});
