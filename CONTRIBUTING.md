# Contributing to GhostTV

Thanks for helping make **GhostTV** better! One of the easiest and highest-impact ways to contribute is adding or improving a **Site Adapter**.

## Adding a New Site Adapter

1. Create `src/adapters/<site>.ts` implementing `SiteAdapter` from `src/adapters/types.ts`:
   - `hostPatterns`: domains handled by this adapter
   - `watchPathPatterns` / `isWatchUrl`: return `true` **only** on playback pages (not home/search/profile pages) so users can browse normally before picking a video
   - `pureModeCss`: CSS rules that hide navbars/sidebars/comments and stretch the native video player (plus native danmaku/captions) to `100vw × 100vh`
   - `videoSelectors`: ordered CSS selectors for finding the main `<video>` element
2. Register your adapter in `src/adapters/registry.ts` inside `SITE_ADAPTERS`.
3. Add URL matching and watch-vs-browse test cases in `src/adapters/registry.test.ts`.
4. Run verification before opening a PR:
   ```bash
   pnpm build:bridge
   pnpm lint
   pnpm typecheck
   pnpm test
   cargo test --manifest-path src-tauri/crates/ghost-core/Cargo.toml
   ```

## Hard Boundaries

- **Anti-Cheat Safety**: Never introduce DLL injection, DirectX/Vulkan hooks, or process memory reads.
- **IPC Isolation**: Never grant remote video URLs Tauri IPC permissions in `src-tauri/capabilities/`.
- **Generated Bridge**: Never edit `src-tauri/generated/stage-bridge.js` by hand — edit `src/adapters/` and run `pnpm build:bridge`.
