# GhostTV

**English** | [简体中文](./README.zh-CN.md)

> **Borderless, zero-injection, click-through floating mini-TV for gamers.**  
> Watch Bilibili (with native danmaku), YouTube, Twitch, Douyu, Huya, Douyin Web, Kick, Plex, self-hosted Jellyfin, or local videos while gaming — without Alt-Tabbing or risking anti-cheat flags.

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-38bdf8.svg)](./LICENSE)
[![Built with Tauri v2](https://img.shields.io/badge/Tauri-v2-a855f7.svg)](https://v2.tauri.app/)

## Download

Get the latest Windows build directly from **[GitHub Releases (Latest)](https://github.com/SeasyecN/ghost-tv/releases/latest)**:

| Asset | Description |
| --- | --- |
| `GhostTV_*_x64-setup.exe` | **Windows Installer (Recommended)** — installs Start Menu shortcut, registers `ghosttv://`, and bundles the browser extension inside the binary. |
| `GhostTV_*_x64_portable.exe` | **Portable `.exe`** — single-file zero-install binary; auto-registers `ghosttv://` and includes the built-in browser extension installer. |
| `GhostTV_*_browser-extension.zip` | **Edge / Chrome Companion Extension** (optional standalone zip) — already built into both executables ([install guide](./extensions/browser-companion/README.md)). |

> **Tip**: Verify downloads with `SHA256SUMS.txt` attached to each release.

## 30-Second Quick Start

1. **Set your game to Borderless Windowed**: GhostTV is strictly zero-injection (anti-cheat safe) with a built-in topmost Z-order guard. Exclusive fullscreen covers topmost windows, so use Borderless Windowed in-game (if your game/launcher runs as Administrator, match GhostTV's privilege level).
2. **Play & unlock HD quality (sign-in)**:
   - **Recommended**: Click **"Install Edge / Chrome Extension"** on the home screen or in Settings to send any video/stream with one click and securely sync login cookies for **Bilibili, YouTube, Twitch, Huya, and Douyu**.
   - **Without extension**: If a live stream defaults to SD quality, toggle off **Pure TV Mode** (TV icon in the top bar) once to sign in directly — your WebView2 session persists automatically.
3. **Mouse Controls & One-Handed Hotkey Presets**: Drag the top-left `GhostTV` badge to move; use top-bar playback/mute/guide (`?`) buttons or open **Control Center** for full mouse remote controls and one-click **Numpad** / **F-Keys** hotkey presets.
4. **Ghost Click-Through & Easy Unlock**: Click **Ghost** in the top bar to collapse chrome and pass clicks straight to your game; press your unlock shortcut (default `Ctrl + Alt + Shift + G`) or **right-click the system tray icon** anytime to unlock.

## Why GhostTV?

Standard browser Picture-in-Picture windows capture mouse clicks, block your minimap, strip Bilibili danmaku, and force you to Alt-Tab to skip or pause.

**GhostTV** is a tiny native desktop overlay (~10 MB with Tauri v2 + WebView2) built specifically for gaming:

- **100% Anti-Cheat Safe (Zero Injection)**: Pure OS-level topmost layered window (`WS_EX_LAYERED`, `WS_EX_TRANSPARENT`, `WS_EX_NOACTIVATE`). No DLL injection, no DirectX/Vulkan hooking, no game memory reads. Works with Borderless Windowed games.
- **Native Playback & Bilibili Danmaku**: Uses an isolated system WebView2 with persistent login cookies — keeping HD playback and Bilibili's real danmaku intact (no broken `<iframe>`).
- **One-Key Ghost Click-Through**: Collapses the control bar to `0px` and passes all mouse clicks straight through to your game.
- **Smooth Cursor Auto-Dodge & FPS/3D Mouselook Optimization**: When locked in Ghost Mode, moving your mouse near the TV smoothly fades it to near-invisible so it never blocks HUDs, minimaps, or loot. In FPS/3D games with a hidden or confined cursor, auto-dodge pauses automatically; unlocking click-through reveals the cursor, and re-locking restores focus straight back to your game without Alt-Tabbing.
- **Modular Site Adapters**: Clean per-site adapters (`src/adapters/`) covering **Bilibili, YouTube, Twitch, Douyu, Huya, Douyin Web, Kick, Plex, and self-hosted Jellyfin** auto-strip navbars, sidebars, and comments on watch pages while letting you browse normally on home/search pages.
- **Watch History & Favorites**: Built-in shared history and favorites panel on both the home screen and Settings drawer, with a topbar star toggle, favorite pinning, tracking-parameter deduplication, and automatic page-title capture (filtering out OAuth/search utility pages from `lastUrl`).
- **Multi-Monitor, Autostart & Bilingual UI (`zh-CN` / `en-US`)**: Switch GhostTV directly to any connected display from Settings or dynamically via the tray (**Move to Next Display**), toggle per-user Windows startup (`HKCU\...\Run`, no admin needed) and opt-in remember click-through lock on restart, and switch live between Simplified Chinese and English across the UI, tray menu, OSD toasts, and error messages.
- **In-Game Global Hotkeys & Local Player**: Control playback, corner position, opacity, danmaku, and boss-key hide without leaving your game (with single-key function, numpad/`NumpadEnter`, and media-key hotkey recording) — or drag-and-drop local `.mp4` / `.webm` / `.mkv` files with automatic resume playback.

## One-Click Send from Browser

Send whatever you are watching straight to GhostTV (syncing current playback timestamp and optionally locking Ghost Click-Through automatically) in 3 zero-friction ways:

1. **Built-in Edge / Chrome Companion Extension** (no zip download needed — embedded right inside GhostTV installer & portable `.exe`):
   - Click **"一键安装 Edge 插件"** or **"安装 Chrome 插件"** on the home screen or inside **Settings** to auto-extract the extension to `%LOCALAPPDATA%\GhostTV\browser-extension\`, copy the folder path to your clipboard, and open `edge://extensions` / `chrome://extensions` (enable **Developer mode** → **Load unpacked** → `Ctrl+V` + Enter).
   - Injects a subtle `👻 摸鱼` floating pill on **Bilibili / YouTube / Twitch / Douyu / Huya / Douyin Web / Kick / `app.plex.tv`** watch pages (Shadow DOM isolated, SPA-aware; no `<all_urls>` — self-hosted Jellyfin/Plex use the popup or right-click menu via `activeTab`), plus a dark-glass toolbar popup and right-click menu (**"用 GhostTV 悬浮播放"**).
   - **Popup-Free Local Loopback Direct Connect & Mutually Authenticated Session Sync**: When GhostTV is running, the extension verifies the local listener via a random-nonce `HMAC-SHA256` challenge (`GET /health?nonce=...`) using a locally persisted 256-bit pairing token (auto-bundled into `%LOCALAPPDATA%\GhostTV\browser-extension\pairing.json` by the one-click installer, or copy-pasted in Settings for manual zip loads) **before** sending any whitelisted site cookies (`.bilibili.com`, `.youtube.com`, `.twitch.tv`, `.huya.com`, or `.douyu.com` — never `.google.com`, never reading browser SQLite DBs) to `http://127.0.0.1:17892/handoff` (`X-GhostTV-Token` + extension-`Origin` gated) and WebView2's native `ICoreWebView2CookieManager`. If GhostTV is not running yet, it falls back to `ghosttv://` cold start and waits for authenticated confirmation before pausing the original video and syncing cookies.
2. **Zero-Install Bookmarklet**: Open GhostTV's **Settings** drawer to copy or drag the one-line `javascript:` bookmarklet to your bookmarks bar — works on any browser with no extension required.
3. **Clipboard Hotkey (`Ctrl + Alt + Shift + V`)**: Copy any Bilibili, YouTube, Twitch, or video URL and press `Ctrl + Alt + Shift + V` anywhere (even in-game) to play it immediately in GhostTV.

> **Boss Key Auto-Pause/Resume**: Pressing `Ctrl + Alt + Shift + H` hides GhostTV and automatically pauses playback so audio never leaks; press it again to show and resume right where you left off.

## Default Global Hotkeys

All shortcuts can be customized, disabled, or reset in **Settings** via the built-in hotkey recorder (with per-key conflict highlighting).

| Action | Default Shortcut |
| --- | --- |
| Toggle Ghost Click-Through Lock | `Ctrl + Alt + Shift + G` |
| Boss Key (Instant Hide & Auto-Pause / Show & Resume) | `Ctrl + Alt + Shift + H` |
| Cycle Window Corner Position | `Ctrl + Alt + Shift + C` |
| Play Video Link from Clipboard | `Ctrl + Alt + Shift + V` |
| Play / Pause | `Ctrl + Alt + Shift + P` |
| Seek Backward / Forward (±10s) | `Ctrl + Alt + Shift + Left` / `Right` |
| Opacity Up / Down (±10%) | `Ctrl + Alt + Shift + Up` / `Down` |
| Toggle Pure TV Mode | `Ctrl + Alt + Shift + T` |
| Toggle Bilibili Danmaku | `Ctrl + Alt + Shift + D` |
| Mute / Unmute | `Ctrl + Alt + Shift + M` |

## Architecture

```text
ghost-tv/
├── src/
│   ├── adapters/        # 9 site adapters (bilibili, youtube, twitch, douyu, huya, douyin, kick, plex, jellyfin) + generic, vectors & bridge
│   ├── chrome/          # 40px top control bar & Settings/Hotkeys/Library drawer (local IPC only)
│   ├── player/          # Home quick-launcher (extra site pills, library, local resume) & local video player
│   └── shared/          # Typed Tauri IPC helpers, zh-CN/en-US i18n, shared LibraryPanel & theme
├── src-tauri/
│   ├── crates/ghost-core/  # Pure platform-independent logic (config, library, layout, snap, dodge, resource_filter)
│   └── src/
│       ├── overlay/     # Win32 layered/transparent/no-activate & 30Hz cursor auto-dodge engine
│       ├── hotkeys.rs   # Global shortcut registry & dispatcher
│       └── lib.rs       # Single Window + dual non-overlapping child Webviews (chrome + stage)
├── extensions/
│   └── browser-companion/ # Edge / Chrome Manifest V3 one-click send extension
└── scripts/
    └── build-stage-bridge.mjs  # Compiles src/adapters/runtime.ts -> src-tauri/generated/stage-bridge.js
```

### Security Isolation & Memory Efficiency
GhostTV hosts two non-overlapping child Webviews inside one frameless OS window:
- `chrome`: Local app assets only (`index.html`, governed by `capabilities/chrome.json` with `local: true`, no `windows` wildcard, and no `remote` entries), allowed to invoke GhostTV Tauri commands.
- `stage`: Loads video sites or local `player.html` (governed by `capabilities/stage-local.json` with `local: true` and strict CSP). Remote video origins **never** receive Tauri IPC privileges; GhostTV controls them strictly one-way via the injected bridge script.
- On Windows, both Webviews share a **single WebView2 environment** (one Browser/GPU/Network process tree with tighter 24 MB disk/media caches, V8 `optimize-for-size` / 160 MB heap cap, and disabled BackForwardCache / Prerender2 / telemetry features, while keeping separate renderer processes for security isolation). The 40px `chrome` bar runs at low memory target level, and hidden renderers are suspended (`TrySuspend`) during click-through lock and boss-key hide, then resumed (`Resume`) automatically on unlock/show. An optional **Game Memory Saver Mode** (`memory_saver`, on by default) lowers the `stage` WebView2 memory target level, uses native `WebResourceRequested` filtering (only `IMAGE`/`XHR`/`FETCH`/`PING` on watch pages, with automatic URL rollback on cancelled/failed navigations) to block hidden recommendation thumbnails & known trackers with zero media-stream overhead, safely releases hidden DOM image bitmaps, and softly hints 720P on compact windows.
- The browser companion handoff server binds strictly to loopback (`127.0.0.1:17892`), stores its 256-bit random pairing token in a protected Windows `D:P` DACL file (automatically upgrading pre-existing files on startup), enforces mutual authentication (`HMAC-SHA256` nonce challenge on `GET /health?nonce=...` and constant-time `X-GhostTV-Token` verification on `POST /handoff` before reading any request body), requires exact `Content-Type: application/json` (`415` otherwise), applies an absolute per-connection deadline, reports port conflicts explicitly, validates `Host` / extension `Origin` and every cookie domain in `ghost-core`, never prints or persists cookie values to logs/`config.json`/`ghosttv://` URIs, and exposes zero read endpoints.

## Development

### Prerequisites
- Node.js 22+ and `pnpm`
- Rust toolchain (`rustup` / `cargo`)
- **Windows native**: Visual Studio C++ Build Tools + WebView2 Runtime (pre-installed on Windows 10/11)
- **Linux / WSL2 cross-compile to Windows**: `sudo apt install lld llvm clang nsis`, `rustup target add x86_64-pc-windows-msvc`, `cargo install --locked cargo-xwin`

### Commands

```bash
pnpm install
node scripts/bump-version.mjs --check  # Verify version files & CHANGELOG sync
pnpm build:bridge     # Compile site adapters into stage-bridge.js
pnpm lint             # ESLint check
pnpm typecheck        # TypeScript check
pnpm test             # Run TypeScript adapter, vector & UI utility tests
cargo test --manifest-path src-tauri/crates/ghost-core/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
pnpm tauri dev        # Run desktop app natively (Windows)
pnpm build:win        # Cross-compile Windows NSIS installer from Linux/WSL2
```

## Contributing a Site Adapter

Adding a new streaming site (e.g. Vimeo, Niconico, Emby, etc.) takes one self-contained TypeScript file + shared watch-page vectors. See [CONTRIBUTING.md](./CONTRIBUTING.md) for the step-by-step guide.

## License

[MIT + NO CLAUDE License (MITNC-1.0)](./LICENSE) © GhostTV Contributors
