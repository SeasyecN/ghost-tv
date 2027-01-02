//! Lightweight zero-dependency localization helpers for tray menus, OSD toasts,
//! monitor labels, and IPC error strings (`zh-CN` / `en-US`).

use ghost_core::config::Locale;
use ghost_core::layout::{Corner, WindowSizePreset};

pub(crate) struct TrayLabels {
    pub(crate) toggle_show: &'static str,
    pub(crate) toggle_ghost: &'static str,
    pub(crate) toggle_pure: &'static str,
    pub(crate) playback_menu: &'static str,
    pub(crate) play_pause: &'static str,
    pub(crate) toggle_mute: &'static str,
    pub(crate) volume_up: &'static str,
    pub(crate) volume_down: &'static str,
    pub(crate) cycle_speed: &'static str,
    pub(crate) toggle_danmaku: &'static str,
    pub(crate) size_menu: &'static str,
    pub(crate) size_small: &'static str,
    pub(crate) size_medium: &'static str,
    pub(crate) size_large: &'static str,
    pub(crate) size_xlarge: &'static str,
    pub(crate) opacity_menu: &'static str,
    pub(crate) sleep_menu: &'static str,
    pub(crate) sleep_off: &'static str,
    pub(crate) sleep_15: &'static str,
    pub(crate) sleep_30: &'static str,
    pub(crate) sleep_60: &'static str,
    pub(crate) cycle_corner: &'static str,
    pub(crate) next_monitor: &'static str,
    pub(crate) reset_pos: &'static str,
    pub(crate) quit: &'static str,
    pub(crate) tooltip: &'static str,
}

pub(crate) fn tray_labels(locale: Locale) -> TrayLabels {
    match locale {
        Locale::ZhCn => TrayLabels {
            toggle_show: "显示 / 隐藏 GhostTV",
            toggle_ghost: "切换鼠标穿透锁定",
            toggle_pure: "切换纯净小电视模式",
            playback_menu: "播放控制",
            play_pause: "播放 / 暂停",
            toggle_mute: "静音 / 取消静音",
            volume_up: "音量 +10%",
            volume_down: "音量 -10%",
            cycle_speed: "切换倍速 (0.75x–2x)",
            toggle_danmaku: "弹幕开关",
            size_menu: "16:9 尺寸",
            size_small: "迷你 (416×274)",
            size_medium: "标准 (560×355)",
            size_large: "中大 (720×445)",
            size_xlarge: "宽屏 (960×580)",
            opacity_menu: "透明度",
            sleep_menu: "睡眠定时",
            sleep_off: "取消定时",
            sleep_15: "15 分钟后暂停隐身",
            sleep_30: "30 分钟后暂停隐身",
            sleep_60: "60 分钟后暂停隐身",
            cycle_corner: "切换四角位置",
            next_monitor: "移至下一块屏幕",
            reset_pos: "重置窗口位置与尺寸",
            quit: "退出 GhostTV",
            tooltip: "GhostTV — 悬浮小电视",
        },
        Locale::EnUs => TrayLabels {
            toggle_show: "Show / Hide GhostTV",
            toggle_ghost: "Toggle Click-Through Lock",
            toggle_pure: "Toggle Pure TV Mode",
            playback_menu: "Playback",
            play_pause: "Play / Pause",
            toggle_mute: "Mute / Unmute",
            volume_up: "Volume +10%",
            volume_down: "Volume -10%",
            cycle_speed: "Cycle Speed (0.75x–2x)",
            toggle_danmaku: "Toggle Danmaku",
            size_menu: "16:9 Size",
            size_small: "Mini (416×274)",
            size_medium: "Standard (560×355)",
            size_large: "Large (720×445)",
            size_xlarge: "Cinema (960×580)",
            opacity_menu: "Opacity",
            sleep_menu: "Sleep Timer",
            sleep_off: "Cancel Timer",
            sleep_15: "15 min (Pause & Hide)",
            sleep_30: "30 min (Pause & Hide)",
            sleep_60: "60 min (Pause & Hide)",
            cycle_corner: "Cycle Corner Position",
            next_monitor: "Move to Next Display",
            reset_pos: "Reset Window Position & Size",
            quit: "Quit GhostTV",
            tooltip: "GhostTV — Floating Mini-TV",
        },
    }
}

