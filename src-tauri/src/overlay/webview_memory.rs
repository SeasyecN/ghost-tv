//! Windows WebView2 memory optimization helpers.
//!
//! Keeps both `chrome` and `stage` webviews inside a single WebView2 environment (shared
//! Browser/GPU/Network processes) with conservative cache/V8 caps, sets low memory target
//! on the 40px `chrome` bar, and suspends/resumes hidden renderers without altering remote
//! origin isolation or injecting into any external process.

use tauri::Webview;

/// Identical Chromium/WebView2 arguments passed to every child webview sharing `webview-profile`.
///
/// Important:
/// - Must stay byte-for-byte identical across `chrome` and `stage` so WebView2 reuses a single
///   environment (Browser/GPU/Network processes) instead of spawning a second browser tree.
/// - Preserves wry's default disabled features (`msWebOOUI,msPdfOOUI,msSmartScreenProtection`) and
///   autoplay behavior for instant deep-link playback.
/// - Does NOT restrict `--renderer-process-limit` so the privileged local `chrome` bar remains
///   process-isolated from untrusted remote video sites in `stage`.
#[cfg(windows)]
pub const WEBVIEW2_BROWSER_ARGS: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Translate,MediaRouter,OptimizationHints,AutofillServerCommunication ",
    "--disable-background-networking ",
    "--disable-component-update ",
    "--disable-sync ",
    "--disable-extensions ",
    "--disable-default-apps ",
    "--disable-domain-reliability ",
    "--disk-cache-size=67108864 ",
    "--media-cache-size=67108864 ",
    "--js-flags=--max-old-space-size=256 ",
    "--autoplay-policy=no-user-gesture-required",
);

/// Sets `ICoreWebView2_19::SetMemoryUsageTargetLevel` when supported by the installed runtime.
pub fn set_memory_usage_low(webview: &Webview, low: bool) {
    #[cfg(windows)]
    {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        };
        use windows::core::Interface;

        let level = if low {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        };
        let _ = webview.with_webview(move |platform| {
            let controller = platform.controller();
            if let Ok(core) = unsafe { controller.CoreWebView2() } {
                if let Ok(wv19) = core.cast::<ICoreWebView2_19>() {
                    unsafe {
                        let _ = wv19.SetMemoryUsageTargetLevel(level);
                    }
                }
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = (webview, low);
    }
}

/// Hides the webview controller (required by WebView2 before suspension), lowers its memory
/// target level, and requests renderer suspension via `ICoreWebView2_3::TrySuspend`.
pub fn suspend_webview(webview: &Webview) {
    let _ = webview.hide();
    #[cfg(windows)]
    {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, ICoreWebView2_3, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        };
        use webview2_com::TrySuspendCompletedHandler;
        use windows::core::Interface;

        let _ = webview.with_webview(move |platform| {
            let controller = platform.controller();
            unsafe {
                let _ = controller.SetIsVisible(false);
            }
            if let Ok(core) = unsafe { controller.CoreWebView2() } {
                if let Ok(wv19) = core.cast::<ICoreWebView2_19>() {
                    unsafe {
                        let _ = wv19
                            .SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
                    }
                }
                if let Ok(wv3) = core.cast::<ICoreWebView2_3>() {
                    let handler =
                        TrySuspendCompletedHandler::create(Box::new(|_error, _ok| Ok(())));
                    unsafe {
                        let _ = wv3.TrySuspend(&handler);
                    }
                }
            }
        });
    }
}

/// Resumes a suspended webview via `ICoreWebView2_3::Resume`, restores its desired memory target
/// level (`LOW` for the 40px `chrome` bar, `NORMAL` for active `stage` video), and optionally
/// shows the controller again.
pub fn resume_webview(webview: &Webview, keep_low_memory: bool, show: bool) {
    #[cfg(windows)]
    {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, ICoreWebView2_3, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        };
        use windows::core::Interface;

        let level = if keep_low_memory {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        };
        let _ = webview.with_webview(move |platform| {
            let controller = platform.controller();
            if let Ok(core) = unsafe { controller.CoreWebView2() } {
                if let Ok(wv3) = core.cast::<ICoreWebView2_3>() {
                    unsafe {
                        let _ = wv3.Resume();
                    }
                }
                if let Ok(wv19) = core.cast::<ICoreWebView2_19>() {
                    unsafe {
                        let _ = wv19.SetMemoryUsageTargetLevel(level);
                    }
                }
            }
            if show {
                unsafe {
                    let _ = controller.SetIsVisible(true);
                }
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = keep_low_memory;
    }
    if show {
        let _ = webview.show();
    }
}
