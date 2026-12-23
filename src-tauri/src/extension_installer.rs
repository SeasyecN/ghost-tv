//! Embedded browser companion extension extractor & one-click browser installer.
//!
//! Uses `include_bytes!` directly against `extensions/browser-companion/` so both the NSIS
//! installer and the single-file portable executable ship the exact same extension source
//! with zero manual copies or zip downloads.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

/// Extension point for a future Microsoft Edge Add-ons Store listing.
///
/// Once published, set this to `Some("<store-extension-id>")` so clicking "一键安装 Edge 插件"
/// can open the official store listing directly (or register
/// `HKCU\Software\Microsoft\Edge\Extensions\<id>` to trigger Edge's native enable prompt).
pub const EDGE_ADDONS_STORE_ID: Option<&str> = None;

const EMBEDDED_EXTENSION_FILES: &[(&str, &[u8])] = &[
    (
        "manifest.json",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/manifest.json"
        )),
    ),
    (
        "background.js",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/background.js"
        )),
    ),
    (
        "content.js",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/content.js"
        )),
    ),
    (
        "popup.html",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/popup.html"
        )),
    ),
    (
        "popup.js",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/popup.js"
        )),
    ),
    (
        "README.md",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/README.md"
        )),
    ),
    (
        "icons/icon-32.png",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/icons/icon-32.png"
        )),
    ),
    (
        "icons/icon-64.png",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/icons/icon-64.png"
        )),
    ),
    (
        "icons/icon-128.png",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/icons/icon-128.png"
        )),
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowserTarget {
    Edge,
    Chrome,
    OpenFolder,
}

impl BrowserTarget {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "edge" => Some(Self::Edge),
            "chrome" => Some(Self::Chrome),
            "open_folder" => Some(Self::OpenFolder),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Edge => "edge",
            Self::Chrome => "chrome",
            Self::OpenFolder => "open_folder",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionInstallResult {
    pub dir: String,
    pub browser: String,
    pub launched: bool,
    pub clipboard_copied: bool,
    pub message: String,
}

pub fn install_browser_extension_impl(
    app: &AppHandle,
    browser: &str,
) -> Result<ExtensionInstallResult, String> {
    let target = BrowserTarget::parse(browser)
        .ok_or_else(|| "不支持的浏览器选项，请选择 Edge、Chrome 或打开插件目录。".to_string())?;

    let install_dir = resolve_extension_dir(app);
    extract_embedded_extension(&install_dir)
        .map_err(|_| "释放内置浏览器扩展文件失败，请检查本地应用目录权限后重试。".to_string())?;

    let display_dir = clean_display_path(&install_dir);
    let clipboard_copied = app.clipboard().write_text(display_dir.clone()).is_ok();

    let (launched, message) = match target {
        BrowserTarget::Edge => {
            let ext_url = edge_target_url();
            if launch_browser("edge", &ext_url) {
                let msg = if EDGE_ADDONS_STORE_ID.is_some() {
                    "已打开 Microsoft Edge 扩展商店页面，点击「获取」即可完成安装。".to_string()
                } else if clipboard_copied {
                    "已复制扩展目录并打开 Edge 扩展页：打开「开发人员模式」→「加载解压缩的扩展」→ Ctrl+V 回车。".to_string()
                } else {
                    "已释放扩展并打开 Edge 扩展页：打开「开发人员模式」→「加载解压缩的扩展」并选择 GhostTV 插件目录。".to_string()
                };
                (true, msg)
            } else {
                let _ = open_directory(&install_dir);
                (
                    false,
                    if clipboard_copied {
                        "未检测到 Microsoft Edge，已自动打开插件目录并复制路径，请在浏览器扩展页加载。".to_string()
                    } else {
                        "未检测到 Microsoft Edge，已自动打开插件目录，请在浏览器扩展页手动加载。".to_string()
                    },
                )
            }
        }
        BrowserTarget::Chrome => {
            if launch_browser("chrome", "chrome://extensions") {
                let msg = if clipboard_copied {
                    "已复制扩展目录并打开 Chrome 扩展页：打开「开发者模式」→「加载已解压的扩展程序」→ Ctrl+V 回车。".to_string()
                } else {
                    "已释放扩展并打开 Chrome 扩展页：打开「开发者模式」→「加载已解压的扩展程序」并选择 GhostTV 插件目录。".to_string()
                };
                (true, msg)
            } else {
                let _ = open_directory(&install_dir);
                (
                    false,
                    if clipboard_copied {
                        "未检测到 Google Chrome，已自动打开插件目录并复制路径，请在浏览器扩展页加载。".to_string()
                    } else {
                        "未检测到 Google Chrome，已自动打开插件目录，请在浏览器扩展页手动加载。".to_string()
                    },
                )
            }
        }
        BrowserTarget::OpenFolder => {
            let opened = open_directory(&install_dir);
            let msg = match (opened, clipboard_copied) {
                (true, true) => "已打开插件目录并复制路径，可直接粘贴加载。".to_string(),
                (true, false) => "已打开插件目录。".to_string(),
                (false, true) => "已复制插件目录路径，请手动在文件管理器中打开。".to_string(),
                (false, false) => "插件文件已更新到固定目录。".to_string(),
            };
            (opened, msg)
        }
    };

    Ok(ExtensionInstallResult {
        dir: display_dir,
        browser: target.as_str().to_string(),
        launched,
        clipboard_copied,
        message,
    })
}

fn edge_target_url() -> String {
    match EDGE_ADDONS_STORE_ID {
        Some(store_id) => format_edge_store_url(store_id),
        None => "edge://extensions".to_string(),
    }
}

fn format_edge_store_url(store_id: &str) -> String {
    format!("https://microsoftedge.microsoft.com/addons/detail/{store_id}")
}

fn resolve_extension_dir(app: &AppHandle) -> PathBuf {
    #[cfg(windows)]
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        if !local_app_data.is_empty() {
            return PathBuf::from(local_app_data)
                .join("GhostTV")
                .join("browser-extension");
        }
    }

