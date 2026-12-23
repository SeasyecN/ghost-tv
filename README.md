# GhostTV

**English** | [简体中文](./README.zh-CN.md)

> **Borderless, zero-injection, click-through floating mini-TV for gamers.**  
> Watch Bilibili (with native danmaku), YouTube, Twitch, or local videos while gaming — without Alt-Tabbing or risking anti-cheat flags.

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

## Why GhostTV?

Standard browser Picture-in-Picture windows capture mouse clicks, block your minimap, strip Bilibili danmaku, and force you to Alt-Tab to skip or pause.

**GhostTV** is a tiny native desktop overlay (~10 MB with Tauri v2 + WebView2) built specifically for gaming:

- **100% Anti-Cheat Safe (Zero Injection)**: Pure OS-level topmost layered window (`WS_EX_LAYERED`, `WS_EX_TRANSPARENT`, `WS_EX_NOACTIVATE`). No DLL injection, no DirectX/Vulkan hooking, no game memory reads. Works with Borderless Windowed games.
- **Native Playback & Bilibili Danmaku**: Uses an isolated system WebView2 with persistent login cookies — keeping HD playback and Bilibili's real danmaku intact (no broken `<iframe>`).
- **One-Key Ghost Click-Through**: Collapses the control bar to `0px` and passes all mouse clicks straight through to your game.
- **Smooth Cursor Auto-Dodge**: When locked in Ghost Mode, moving your mouse near the TV smoothly fades it to near-invisible so it never blocks HUDs, minimaps, or loot.
- **Modular Site Adapters**: Clean per-site adapters (`src/adapters/`) auto-strip navbars, sidebars, and comments on watch pages while letting you browse normally on home/search pages.
- **In-Game Global Hotkeys & Local Player**: Control playback, opacity, danmaku, and boss-key hide without leaving your game — or drag-and-drop local `.mp4` / `.webm` / `.mkv` files.

## One-Click Send from Browser

Send whatever you are watching straight to GhostTV (syncing current playback timestamp and optionally locking Ghost Click-Through automatically) in 3 zero-friction ways:

1. **Built-in Edge / Chrome Companion Extension** (no zip download needed — embedded right inside GhostTV installer & portable `.exe`):
   - Click **"一键安装 Edge 插件"** or **"安装 Chrome 插件"** on the home screen or inside **Settings** to auto-extract the extension to `%LOCALAPPDATA%\GhostTV\browser-extension\`, copy the folder path to your clipboard, and open `edge://extensions` / `chrome://extensions` (enable **Developer mode** → **Load unpacked** → `Ctrl+V` + Enter).
   - Injects a subtle `👻 摸鱼` floating pill on **Bilibili / YouTube / Twitch** watch pages (Shadow DOM isolated, SPA-aware) plus a dark-glass toolbar popup and right-click menu (**"用 GhostTV 悬浮播放"**).
   - **Popup-Free Local Loopback Direct Connect & Safe Session Sync**: When GhostTV is running, the extension uses official `chrome.cookies` permissions strictly for the active video site domain (`.bilibili.com`, `.youtube.com`, or `.twitch.tv` — never `.google.com`, never reading or decrypting browser SQLite cookie DBs on disk) and sends a write-only handoff request to `http://127.0.0.1:17892/handoff` (strictly extension-`Origin` gated) to inject cookies via WebView2's native `ICoreWebView2CookieManager` and resume playback in milliseconds without triggering Edge's protocol dialog. If GhostTV is not running yet, it falls back to `ghosttv://` cold start and polls `/health` to sync your login session once ready.
2. **Zero-Install Bookmarklet**: Open GhostTV's **Settings** drawer to copy or drag the one-line `javascript:` bookmarklet to your bookmarks bar — works on any browser with no extension required.
3. **Clipboard Hotkey (`Alt + Shift + V`)**: Copy any Bilibili, YouTube, Twitch, or video URL and press `Alt + Shift + V` anywhere (even in-game) to play it immediately in GhostTV.

