# GhostTV Roadmap & Progress

## v0.1 MVP
- [x] Initialize Tauri v2 + React + TypeScript repository & `AGENTS.md`
- [x] Modular site adapters (`bilibili`, `youtube`, `twitch`, `generic`) with Pure TV Mode + native danmaku preservation + Shadow DOM OSD toast
- [x] Single-window dual-webview (`chrome` + `stage`) layout with collapse-to-zero bar in Ghost Click-Through Mode
- [x] Windows native overlay engine (`WS_EX_TOPMOST`, `WS_EX_NOACTIVATE`, `WS_EX_LAYERED`, `WS_EX_TRANSPARENT`)
- [x] Smooth Cursor Auto-Dodge opacity fading (`GetCursorPos` polling, zero injection / anti-cheat safe)
- [x] Global in-game hotkeys (play/pause, seek ±10s, opacity ±10%, click-through lock, pure TV toggle, danmaku, mute, boss key)
- [x] Edge/corner magnetic snapping (debounced), persisted window geometry/opacity/settings, system tray menu
- [x] Built-in Local Video Player (drag-and-drop / file picker for `.mp4`/`.webm`/`.mkv`)
- [x] Automated unit tests (TS adapters + Rust `ghost-core`) & GitHub Actions Windows CI/Release workflow
- [x] Windows `windows-latest` CI clippy & NSIS installer build verified
- [ ] Run live Windows desktop smoke test on built `ghost-tv.exe`

## v0.2.0 — One-Click Send (Issue #1)
- [x] Custom `ghosttv://play?url=...&t=...&ghost=1|0` deep-link protocol handler & single-instance forwarding (auto-registered in Windows HKCU on launch)
- [x] Automatic timestamp seek (`&t=`) & optional click-through auto-lock (`&ghost=1`)
- [x] Global clipboard play hotkey (`Alt + Shift + V`) for instant playback of copied video URLs
- [x] Boss Key (`Alt + Shift + H`) auto-pause on hide & auto-resume on show
- [x] Zero-install browser Bookmarklet copy/drag helper in Settings drawer
- [x] Edge / Chrome Manifest V3 Companion Extension (`extensions/browser-companion/`): Shadow DOM `👻 摸鱼` watch-page pill, dark-glass popup with auto-pause toggle, and right-click context menu
- [x] Release workflow packaging (`GhostTV_<tag>_browser-extension.zip` + `SHA256SUMS.txt`) and updated README download & one-click docs
- [ ] Run live Windows verification of `ghosttv://` deep-link, browser companion extension, and `Alt + Shift + V` clipboard play

## v0.2+ Backlog
- [ ] More community site adapters (`douyu`, `huya`, `kick`, `jellyfin`, `plex`)
- [ ] Active-game detection (auto-lock Ghost Mode when configured game process has focus)
- [ ] Multiple saved corner/size presets (e.g., Top-Right Minimap Dodge / Bottom-Left Idle Farm)
- [ ] In-app custom hotkey recorder UI
- [ ] macOS & Linux native overlay refinements