    app.path()
        .app_local_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("ghost-tv"))
        .join("browser-extension")
}

fn extract_embedded_extension(target_dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(target_dir)?;
    for (rel_path, contents) in EMBEDDED_EXTENSION_FILES {
        let dest = target_dir.join(rel_path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, contents)?;
    }
    Ok(())
}

fn clean_display_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string()
}

fn launch_browser(browser: &str, url: &str) -> bool {
    #[cfg(windows)]
    {
        use std::process::Command;

        let (exe_name, candidates) = match browser {
            "edge" => (
                "msedge.exe",
                [
                    std::env::var_os("ProgramFiles(x86)")
                        .map(|p| PathBuf::from(p).join(r"Microsoft\Edge\Application\msedge.exe")),
                    std::env::var_os("ProgramFiles")
                        .map(|p| PathBuf::from(p).join(r"Microsoft\Edge\Application\msedge.exe")),
                    std::env::var_os("LOCALAPPDATA")
                        .map(|p| PathBuf::from(p).join(r"Microsoft\Edge\Application\msedge.exe")),
                ],
            ),
            "chrome" => (
                "chrome.exe",
                [
                    std::env::var_os("ProgramFiles")
                        .map(|p| PathBuf::from(p).join(r"Google\Chrome\Application\chrome.exe")),
                    std::env::var_os("ProgramFiles(x86)")
                        .map(|p| PathBuf::from(p).join(r"Google\Chrome\Application\chrome.exe")),
                    std::env::var_os("LOCALAPPDATA")
                        .map(|p| PathBuf::from(p).join(r"Google\Chrome\Application\chrome.exe")),
                ],
            ),
            _ => return false,
        };

        for path in candidates.into_iter().flatten() {
            if path.is_file() && Command::new(path).arg(url).spawn().is_ok() {
                return true;
            }
        }
        Command::new(exe_name).arg(url).spawn().is_ok()
    }

    #[cfg(not(windows))]
    {
        let _ = (browser, url);
        false
    }
}

fn open_directory(dir: &Path) -> bool {
    use std::process::Command;

    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(clean_display_path(dir))
            .spawn()
            .is_ok()
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(dir).spawn().is_ok()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(dir).spawn().is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_targets_and_formats_store_url() {
        assert_eq!(BrowserTarget::parse("edge"), Some(BrowserTarget::Edge));
        assert_eq!(BrowserTarget::parse(" Chrome "), Some(BrowserTarget::Chrome));
        assert_eq!(
            BrowserTarget::parse("OPEN_FOLDER"),
            Some(BrowserTarget::OpenFolder)
        );
        assert_eq!(BrowserTarget::parse("firefox"), None);
        assert_eq!(
            format_edge_store_url("abc123"),
            "https://microsoftedge.microsoft.com/addons/detail/abc123"
        );
        assert_eq!(edge_target_url(), "edge://extensions");
        assert_eq!(EMBEDDED_EXTENSION_FILES.len(), 9);
    }
}