pub(crate) fn toast_locked(locale: Locale, unlock_combo: &str) -> String {
    let trimmed = unlock_combo.trim();
    match locale {
        Locale::ZhCn => {
            if trimmed.is_empty() {
                "已锁定穿透（可在托盘菜单解锁）".into()
            } else {
                format!("已锁定穿透（按 {trimmed} 解锁）")
            }
        }
        Locale::EnUs => {
            if trimmed.is_empty() {
                "Click-through locked (unlock from tray)".into()
            } else {
                format!("Click-through locked ({trimmed} to unlock)")
            }
        }
    }
}

pub(crate) fn toast_unlocked(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "已切回交互模式",
        Locale::EnUs => "Interactive mode enabled",
    }
}

pub(crate) fn toast_opacity(locale: Locale, percent: i32) -> String {
    match locale {
        Locale::ZhCn => format!("透明度 {percent}%"),
        Locale::EnUs => format!("Opacity {percent}%"),
    }
}

pub(crate) fn toast_corner(locale: Locale, corner: Corner) -> String {
    match locale {
        Locale::ZhCn => {
            let label = match corner {
                Corner::TopRight => "右上角",
                Corner::BottomRight => "右下角",
                Corner::BottomLeft => "左下角",
                Corner::TopLeft => "左上角",
            };
            format!("已切换至{label}")
        }
        Locale::EnUs => {
            let label = match corner {
                Corner::TopRight => "Top-Right",
                Corner::BottomRight => "Bottom-Right",
                Corner::BottomLeft => "Bottom-Left",
                Corner::TopLeft => "Top-Left",
            };
            format!("Moved to {label}")
        }
    }
}

pub(crate) fn monitor_label(
    locale: Locale,
    index: usize,
    width: u32,
    height: u32,
    is_primary: bool,
) -> String {
    match locale {
        Locale::ZhCn => {
            let suffix = if is_primary { "（主屏）" } else { "" };
            format!("显示器 {} · {}×{}{}", index + 1, width, height, suffix)
        }
        Locale::EnUs => {
            let suffix = if is_primary { " (Primary)" } else { "" };
            format!("Display {} · {}×{}{}", index + 1, width, height, suffix)
        }
    }
}

pub(crate) fn toast_moved_monitor(locale: Locale, index: usize) -> String {
    match locale {
        Locale::ZhCn => format!("已移至显示器 {}", index + 1),
        Locale::EnUs => format!("Moved to Display {}", index + 1),
    }
}

pub(crate) fn toast_single_monitor(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "当前仅检测到 1 台显示器",
        Locale::EnUs => "Only 1 display detected",
    }
}

pub(crate) fn toast_size_preset(locale: Locale, preset: WindowSizePreset) -> String {
    let (w, h) = preset.logical_size();
    let (wi, hi) = (w.round() as u32, h.round() as u32);
    match locale {
        Locale::ZhCn => {
            let label = match preset {
                WindowSizePreset::Small => "迷你",
                WindowSizePreset::Medium => "标准",
                WindowSizePreset::Large => "中大",
                WindowSizePreset::XLarge => "宽屏",
            };
            format!("尺寸：{label} ({wi}×{hi})")
        }
        Locale::EnUs => {
            let label = match preset {
                WindowSizePreset::Small => "Mini",
                WindowSizePreset::Medium => "Standard",
                WindowSizePreset::Large => "Large",
                WindowSizePreset::XLarge => "Cinema",
            };
            format!("Size: {label} ({wi}×{hi})")
        }
    }
}

pub(crate) fn err_invalid_size_preset(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "不支持的窗口尺寸预设。",
        Locale::EnUs => "Unsupported window size preset.",
    }
}

pub(crate) fn err_resize_window(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "调整窗口尺寸失败，请稍后重试。",
        Locale::EnUs => "Failed to resize window. Please try again.",
    }
}

pub(crate) fn err_update_network(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "连接 GitHub 检查更新失败，请检查网络连接后重试。",
        Locale::EnUs => "Unable to reach GitHub to check for updates. Check your network and try again.",
    }
}

pub(crate) fn err_update_rate_limit(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "GitHub API 访问过于频繁，请稍后再试或直接前往 Releases 页面查看。",
        Locale::EnUs => "GitHub API rate limit reached. Try again later or open the Releases page directly.",
    }
}

pub(crate) fn err_update_http(locale: Locale, status: u32) -> String {
    match locale {
        Locale::ZhCn => format!("检查更新失败（HTTP {status}），请稍后重试。"),
        Locale::EnUs => format!("Update check failed (HTTP {status}). Please try again later."),
    }
}

