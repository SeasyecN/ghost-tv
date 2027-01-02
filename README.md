# GhostTV

**English** | [简体中文](./README.zh-CN.md)

> **Borderless, zero-injection, click-through floating mini-TV for gamers.**  
> Watch Bilibili (with native danmaku), YouTube, Twitch, Douyu, Huya, Douyin Web, Kick, Plex, self-hosted Jellyfin, or local videos while gaming — without Alt-Tabbing or risking anti-cheat flags.

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-38bdf8.svg)](./LICENSE)
[![Built with Tauri v2](https://img.shields.io/badge/Tauri-v2-a855f7.svg)](https://v2.tauri.app/)
[![Latest Release](https://img.shields.io/github/v/release/SeasyecN/ghost-tv?color=10b981)](https://github.com/SeasyecN/ghost-tv/releases/latest)

---

## Download

Get the latest Windows build directly from **[GitHub Releases (Latest)](https://github.com/SeasyecN/ghost-tv/releases/latest)** (uses the WebView2 Runtime pre-installed on Windows 10/11):

| Asset | Approx. Size | Description |
| --- | --- | --- |
| `GhostTV_*_x64-setup.exe` | ~1.6 MB | **Windows Installer (Recommended)** — installs Start Menu shortcut, registers `ghosttv://`, and bundles the browser extension inside the binary. |
| `GhostTV_*_x64_portable.exe` | ~4.2 MB | **Portable `.exe`** — single-file zero-install binary; auto-registers `ghosttv://` and includes the built-in browser extension installer. |
| `GhostTV_*_browser-extension.zip` | ~39 KB | **Edge / Chrome Companion Extension** (optional standalone zip) — already built into both executables ([install & upgrade guide](./extensions/browser-companion/README.md)). |

> **Checksum verification**: Every release includes `SHA256SUMS.txt`.

---

## 30-Second Quick Start

A bilingual **Quick Guide** is also built right into GhostTV (click **Quick Guide** on the home screen or `?` in the top bar):

1. **Set your game to Borderless Windowed**: GhostTV is strictly zero-injection (anti-cheat safe) with a built-in topmost Z-order guard. Exclusive fullscreen bypasses Windows DWM composition, so switch your game to **Borderless Windowed** (if your game or launcher runs as Administrator, either disable admin launch for the game or run GhostTV as Administrator as well).
2. **Play & unlock HD quality (sign-in)**:
   - **Recommended (auto-sync)**: Click **Install Edge Extension** or **Chrome Extension** on the home screen or in Settings, then click `👻 摸鱼` or the extension popup on any stream/video to connect without browser prompts and securely sync login cookies for **Bilibili, YouTube, Twitch, Huya, and Douyu**.
   - **Manual sign-in (no extension)**: If a live stream defaults to SD quality, toggle off **Pure TV Mode** (TV icon in the top bar) once to sign in directly — your WebView2 session persists automatically.
3. **Mouse Controls & One-Handed Hotkey Presets**: Drag the top-left `GhostTV` badge to move (auto-snaps to screen edges). Use top-bar Play/Mute/Favorite/Pure/Guide (`?`) buttons, or open **Control Center** for the full **Quick Mouse Controls** grid (including Next Corner and `-10% / +10%` opacity steppers) and one-click **Numpad** / **F-Keys** hotkey presets.
4. **Ghost Click-Through & Easy Unlock**: Click **Ghost** in the top bar to collapse chrome and pass clicks straight to your game; press your unlock shortcut (default `Ctrl + Alt + Shift + G`) or **right-click the system tray icon** anytime to unlock.

---

## Key Features

- **100% Anti-Cheat Safe (Zero Injection) & Topmost Z-Order Guard**: Pure standard Win32 window APIs (`WS_EX_LAYERED`, `WS_EX_TRANSPARENT`, `WS_EX_NOACTIVATE`, `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE)`). Zero DLL injection, zero DirectX/Vulkan hooking, zero game memory reads, and zero cross-process `GWLP_HWNDPARENT` reparenting. A built-in zero-injection Z-order guard automatically reasserts topmost without stealing focus when a borderless game (such as a newly spawned League of Legends match window) raises itself, while skipping context/tray menus, taskbars, and IME windows and backing off cleanly against exclusive-fullscreen or elevated windows.
- **Native Playback & Native Danmaku**: Runs an isolated system WebView2 with persistent cookies — preserving HD playback and real Bilibili/Douyu/Huya danmaku (no broken `<iframe>`).
- **One-Key Ghost Click-Through & FPS/3D Cursor Auto-Dodge**: Collapses the control bar to `0px` and fades out smoothly whenever your mouse nears the window. Automatically pauses dodge in FPS/3D games with a hidden or center-confined cursor; unlocking reveals the cursor and re-locking restores focus straight back to your game without Alt-Tabbing.
- **9 Modular Site Adapters**: Built-in adapters for **Bilibili, YouTube, Twitch, Douyu, Huya, Douyin Web, Kick, Plex, and self-hosted Jellyfin** plus a Generic fallback ([src/adapters/](./src/adapters/)) keep watch pages edge-to-edge (preserving native player quality/danmaku bars) while leaving home/search pages intact.
- **In-App Quick Guide, Mouse Remote Controls, 16:9 Size Presets, Sleep Timer & One-Handed Presets**: Built-in 4-step guide on both the home screen and top bar, balanced 12-button mouse quick-control grid in Control Center (playback, volume ±10%, web/local speed 0.75x–2x, 1x reset, corner cycling, opacity steppers, 4 smart-anchored 16:9 size presets, and a **zero-polling Sleep Timer** with `15–90m` presets and Pause & Hide / Pause Only / Quit actions), and 15-key one-click **Safe Default / Numpad / F-Keys** hotkey presets alongside single-key recording (`F1–F24`, Numpad/`NumpadEnter`, media keys) and per-key conflict highlighting. **System tray submenus (Playback / 16:9 Size / Opacity / Sleep Timer)** let you control playback, window size, opacity, and timers even while click-through is locked.
- **Watch History, Favorites (Search + Custom Rename), Local Playlist Queue & Subtitles**: Shared Library panel across Home and Control Center (star toggle, pinning, deduplication of tracking query params, automatic page title capture, instant search by title/URL/site, and custom favorite renaming protected against title overwrites) plus multi-file drag-and-drop local `.mp4` / `.webm` / `.mkv` / `.mov` **natural-sorted playlists** (auto-advance, per-file resume, speed cycling) and zero-dependency `.srt` / `.vtt` external subtitle loading.
- **System-Adaptive Dark/Light Themes & Zero-Overhead GPU Motion**: Supports **System / Obsidian Dark / Daylight Light** dual-polarity semantic themes (automatically following Windows `prefers-color-scheme`, including the browser extension popup), 3-orb ambient aurora + diagonal sheen (expanded drawer & home only), site-adaptive top-bar hairline, cyan-violet gradient-filled sliders, zero-re-render cursor spotlight cards, segmented pill controls, frosted drag-and-drop curtain, and `prefers-reduced-motion` fallback. All animations touch only `transform` / `opacity` — collapsed top bar runs **0 active animations**.
- **Search Engine Switcher, Hover Trigger Margin, JSON Config Backup & Multi-Monitor / Updater**: Switch default omnibox search (**Bilibili / YouTube / Twitch**) or use inline `b:` / `yt:` / `tw:` prefixes; tune cursor-dodge trigger margin (`0–64 px`); export/import **versioned JSON config & library backups** (Merge or Replace mode, strictly excluding pairing tokens and cookies); plus one-click display switcher, per-user Windows startup (`HKCU\...\Run`), opt-in remember click-through lock, live `中文 / English` switching, and opt-in zero-dependency WinHTTP update checking.

---

## One-Click Send from Browser

Send whatever you are watching straight to GhostTV (with current timestamp sync) in 3 zero-friction ways:

1. **Built-in Edge / Chrome Companion Extension (Recommended, no zip needed)**:
   - Click **Install Edge Extension** or **Chrome Extension** on GhostTV's home screen or in Control Center to extract the bundled extension and local `pairing.json` to `%LOCALAPPDATA%\GhostTV\browser-extension\`, copy the folder path, and open `edge://extensions` / `chrome://extensions` (enable **Developer mode** → **Load unpacked** → `Ctrl+V` + Enter; after upgrading GhostTV, re-click install and hit Reload on the extension card).
   - Injects a `closed` Shadow DOM `👻 摸鱼` floating pill on **Bilibili / YouTube / Twitch / Douyu / Huya / Douyin Web / Kick / `app.plex.tv`** watch pages (SPA-aware, no `<all_urls>`; self-hosted Jellyfin/Plex use the toolbar popup or right-click menu via `activeTab`).
   - **Mutually Authenticated Loopback Direct Connect & Whitelisted Session Sync**: Before sending cookies, the extension verifies `http://127.0.0.1:17892/health?nonce=...` via `HMAC-SHA256` challenge-response, then posts `X-GhostTV-Token` + whitelisted site cookies (`.bilibili.com`, `.youtube.com`, `.twitch.tv`, `.huya.com`, or `.douyu.com` — **never `.google.com`, never reading browser SQLite DBs**) straight into WebView2's native `ICoreWebView2CookieManager`. The popup clearly indicates whether the current site supports auto-sync. When GhostTV isn't running yet, it falls back to `ghosttv://` cold start and waits for authenticated confirmation before pausing the source video and syncing cookies.
2. **Zero-Install Bookmarklet**: Copy the one-line `javascript:` bookmarklet from Control Center to your bookmarks bar to send videos from any browser without installing an extension.
3. **Clipboard Global Hotkey (`Ctrl + Alt + Shift + V`)**: Copy any video/stream URL, share text, or BV/av ID and press the shortcut anywhere (even in-game) to play immediately.

> **Boss Key Auto-Pause/Resume**: Hiding GhostTV via the Boss Key automatically pauses playback and suspends idle renderers so audio never leaks, then resumes smoothly when shown again.

---

## Global Hotkeys & One-Handed Presets

Switch between 3 presets with one click inside **Control Center → Global Hotkeys**, or click any action to record a custom key / disable it (conflicts highlight in red):

| Action | Safe Default | Numpad Preset | F-Keys Preset |
| --- | --- | --- | --- |
| Toggle Ghost Click-Through Lock | `Ctrl + Alt + Shift + G` | `Numpad0` | `F8` |
| Boss Key (Hide & Auto-Pause / Show & Resume) | `Ctrl + Alt + Shift + H` | `NumpadDecimal` | `F9` |
| Cycle Window Corner Position | `Ctrl + Alt + Shift + C` | `Numpad7` | `F10` |
| Play Video Link from Clipboard | `Ctrl + Alt + Shift + V` | `Numpad9` | `Ctrl + Alt + V` |
| Play / Pause | `Ctrl + Alt + Shift + P` | `Numpad5` | `MediaPlayPause` |
| Seek Backward / Forward (±10s) | `Ctrl + Alt + Shift + Left` / `Right` | `Numpad4` / `Numpad6` | `Alt + Left` / `Alt + Right` |
| Cycle Playback Speed (0.75x–2x) | `Ctrl + Alt + Shift + S` | `Numpad3` | `Alt + S` |
| Volume Up / Down (±10%) | `Ctrl + Alt + Shift + =` / `-` | `Numpad*` / `Numpad/` | `Alt + =` / `Alt + -` |
| Mute / Unmute | `Ctrl + Alt + Shift + M` | `Numpad1` | `F6` |
| Opacity Up / Down (±10%) | `Ctrl + Alt + Shift + Up` / `Down` | `NumpadAdd` / `NumpadSubtract` | `Alt + Up` / `Alt + Down` |
| Toggle Pure / Browse Mode | `Ctrl + Alt + Shift + T` | `Numpad8` | `F7` |
| Toggle Danmaku (Bilibili/Douyu/Huya) | `Ctrl + Alt + Shift + D` | `Numpad2` | `Alt + D` |

---

## Troubleshooting (FAQ)

- **A game window (e.g., League of Legends) covers GhostTV — how do I fix it?**
  1. Switch the game's display mode to **Borderless Windowed** (Exclusive Fullscreen bypasses Windows DWM composition, so no zero-injection overlay can draw over it).
  2. Check privilege elevation: if your game or launcher (e.g. WeGame) runs as **Administrator**, Windows UIPI prevents a standard-user GhostTV window from stacking above it. Disable admin launch on the game or run GhostTV as Administrator as well.
  3. On Windows 10/11, if Fullscreen Optimizations interfere, toggle **Disable fullscreen optimizations** in the game `.exe`'s Properties → Compatibility tab.
- **Live streams (Huya / Douyu / Bilibili) default to SD quality — how do I get HD?**
  - Install/reload the built-in browser extension and send the stream from your logged-in browser to sync `.bilibili.com` / `.youtube.com` / `.twitch.tv` / `.huya.com` / `.douyu.com` cookies automatically.
  - Or click the top-bar **TV icon** to switch off Pure Mode, sign in once inside GhostTV (WebView2 persists login cookies), and toggle Pure Mode back on.
- **How do I unlock or control GhostTV while click-through is locked?**
  - Right-click the GhostTV icon in the Windows system tray to **play/pause, mute, adjust volume/speed/danmaku, change 16:9 size/opacity, or arm/cancel the Sleep Timer without unlocking**, or press your click-through shortcut (default `Ctrl + Alt + Shift + G`) / toggle unlock from the tray menu.

---

## Architecture

```text
ghost-tv/
├── src/
│   ├── adapters/        # 9 site adapters (bilibili, youtube, twitch, douyu, huya, douyin, kick, plex, jellyfin) + generic, vectors & bridge
│   ├── chrome/          # 40px top bar (adaptive hairline, timer chip, media controls) & Control Center (Quick Controls, Sleep Timer, Guide, Themes, Backup, Library)
│   ├── player/          # Home launcher (inline 30s guide, extra sites, library, drop curtain) & local multi-file playlist / .srt .vtt subtitle player
│   └── shared/          # Typed Tauri IPC, hotkeyPresets, zh-CN/en-US i18n, shared LibraryPanel & dual-polarity system theme tokens
├── src-tauri/
│   ├── crates/ghost-core/  # Pure platform-independent logic (config, backup, sleep_timer, library, layout, dodge, topmost, resource_filter, session, updater)
│   └── src/
│       ├── overlay/     # Win32 layered/transparent/no-activate, 30Hz adaptive dodge, zero-injection topmost guard & WebView2 memory tuning
│       ├── handoff/     # 127.0.0.1:17892 mutually authenticated loopback server & CookieManager injection
│       ├── hotkeys.rs   # Global shortcut registry & dispatcher
│       ├── sleep_timer.rs # Zero-polling Mutex+Condvar sleep timer scheduler
│       ├── tray.rs      # System tray & locked-mode submenus (Playback / 16:9 Size / Opacity / Sleep Timer)
│       ├── updater.rs   # Zero-dependency WinHTTP manual update checker & allowlisted release opener
│       └── lib.rs       # Single Window + dual non-overlapping child Webviews (chrome + stage) & protocol registration
├── extensions/
│   └── browser-companion/ # Edge / Chrome Manifest V3 one-click send extension
└── scripts/
    ├── build-stage-bridge.mjs  # Compiles src/adapters/runtime.ts -> src-tauri/generated/stage-bridge.js
    └── bump-version.mjs        # Verifies & syncs all 8 version files + CHANGELOG.md
```

### Security Isolation & Memory Efficiency
- **Strict Dual-Webview Isolation**: `chrome` loads local `index.html` only (`capabilities/chrome.json`: `local: true`, no `windows` wildcard, no `remote`); `stage` loads external video sites or local `player.html` (`capabilities/stage-local.json` + strict CSP). Remote origins **never** receive Tauri IPC privileges.
- **Shared WebView2 Environment & Game Memory Saver**: Both Webviews share one WebView2 environment (24 MB caches, 160 MB V8 heap with `--optimize-for-size`, disabled BackForwardCache / Prerender2 / telemetry) while keeping separate renderer processes and automatic `TrySuspend` / `Resume`. Default-on Game Memory Saver filters only `IMAGE / XHR / FETCH / PING` trackers and hidden thumbnails on watch pages (zero media-stream overhead, automatic URL rollback on cancelled/failed navigations), safely releases hidden image bitmaps, and softly hints 720P in compact windows.
- **Zero-Leak Loopback Handoff**: Strictly bound to `127.0.0.1:17892`, stores its 256-bit random pairing token in a protected Windows `D:P` DACL file (upgrading pre-existing ACLs on startup), enforces `Host` / extension `Origin` / exact `Content-Type: application/json` (`415` otherwise) / constant-time `X-GhostTV-Token` and per-connection deadlines, exposes zero read endpoints, and never writes cookies to logs, `config.json`, or `ghosttv://` URIs.

---

## Development

### Prerequisites
- Node.js 22+ and `pnpm`
- Rust toolchain (`rustup` / `cargo`)
- **Windows native**: Visual Studio C++ Build Tools + WebView2 Runtime (pre-installed on Windows 10/11)
- **Linux / WSL2 cross-compile to Windows**: `sudo apt install lld llvm clang nsis`, `rustup target add x86_64-pc-windows-msvc`, `cargo install --locked cargo-xwin`

### Commands

```bash
pnpm install
node scripts/bump-version.mjs --check  # Verify all 8 version files & CHANGELOG.md sync
pnpm build:bridge     # Compile site adapters into stage-bridge.js
pnpm lint             # ESLint check
pnpm typecheck        # TypeScript check
pnpm test             # Run TypeScript adapter, vector, preset, i18n & utility tests
cargo test --manifest-path src-tauri/crates/ghost-core/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
pnpm tauri dev        # Run desktop app natively (Windows)
pnpm build:win        # Cross-compile Windows NSIS installer from Linux/WSL2
```

## Contributing

Adding or refining a streaming site adapter (e.g. Vimeo, Niconico, Emby) takes one self-contained TypeScript file + shared watch-page vectors. See [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines and [CHANGELOG.md](./CHANGELOG.md) for full release notes.

## License

[MIT + NO CLAUDE License (MITNC-1.0)](./LICENSE) © GhostTV Contributors
