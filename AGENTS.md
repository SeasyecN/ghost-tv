# AGENTS.md

## 1. 项目定位与核心目录
- **一句话定位**：GhostTV 是一款面向游戏玩家的无边框、零注入、鼠标穿透悬浮小电视，支持边打游戏边刷 B站/YouTube/Twitch 及本地视频。
- **协作模式声明**：本仓库为个人项目，采用 `solo-dev-workflow` 轻量单仓直出模式（不强制 worktree/MR/ADR，但须遵守先对齐、真验证、不擅自提交、零密钥泄露红线）。
- **核心目录**：
  - `src/`：React + TypeScript 控制条 HUD、设置面板、本地播放器与类型定义
  - `src/adapters/`：模块化站点适配器定义与纯视频模式注入脚本（Bilibili / YouTube / Twitch / Generic）
  - `src-tauri/`：Tauri v2 Rust 核心（多 Webview 布局、Win32 穿透/无焦点/光标躲避引擎、全局热键、托盘与持久化配置）
  - `TODO.md`：v0.1+ 里程碑与进度清单

## 2. 技术栈与包管理器
- **技术栈**：Tauri v2 (Rust) + React 19 + TypeScript + Vite
- **包管理器**：前端统一用 `pnpm`，Rust 统一用 `cargo`（勿混用 npm/yarn）
- **本地运行端口**：Vite 开发服务器 `:1420`

## 3. 常用命令
- **启动开发**：`pnpm tauri dev`（仅前端调试：`pnpm dev`）
- **代码检查 (Lint)**：`pnpm lint` && `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets`
- **类型检查 (Typecheck)**：`pnpm typecheck`
- **自动化测试 (Test)**：`pnpm test` && `cargo test --manifest-path src-tauri/Cargo.toml`
- **生产构建 (Build)**：`pnpm build` && `pnpm tauri build`（WSL 交叉编译 Windows：`pnpm build:win`）
- **契约 / 类型生成**：`pnpm build:bridge`（将 `src/adapters/` 打包为 `src-tauri/generated/stage-bridge.js`，禁止手改生成产物）
- **数据库迁移**：无（本地 JSON 配置文件存储于应用配置目录）

## 4. 项目专属禁止项
1. **严格零注入防作弊底线**：禁止任何 DLL 注入、DirectX/Vulkan Hook 或读取游戏进程内存，悬浮与躲避仅允许使用标准 OS 窗口 API。
2. **远端 Webview 权限隔离**：禁止在 Tauri capabilities 中向 `stage` 远端视频站点开放特权 IPC（`remote.urls`），视频站点控制仅允许 Rust 单向 `eval`。
3. **站点适配器保持独立模块化**：新增或修改视频站点适配必须在 `src/adapters/` 按独立模块维护并附带 URL 匹配单元测试，禁止把站点选择器硬编码进主窗口或 Rust 控制器。
4. **用户可见文案规范**：UI 提示与报错禁止直接暴露 Rust Panic、Win32 HRESULT、内部状态枚举或文件路径堆栈。

## 5. 可选补充
- **高风险改动范围**：`src-tauri/src/overlay/`（Win32 `unsafe` 窗口样式/透明度/光标躲避）、`src-tauri/src/hotkeys.rs`（全局热键注册与冲突处理）、`src-tauri/capabilities/`（权限边界）——改动后建议额外做只读审查。
