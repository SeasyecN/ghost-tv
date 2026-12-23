import type { SiteAdapter } from "./types";

export const genericAdapter: SiteAdapter = {
  id: "generic",
  name: "Web / Local",
  shortLabel: "WEB",
  accentColor: "#38BDF8",
  homeUrl: "ghosttv://home",
  hostPatterns: [/.*/],
  watchPathPatterns: [],
  videoSelectors: ['video[data-ghosttv-local="true"]', "video"],
  pureModeCss: "",
};
