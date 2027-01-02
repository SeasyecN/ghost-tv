# Contributing to GhostTV

Thanks for helping make **GhostTV** better! One of the easiest and highest-impact ways to contribute is adding or improving a **Site Adapter**.

## Adding a New Site Adapter

1. Create `src/adapters/<site>.ts` implementing `SiteAdapter` from `src/adapters/types.ts`:
   - `hostPatterns`: domains handled by this adapter (and optional `matchUrl` for self-hosted/custom-port instances)
   - `watchPathPatterns` / `isWatchUrl`: return `true` **only** on playback pages (not home/search/profile pages) so users can browse normally before picking a video
   - `pureModeCss`: CSS rules that hide navbars/sidebars/comments and stretch the native video player (plus native danmaku/captions) to `100vw × 100vh`. Promote the tightest container that wraps **both** `<video>` and the site's native player control bar (so quality/volume controls stay usable on hover), avoid applying `position: fixed; z-index: 2147483600` to nested `<video>` or inner player wrappers inside an already-fixed container (see Kick / Douyu / Douyin / Jellyfin / Plex adapters), and never hide `<body>`-level layout state classes (e.g. Huya's `body.sidebar-min`).
   - `danmakuToggleSelectors`: avoid brittle hashed CSS class names when a stable prefix or attribute selector exists (e.g. `[class*="showdanmu-"]`).
   - `videoSelectors`: ordered CSS selectors for finding the main `<video>` element
   - Leave `homeUrl` empty (`""`) for self-hosted adapters without a universal public homepage; UI strips filter out empty `homeUrl` buttons automatically.
2. Register your adapter in `src/adapters/registry.ts` inside `SITE_ADAPTERS`.
3. Sync watch-page matching across all layers:
   - Add watch and non-watch URLs to `src/adapters/watch-page-vectors.json` (use `selfHostedWatchPages` / `selfHostedNonWatchPages` for dynamic self-hosted hosts) and update `src/adapters/registry.test.ts`.
   - Mirror the watch-page rule in `src-tauri/crates/ghost-core/src/resource_filter.rs`.
   - For fixed-domain public sites, add `content_scripts.matches`, selectors, and `isSupportedWatchPage` rules in `extensions/browser-companion/manifest.json` & `content.js`. Only expand cookie `host_permissions` / `ghost-core::session` after explicit security review for sites whose auth cookies live strictly on their own root domain (never add `.google.com` or `<all_urls>`).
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

- **Anti-Cheat Safety**: Never introduce DLL injection, DirectX/Vulkan hooks, process memory reads, or cross-process `GWLP_HWNDPARENT` reparenting — use standard Win32 window styles and `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE)` only.
- **IPC Isolation**: Never grant remote video URLs Tauri IPC permissions or add `"remote"` / `"windows"` wildcards in `src-tauri/capabilities/`.
- **Generated Bridge**: Never edit `src-tauri/generated/stage-bridge.js` by hand — edit `src/adapters/` and run `pnpm build:bridge`.
- **Network & Updater Safety**: Never add background telemetry, silent update checks, or auto-downloaded/executed remote binaries. Manual update checks must stay strictly read-only and allowlist `https://github.com/SeasyecN/ghost-tv/releases/`.
- **Backup & Secret Hygiene**: Versioned config backups (`ghost-core::backup`) must enforce payload caps (`256 KB`), sanitize all imported settings/URLs, and never include handoff pairing tokens, cookies, transient click-through lock state, or OS startup registry entries.
- **System Theme, Layout & Zero-Polling Performance**: Use semantic CSS tokens from `src/shared/theme.css` so System Light (`prefers-color-scheme: light`) and Dark modes both maintain crisp contrast; keep `flex-shrink: 0` on panels with `overflow: hidden` inside flex-column scroll containers; keep animations strictly on `transform` and `opacity` (no `filter`/`box-shadow` animations, no `backdrop-filter` on scrolling regions, `prefers-reduced-motion` respected, zero active animations on the collapsed 40px top bar); and keep background schedulers (such as `sleep_timer.rs`) zero-polling when idle.
