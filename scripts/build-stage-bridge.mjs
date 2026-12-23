import { mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";

const __dirname = dirname(fileURLToPath(import.meta.url));
const rootDir = resolve(__dirname, "..");
const outDir = resolve(rootDir, "src-tauri/generated");

mkdirSync(outDir, { recursive: true });

await build({
  configFile: false,
  logLevel: "warn",
  build: {
    outDir,
    emptyOutDir: false,
    minify: "esbuild",
    target: "es2022",
    lib: {
      entry: resolve(rootDir, "src/adapters/runtime.ts"),
      name: "GhostTvBridge",
      formats: ["iife"],
      fileName: () => "stage-bridge.js",
    },
    rollupOptions: {
      output: {
        inlineDynamicImports: true,
      },
    },
  },
});

console.log("[ghost-tv] Built src-tauri/generated/stage-bridge.js");
