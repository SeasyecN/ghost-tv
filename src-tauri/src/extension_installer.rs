//! Embedded browser companion extension extractor & one-click browser installer.
//!
//! Uses `include_bytes!` directly against `extensions/browser-companion/` so both the NSIS
//! installer and the single-file portable executable ship the exact same extension source
//! with zero manual copies or zip downloads.
//!
//! Security hardening:
//! - Never launches bare executable names (`explorer.exe`, `msedge.exe`, `chrome.exe`) to avoid
//!   Windows executable search-path hijacking next to portable binaries.
//! - Resolves `%SystemRoot%\explorer.exe` via `GetWindowsDirectoryW` and resolves browsers strictly
//!   from trusted install directories or validated `App Paths` registry entries.
//! - Writes the local per-machine `pairing.json` into the extracted directory (never into the
//!   repository or public release zip) so built-in one-click installs pair seamlessly.

use crate::handoff::write_extension_pairing_file;
use ghost_core::config::Locale;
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
        "lib/pairing.js",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/lib/pairing.js"
        )),
    ),
    (
        "lib/handoff.js",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extensions/browser-companion/lib/handoff.js"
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
    pairing_token: &str,
    locale: Locale,
) -> Result<ExtensionInstallResult, String> {
    let pick = |zh: &'static str, en: &'static str| {
        if locale == Locale::EnUs {
            en
        } else {
            zh
        }
    };
    let target = BrowserTarget::parse(browser).ok_or_else(|| {
        pick(
            "不支持的浏览器选项，请选择 Edge、Chrome 或打开插件目录。",
            "Unsupported browser target. Choose Edge, Chrome, or Open Folder.",
        )
        .to_string()
    })?;

    let install_dir = resolve_extension_dir(app);
    extract_embedded_extension(&install_dir).map_err(|_| {
        pick(
            "释放内置浏览器扩展文件失败，请检查本地应用目录权限后重试。",
            "Failed to extract bundled extension files. Check directory permissions.",
        )
        .to_string()
    })?;
    write_extension_pairing_file(&install_dir, pairing_token).map_err(|_| {
        pick(
            "写入本地扩展配对配置失败，请检查本地应用目录权限后重试。",
            "Failed to write local pairing configuration. Check directory permissions.",
        )
        .to_string()
    })?;

    let display_dir = clean_display_path(&install_dir);
    let clipboard_copied = app.clipboard().write_text(display_dir.clone()).is_ok();

    let (launched, message) = match target {
        BrowserTarget::Edge => {
            let ext_url = edge_target_url();
            if launch_browser("edge", &ext_url) {
                let msg = if EDGE_ADDONS_STORE_ID.is_some() {
                    pick(
                        "已打开 Microsoft Edge 扩展商店页面，点击「获取」即可完成安装。",
                        "Opened the Microsoft Edge Add-ons listing. Click Get to install.",
                    )
                    .to_string()
                } else if clipboard_copied {
                    pick(
                        "已写入本地配对凭证并打开 Edge 扩展页：打开「开发人员模式」→「加载解压缩的扩展」→ Ctrl+V 回车。",
                        "Pairing saved & Edge extensions opened: enable Developer mode → Load unpacked → Ctrl+V + Enter.",
                    )
                    .to_string()
                } else {
                    pick(
                        "已释放扩展并写入配对凭证：请在 Edge 扩展页打开「开发人员模式」→「加载解压缩的扩展」选择 GhostTV 插件目录。",
                        "Extension extracted & pairing saved: enable Developer mode → Load unpacked in Edge and select the GhostTV folder.",
                    )
                    .to_string()
                };
                (true, msg)
            } else {
                let _ = open_directory(&install_dir);
                (
                    false,
                    if clipboard_copied {
                        pick(
                            "未检测到 Microsoft Edge，已自动打开插件目录并复制路径，请在浏览器扩展页加载。",
                            "Microsoft Edge not found. Opened the extension folder and copied its path.",
                        )
                        .to_string()
                    } else {
                        pick(
                            "未检测到 Microsoft Edge，已自动打开插件目录，请在浏览器扩展页手动加载。",
                            "Microsoft Edge not found. Opened the extension folder for manual loading.",
                        )
                        .to_string()
                    },
                )
            }
        }
        BrowserTarget::Chrome => {
            if launch_browser("chrome", "chrome://extensions") {
                let msg = if clipboard_copied {
                    pick(
                        "已写入本地配对凭证并打开 Chrome 扩展页：打开「开发者模式」→「加载已解压的扩展程序」→ Ctrl+V 回车。",
                        "Pairing saved & Chrome extensions opened: enable Developer mode → Load unpacked → Ctrl+V + Enter.",
                    )
                    .to_string()
                } else {
                    pick(
                        "已释放扩展并写入配对凭证：请在 Chrome 扩展页打开「开发者模式」→「加载已解压的扩展程序」选择 GhostTV 插件目录。",
                        "Extension extracted & pairing saved: enable Developer mode → Load unpacked in Chrome and select the GhostTV folder.",
                    )
                    .to_string()
                };
                (true, msg)
            } else {
                let _ = open_directory(&install_dir);
                (
                    false,
                    if clipboard_copied {
                        pick(
                            "未检测到 Google Chrome，已自动打开插件目录并复制路径，请在浏览器扩展页加载。",
                            "Google Chrome not found. Opened the extension folder and copied its path.",
                        )
                        .to_string()
                    } else {
                        pick(
                            "未检测到 Google Chrome，已自动打开插件目录，请在浏览器扩展页手动加载。",
                            "Google Chrome not found. Opened the extension folder for manual loading.",
                        )
                        .to_string()
                    },
                )
            }
        }
        BrowserTarget::OpenFolder => {
            let opened = open_directory(&install_dir);
            let msg = match (opened, clipboard_copied) {
                (true, true) => pick(
                    "已更新插件与配对凭证、打开目录并复制路径，可直接粘贴加载。",
                    "Updated extension & pairing, opened folder, and copied its path.",
                )
                .to_string(),
                (true, false) => pick(
                    "已更新插件与配对凭证并打开目录。",
                    "Updated extension & pairing and opened folder.",
                )
                .to_string(),
                (false, true) => pick(
                    "已更新插件与配对凭证并复制路径，请手动在文件管理器中打开。",
                    "Updated extension & pairing and copied its path. Open it in Explorer manually.",
                )
                .to_string(),
                (false, false) => pick(
                    "插件文件与配对凭证已更新到固定目录。",
                    "Extension files and pairing token updated.",
                )
                .to_string(),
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

/// Refreshes `pairing.json` inside the already-extracted extension directory when the user
/// regenerates their pairing token, keeping built-in one-click installs seamlessly in sync.
pub fn sync_extension_pairing_if_installed(app: &AppHandle, pairing_token: &str) {
    let install_dir = resolve_extension_dir(app);
    if install_dir.join("manifest.json").is_file() {
        let _ = write_extension_pairing_file(&install_dir, pairing_token);
    }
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

fn resolve_embedded_dest(target_dir: &Path, rel_path: &str) -> std::io::Result<PathBuf> {
    let has_invalid_segment = rel_path.split('/').any(|seg| matches!(seg, "" | "." | ".."));
    let rel = Path::new(rel_path);
    if rel_path.is_empty()
        || rel_path.contains('\\')
        || rel.is_absolute()
        || has_invalid_segment
        || !rel
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid embedded extension relative path",
        ));
    }
    Ok(target_dir.join(rel))
}

fn extract_embedded_extension(target_dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(target_dir)?;
    for (rel_path, contents) in EMBEDDED_EXTENSION_FILES {
        let dest = resolve_embedded_dest(target_dir, rel_path)?;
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

#[cfg(any(windows, test))]
fn is_valid_resolved_executable(
    candidate: &Path,
    expected_filename: &str,
    forbidden_dir: Option<&Path>,
) -> bool {
    let raw = candidate.to_string_lossy();
    if raw.starts_with(r"\\") || raw.starts_with("//") {
        return false;
    }
    let has_drive_prefix = {
        let bytes = raw.as_bytes();
        bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'\\' | b'/')
    };
    if !has_drive_prefix && !candidate.is_absolute() {
        return false;
    }
    let trimmed = raw.trim_end_matches(['\\', '/']);
    let (parent_part, file_name) = match trimmed.rfind(['\\', '/']) {
        Some(idx) => (&trimmed[..idx], &trimmed[idx + 1..]),
        None => return false,
    };
    if !file_name.eq_ignore_ascii_case(expected_filename) {
        return false;
    }
    if let Some(forbidden) = forbidden_dir {
        let p_norm = parent_part.to_ascii_lowercase().replace('/', "\\");
        let f_norm = forbidden
            .to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_ascii_lowercase()
            .replace('/', "\\");
        if p_norm == f_norm {
            return false;
        }
    }
    true
}

#[cfg(windows)]
fn resolve_windows_explorer_path() -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;

    let mut buf = vec![0u16; 260];
    let len = unsafe { GetWindowsDirectoryW(Some(&mut buf)) } as usize;
    if len == 0 {
        return None;
    }
    if len >= buf.len() {
        buf.resize(len + 1, 0);
        let len2 = unsafe { GetWindowsDirectoryW(Some(&mut buf)) } as usize;
        if len2 == 0 || len2 >= buf.len() {
            return None;
        }
        buf.truncate(len2);
    } else {
        buf.truncate(len);
    }

    let explorer = PathBuf::from(OsString::from_wide(&buf)).join("explorer.exe");
    if is_valid_resolved_executable(&explorer, "explorer.exe", None) && explorer.is_file() {
        Some(explorer)
    } else {
        None
    }
}

#[cfg(windows)]
fn query_app_paths_registry(exe_name: &str) -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    };

    let subkey: Vec<u16> =
        format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{exe_name}")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;

    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        let mut size_bytes: u32 = 0;
        let query_status = unsafe {
            RegGetValueW(
                hive,
                PCWSTR::from_raw(subkey.as_ptr()),
                PCWSTR::null(),
                flags,
                None,
                None,
                Some(&mut size_bytes),
            )
        };
        if query_status != ERROR_SUCCESS || !(2..=32 * 1024).contains(&size_bytes) {
            continue;
        }
        let mut buf = vec![0u16; (size_bytes as usize).div_ceil(2) + 1];
        let mut read_bytes = (buf.len() * 2) as u32;
        let read_status = unsafe {
            RegGetValueW(
                hive,
                PCWSTR::from_raw(subkey.as_ptr()),
                PCWSTR::null(),
                flags,
                None,
                Some(buf.as_mut_ptr().cast()),
                Some(&mut read_bytes),
            )
        };
        if read_status != ERROR_SUCCESS {
            continue;
        }
        let nul_pos = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let raw_str = OsString::from_wide(&buf[..nul_pos])
            .to_string_lossy()
            .trim()
            .trim_matches('"')
            .to_string();
        if !raw_str.is_empty() {
            return Some(PathBuf::from(raw_str));
        }
    }
    None
}

