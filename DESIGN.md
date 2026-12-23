# GhostTV — Initial Project Blueprint

## Vision & Goal
**GhostTV** is an open-source, borderless, click-through floating mini-TV designed for gamers who watch videos (Bilibili, YouTube, Twitch, local files) while playing games.

- **Open-Source Goal**: Build a polished, actively maintained project with real user traction and a contributor-friendly architecture (targeting **OpenAI Codex for Open Source**).
- **Key Positioning**:
  - **100% Anti-Cheat Safe**: Pure OS-level topmost overlay — zero DLL injection, zero DirectX/Vulkan hooking (works with Borderless Windowed games).
  - **Real Native Playback (Not Broken `<iframe>`)**: Uses full embedded webview so users keep login state, HD playback, and native Bilibili danmaku.
  - **Modular Site Adapters**: Clean per-site adapters (`adapters/bilibili`, `adapters/youtube`, `adapters/twitch`, etc.) that hide page chrome into pure edge-to-edge TV mode — making external GitHub PRs super easy to contribute.

## v0.1 MVP Scope
1. **Pure TV Mode**: Paste URL or quick-switch Bilibili / YouTube / Twitch / local video; auto-strips navbars, sidebars, and comments while keeping video + native danmaku.
2. **Gaming Overlay Mechanics**:
   - Always-on-top & No-Activate (does not steal keyboard/mouse focus from the game).
   - One-key **Click-Through Lock** (mouse clicks pass straight to the game).
   - **Cursor Auto-Dodge**: Automatically fades to near-invisible when cursor hovers over the overlay in click-through mode.
3. **In-Game Global Hotkeys** (no Alt-Tab needed):
   - Toggle Play/Pause
   - Seek backward / forward (±10s)
   - Opacity up / down
   - Toggle Click-Through Lock
   - Boss Key (instant hide / show)
4. **Quality of Life**: Edge/corner snapping, remembered window position/size/opacity, system tray menu.

## v0.2+ Roadmap Ideas
- Community site adapter plugin system (Douyu, Huya, Kick, Jellyfin, Plex, etc.)
- Active-game detection (auto-enable ghost click-through mode when a configured game is focused)
- Multiple saved corner presets (e.g., avoid minimap vs. idle farming corner)
- Automated GitHub Actions releases (Windows `.exe`/`.msi`, macOS `.dmg`, Linux `.AppImage`)

## Tech Stack Choice (To Confirm on Kickoff)
Environment check on this machine:
- **WSL2**: Node `v22.19.0`, `pnpm 11.1.3`, `bun`, `git` (no Rust installed)
- **Windows**: `node.exe` / `npm`, `winget`, Visual Studio Installer present (no Rust installed yet)

Two strong options:
1. **Electron + TypeScript + React + Vite** *(fastest to run natively on Windows right now)*
   - Zero extra C++/Rust toolchain setup needed on Windows.
   - Built-in `setIgnoreMouseEvents(true, { forward: true })`, `focusable: false`, `globalShortcut`, `screen.getCursorScreenPoint()`, and `WebContentsView` for clean site-adapter CSS/JS injection.
   - 100% TypeScript codebase lowers contribution friction for GitHub PRs.
2. **Tauri v2 (Rust + React/TypeScript)** *(smallest ~10MB installer, native Win32 control)*
   - Uses Windows WebView2 + `windows-rs` for native Win32 overlay flags and ultra-tiny bundle size.
   - Requires installing `rustup` + MSVC C++ Build Tools workload on Windows first.