pub(crate) fn err_update_parse(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "解析 GitHub 版本信息失败，请直接前往 Releases 页面查看。",
        Locale::EnUs => "Failed to parse GitHub release metadata. Open the Releases page directly.",
    }
}

pub(crate) fn err_untrusted_release_url(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "已拒绝打开非官方 Releases 链接。",
        Locale::EnUs => "Refused to open an untrusted release URL.",
    }
}

pub(crate) fn err_open_release_page(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "打开浏览器失败，请手动访问 GitHub Releases 页面。",
        Locale::EnUs => "Failed to launch default browser. Open GitHub Releases manually.",
    }
}

pub(crate) fn toast_opening_clipboard(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "正在打开剪贴板链接",
        Locale::EnUs => "Opening clipboard URL",
    }
}

pub(crate) fn toast_no_clipboard_url(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "剪贴板未检测到视频链接",
        Locale::EnUs => "No video URL in clipboard",
    }
}

pub(crate) fn err_no_clipboard_url(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "剪贴板中未检测到可播放的视频链接，请先复制视频/直播/自建媒体站链接或 BV 号。",
        Locale::EnUs => "No playable URL found in clipboard. Copy a video, stream, self-hosted media URL, or BV ID first.",
    }
}

pub(crate) fn err_unsupported_media_action(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "不支持的播放控制操作。",
        Locale::EnUs => "Unsupported playback action.",
    }
}

pub(crate) fn err_regen_pairing(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "重新生成配对密钥失败，请检查本地应用目录权限。",
        Locale::EnUs => "Failed to regenerate pairing token. Check app data directory permissions.",
    }
}

pub(crate) fn err_monitor_missing(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "目标显示器已断开或不存在，请刷新列表后重试。",
        Locale::EnUs => "Target display is unavailable. Refresh the list and try again.",
    }
}

pub(crate) fn err_list_monitors(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "获取显示器列表失败，请稍后重试。",
        Locale::EnUs => "Failed to list displays. Please try again.",
    }
}

pub(crate) fn err_move_monitor(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "移动窗口到目标显示器失败。",
        Locale::EnUs => "Failed to move window to target display.",
    }
}

pub(crate) fn err_window_not_ready(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "主窗口尚未就绪。",
        Locale::EnUs => "Main window is not ready.",
    }
}

pub(crate) fn err_state_not_ready(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "应用状态尚未就绪。",
        Locale::EnUs => "Application state is not ready.",
    }
}

pub(crate) fn err_outer_size(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "读取窗口尺寸失败，请稍后重试。",
        Locale::EnUs => "Failed to read window size. Please try again.",
    }
}

pub(crate) fn err_invalid_url(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "请输入有效的 http:// 或 https:// 地址。",
        Locale::EnUs => "Please enter a valid http:// or https:// URL.",
    }
}

pub(crate) fn err_only_http(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "仅支持 HTTP 和 HTTPS 视频链接。",
        Locale::EnUs => "Only HTTP and HTTPS video URLs are supported.",
    }
}

pub(crate) fn err_load_home(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "无法加载 GhostTV 首页。",
        Locale::EnUs => "Failed to load GhostTV home screen.",
    }
}

pub(crate) fn err_open_page(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "打开该视频页面失败。",
        Locale::EnUs => "Failed to open video page.",
    }
}

pub(crate) fn err_dispatch_timeout(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "操作响应超时，请稍后重试。",
        Locale::EnUs => "Operation timed out. Please try again.",
    }
}

pub(crate) fn err_dispatch_failed(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "操作分发失败，请稍后重试。",
        Locale::EnUs => "Failed to dispatch operation. Please try again.",
    }
}

pub(crate) fn err_empty_favorite_title(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "收藏名称不能为空。",
        Locale::EnUs => "Favorite title cannot be empty.",
    }
}

pub(crate) fn err_favorite_missing(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "未找到对应的收藏项。",
        Locale::EnUs => "Favorite item not found.",
    }
}

pub(crate) fn toast_sleep_timer_set(locale: Locale, minutes: u32) -> String {
    match locale {
        Locale::ZhCn => format!("睡眠定时：{minutes} 分钟"),
        Locale::EnUs => format!("Sleep timer: {minutes}m"),
    }
}

pub(crate) fn toast_sleep_timer_cancelled(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "已取消睡眠定时",
        Locale::EnUs => "Sleep timer cancelled",
    }
}