fn launch_browser(browser: &str, url: &str) -> bool {
    #[cfg(windows)]
    {
        use std::process::Command;

        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));

        let (exe_name, mut candidates): (&str, Vec<PathBuf>) = match browser {
            "edge" => (
                "msedge.exe",
                [
                    std::env::var_os("ProgramFiles(x86)")
                        .map(|p| PathBuf::from(p).join(r"Microsoft\Edge\Application\msedge.exe")),
                    std::env::var_os("ProgramFiles")
                        .map(|p| PathBuf::from(p).join(r"Microsoft\Edge\Application\msedge.exe")),
                    std::env::var_os("LOCALAPPDATA")
                        .map(|p| PathBuf::from(p).join(r"Microsoft\Edge\Application\msedge.exe")),
                ]
                .into_iter()
                .flatten()
                .collect(),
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
                ]
                .into_iter()
                .flatten()
                .collect(),
            ),
            _ => return false,
        };

        if let Some(reg_path) = query_app_paths_registry(exe_name) {
            candidates.push(reg_path);
        }

        // Never fall back to bare executable names.
        for path in candidates {
            if is_valid_resolved_executable(&path, exe_name, exe_dir.as_deref())
                && path.is_file()
                && Command::new(path).arg(url).spawn().is_ok()
            {
                return true;
            }
        }
        false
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
        let Some(explorer) = resolve_windows_explorer_path() else {
            return false;
        };
        Command::new(explorer)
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
        assert_eq!(
            BrowserTarget::parse(" Chrome "),
            Some(BrowserTarget::Chrome)
        );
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
        assert_eq!(EMBEDDED_EXTENSION_FILES.len(), 11);
    }

    #[test]
    fn extracts_embedded_modules_and_rejects_path_traversal() {
        assert!(EMBEDDED_EXTENSION_FILES
            .iter()
            .any(|(path, _)| *path == "lib/pairing.js"));
        assert!(EMBEDDED_EXTENSION_FILES
            .iter()
            .any(|(path, _)| *path == "lib/handoff.js"));
        assert!(EMBEDDED_EXTENSION_FILES
            .iter()
            .any(|(path, _)| *path == "content.js"));

        let base = Path::new("/tmp/ghosttv-ext");
        assert!(resolve_embedded_dest(base, "../evil.js").is_err());
        assert!(resolve_embedded_dest(base, "lib/../evil.js").is_err());
        assert!(resolve_embedded_dest(base, "lib/./pairing.js").is_err());
        assert!(resolve_embedded_dest(base, "lib//pairing.js").is_err());
        assert!(resolve_embedded_dest(base, "lib/pairing.js/").is_err());
        assert!(resolve_embedded_dest(base, "./pairing.js").is_err());
        assert!(resolve_embedded_dest(base, "/abs/path.js").is_err());
        assert!(resolve_embedded_dest(base, r"lib\pairing.js").is_err());
        assert!(resolve_embedded_dest(base, "").is_err());
        assert_eq!(
            resolve_embedded_dest(base, "lib/pairing.js").ok(),
            Some(base.join("lib/pairing.js"))
        );

        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp_dir = std::env::temp_dir().join(format!(
            "ghosttv-ext-extract-{}-{nonce}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp_dir);
        extract_embedded_extension(&tmp_dir).expect("extract should succeed");
        assert!(tmp_dir.join("lib").join("pairing.js").is_file());
        assert!(tmp_dir.join("lib").join("handoff.js").is_file());
        assert!(tmp_dir.join("content.js").is_file());
        for (rel_path, expected) in EMBEDDED_EXTENSION_FILES {
            let written = fs::read(tmp_dir.join(rel_path)).expect("extracted file should exist");
            assert_eq!(written.as_slice(), *expected);
        }
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn rejects_bare_unc_wrong_name_and_portable_dir_executables() {
        let portable_dir = Path::new(r"C:\Downloads\GhostTV");
        assert!(!is_valid_resolved_executable(
            Path::new("explorer.exe"),
            "explorer.exe",
            Some(portable_dir)
        ));
        assert!(!is_valid_resolved_executable(
            Path::new(r"\\attacker\share\msedge.exe"),
            "msedge.exe",
            Some(portable_dir)
        ));
        assert!(!is_valid_resolved_executable(
            Path::new(r"C:\Downloads\GhostTV\msedge.exe"),
            "msedge.exe",
            Some(portable_dir)
        ));
        assert!(!is_valid_resolved_executable(
            Path::new(r"C:\Program Files\Other\evil.exe"),
            "msedge.exe",
            Some(portable_dir)
        ));
        assert!(is_valid_resolved_executable(
            Path::new(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"),
            "msedge.exe",
            Some(portable_dir)
        ));
    }
}
