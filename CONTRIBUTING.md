# Contributing to GhostTV

Thanks for helping make **GhostTV** better! One of the easiest and highest-impact ways to contribute is adding or improving a **Site Adapter**.

## Adding a New Site Adapter

1. Create `src/adapters/<site>.ts` implementing `SiteAdapter` from `src/adapters/types.ts`:
   - `hostPatterns`: domains handled by this adapter (and optional `matchUrl` for self-hosted/custom-port instances)
   - `watchPathPatterns` / `isWatchUrl`: return `true` **only** on playback pages (not home/search/profile pages) so users can browse normally before picking a video
   - `pureModeCss`: CSS rules that hide navbars/sidebars/comments and stretch the native video player (plus native danmaku/captions) to `100vw × 100vh`
   - `videoSelectors`: ordered CSS selectors for finding the main `<video>` element
   - Leave `homeUrl` empty (`""`) for self-hosted adapters without a universal public homepage; UI strips filter out empty `homeUrl` buttons automatically.
2. Register your adapter in `src/adapters/registry.ts` inside `SITE_ADAPTERS`.
3. Sync watch-page matching across all layers:
   - Add watch and non-watch URLs to `src/adapters/watch-page-vectors.json` (use `selfHostedWatchPages` / `selfHostedNonWatchPages` for dynamic self-hosted hosts) and update `src/adapters/registry.test.ts`.
   - Mirror the watch-page rule in `src-tauri/crates/ghost-core/src/resource_filter.rs`.
   - For fixed-domain public sites, add `content_scripts.matches`, selectors, and `isSupportedWatchPage` rules in `extensions/browser-companion/manifest.json` & `content.js` (do **not** expand cookie `host_permissions` or add `<all_urls>`).
4. Run verification before opening a PR:
   ```bash
   node scripts/bump-version.mjs --check
   pnpm build:bridge
   pnpm lint
   pnpm typecheck
   pnpm test
   cargo test --manifest-path src-tauri/crates/ghost-core/Cargo.toml
   cargo test --manifest-path src-tauri/Cargo.toml --lib
   ```

## Hard Boundaries

- **Anti-Cheat Safety**: Never introduce DLL injection, DirectX/Vulkan hooks, or process memory reads.
- **IPC Isolation**: Never grant remote video URLs Tauri IPC permissions or add `"remote"` / `"windows"` wildcards in `src-tauri/capabilities/`.
- **Generated Bridge**: Never edit `src-tauri/generated/stage-bridge.js` by hand — edit `src/adapters/` and run `pnpm build:bridge`.