> **Boss Key Auto-Pause/Resume**: Pressing `Alt + Shift + H` hides GhostTV and automatically pauses playback so audio never leaks; press it again to show and resume right where you left off.

## Default Global Hotkeys

| Action | Default Shortcut |
| --- | --- |
| Toggle Ghost Click-Through Lock | `Alt + Shift + G` |
| Boss Key (Instant Hide & Auto-Pause / Show & Resume) | `Alt + Shift + H` |
| Play Video Link from Clipboard | `Alt + Shift + V` |
| Play / Pause | `Alt + Shift + P` |
| Seek Backward / Forward (±10s) | `Alt + Shift + Left` / `Right` |
| Opacity Up / Down (±10%) | `Alt + Shift + Up` / `Down` |
| Toggle Pure TV Mode | `Alt + Shift + T` |
| Toggle Bilibili Danmaku | `Alt + Shift + D` |
| Mute / Unmute | `Alt + Shift + M` |

## Architecture

```text
ghost-tv/
├── src/
│   ├── adapters/        # Modular site adapters (bilibili, youtube, twitch, generic) + runtime bridge
│   ├── chrome/          # 40px top control bar & Settings/Hotkeys drawer (local IPC only)
│   ├── player/          # Home quick-launcher & edge-to-edge local video player
│   └── shared/          # Typed Tauri IPC helpers & shared dark-glass HUD theme
├── src-tauri/
│   ├── crates/ghost-core/  # Pure platform-independent domain logic (config, layout, snap, dodge)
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
- `chrome`: Local app assets only (`index.html`), allowed to invoke GhostTV Tauri commands.
- `stage`: Loads video sites (`bilibili.com`, `youtube.com`, `twitch.tv`) or local `player.html`. Remote video origins **never** receive Tauri IPC privileges; GhostTV controls them strictly one-way via the injected bridge script.
- On Windows, both Webviews share a **single WebView2 environment** (one Browser/GPU/Network process tree with conservative cache/V8 limits while keeping separate renderer processes for security isolation). The 40px `chrome` bar runs at low memory target level, and hidden renderers are suspended (`TrySuspend`) during click-through lock and boss-key hide, then resumed (`Resume`) automatically on unlock/show.
- The browser companion handoff server binds strictly to loopback (`127.0.0.1:17892`), accepts only `chrome-extension://` / `extension://` origins, validates every cookie against the target video site's domain whitelist in `ghost-core`, never prints or persists cookie values to logs/`config.json`/`ghosttv://` URIs, and exposes zero read endpoints.

## Development

### Prerequisites
- Node.js 22+ and `pnpm`
- Rust toolchain (`rustup` / `cargo`)
- **Windows native**: Visual Studio C++ Build Tools + WebView2 Runtime (pre-installed on Windows 10/11)
- **Linux / WSL2 cross-compile to Windows**: `sudo apt install lld llvm clang nsis`, `rustup target add x86_64-pc-windows-msvc`, `cargo install --locked cargo-xwin`

### Commands

```bash
pnpm install
pnpm build:bridge     # Compile site adapters into stage-bridge.js
pnpm test             # Run TypeScript adapter tests
cargo test --manifest-path src-tauri/crates/ghost-core/Cargo.toml
pnpm tauri dev        # Run desktop app natively (Windows)
pnpm build:win        # Cross-compile Windows NSIS installer from Linux/WSL2
```

## Contributing a Site Adapter

Adding a new streaming site (Douyu, Huya, Kick, Jellyfin, Plex, etc.) takes one self-contained TypeScript file + a unit test. See [CONTRIBUTING.md](./CONTRIBUTING.md) for the step-by-step guide.

## License

[MIT + NO CLAUDE License (MITNC-1.0)](./LICENSE) © GhostTV Contributors