pub(crate) fn toast_sleep_timer_paused(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "睡眠定时已到，已暂停播放",
        Locale::EnUs => "Sleep timer ended · Paused",
    }
}

pub(crate) fn err_invalid_sleep_minutes(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "睡眠定时范围需在 1–480 分钟之间。",
        Locale::EnUs => "Sleep timer duration must be between 1 and 480 minutes.",
    }
}

pub(crate) fn err_backup_empty(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "备份文件内容为空。",
        Locale::EnUs => "Backup file is empty.",
    }
}

pub(crate) fn err_backup_too_large(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "备份文件过大（上限 256 KB）。",
        Locale::EnUs => "Backup file is too large (256 KB max).",
    }
}

pub(crate) fn err_backup_invalid_json(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "无法解析备份 JSON，请确认文件未损坏。",
        Locale::EnUs => "Unable to parse backup JSON. Check that the file is valid.",
    }
}

pub(crate) fn err_backup_invalid_format(locale: Locale) -> &'static str {
    match locale {
        Locale::ZhCn => "不是有效的 GhostTV 配置备份文件。",
        Locale::EnUs => "This file is not a valid GhostTV config backup.",
    }
}

pub(crate) fn err_backup_unsupported_version(locale: Locale, version: u32) -> String {
    match locale {
        Locale::ZhCn => format!("不支持的备份格式版本（v{version}），请升级 GhostTV 后重试。"),
        Locale::EnUs => {
            format!("Unsupported backup schema version (v{version}). Please update GhostTV.")
        }
    }
}

pub(crate) fn err_autostart(locale: Locale, msg: &str) -> String {
    if locale == Locale::ZhCn {
        return msg.to_string();
    }
    match msg {
        "无法解析当前程序路径。" => "Unable to resolve current executable path.".into(),
        "当前程序路径包含非法字符，无法写入开机自启。" => {
            "Executable path contains invalid characters for autostart.".into()
        }
        "获取当前程序路径失败，无法开启开机自启。" => {
            "Failed to resolve executable path for autostart.".into()
        }
        "当前平台暂不支持开机自启。" => "Autostart is not supported on this platform.".into(),
        "写入当前用户启动项失败，请检查系统策略或注册表权限。" => {
            "Failed to update user startup entry. Check system policy or registry permissions."
                .into()
        }
        "保存开机自启注册表项失败，请检查系统权限。" => {
            "Failed to write autostart registry entry. Check permissions.".into()
        }
        "移除开机自启注册表项失败，请检查系统权限。" => {
            "Failed to remove autostart registry entry. Check permissions.".into()
        }
        _ => "Failed to update autostart setting.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_localized_strings_for_both_locales() {
        let zh = tray_labels(Locale::ZhCn);
        let en = tray_labels(Locale::EnUs);
        assert_ne!(zh.toggle_show, en.toggle_show);
        assert_ne!(zh.playback_menu, en.playback_menu);
        assert_ne!(zh.size_menu, en.size_menu);
        assert_ne!(zh.opacity_menu, en.opacity_menu);
        assert_ne!(zh.sleep_menu, en.sleep_menu);
        assert!(toast_sleep_timer_set(Locale::ZhCn, 30).contains("30"));
        assert!(toast_sleep_timer_set(Locale::EnUs, 30).contains("30m"));
        assert!(err_backup_unsupported_version(Locale::EnUs, 2).contains("v2"));
        assert!(!zh.quit.is_empty() && !en.quit.is_empty());
        assert!(!err_empty_favorite_title(Locale::ZhCn).is_empty());
        assert!(!err_favorite_missing(Locale::EnUs).is_empty());
        assert!(toast_locked(Locale::EnUs, "Ctrl+G").contains("Ctrl+G"));
        assert!(toast_locked(Locale::ZhCn, "").contains("托盘"));
        assert!(monitor_label(Locale::EnUs, 0, 1920, 1080, true).contains("Primary"));
        assert!(monitor_label(Locale::ZhCn, 1, 2560, 1440, false).contains("显示器 2"));
        assert!(toast_size_preset(Locale::ZhCn, WindowSizePreset::Large).contains("720×445"));
        assert!(toast_size_preset(Locale::EnUs, WindowSizePreset::Small).contains("Mini"));
        assert!(err_update_http(Locale::ZhCn, 503).contains("503"));
        assert!(err_update_http(Locale::EnUs, 503).contains("503"));
        assert!(err_autostart(Locale::EnUs, "当前平台暂不支持开机自启。").contains("not supported"));
    }
}
