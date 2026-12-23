//! WebView2 cookie injection and same-document reload helpers.

use ghost_core::session::ValidatedCookie;
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
pub const DISPATCH_TIMEOUT: Duration = Duration::from_millis(2_500);

/// Checks whether two HTTP(S) URLs refer to the same document ignoring `#fragment`,
/// so WebView2 can call `Reload()` instead of a no-op fragment navigation after cookie injection.
#[cfg(any(windows, test))]
pub(super) fn is_same_navigation_url(current: &str, target: &str) -> bool {
    fn strip_frag(u: &str) -> &str {
        u.split('#').next().unwrap_or(u)
    }
    let Ok(cur_parsed) = url::Url::parse(strip_frag(current)) else {
        return false;
    };
    let Ok(tgt_parsed) = url::Url::parse(strip_frag(target)) else {
        return false;
    };
    cur_parsed.scheme() == tgt_parsed.scheme()
        && cur_parsed.host_str() == tgt_parsed.host_str()
        && cur_parsed.port_or_known_default() == tgt_parsed.port_or_known_default()
        && cur_parsed.path() == tgt_parsed.path()
        && cur_parsed.query() == tgt_parsed.query()
}

/// Enqueues WebView2 cookie injection followed strictly by `ICoreWebView2::Navigate`
/// (or `Reload` when targeting the already-loaded URL) on the WebView2 UI thread,
/// reporting `(cookies_applied, cookies_failed)` back over `tx`.
///
/// Important: never block on the corresponding receiver from the main/UI thread!
#[cfg(windows)]
pub fn enqueue_cookies_and_navigate(
    stage: &tauri::Webview,
    current_url: Option<String>,
    target_url: String,
    cookies: Vec<ValidatedCookie>,
    tx: std::sync::mpsc::SyncSender<Result<(usize, usize), String>>,
) {
    use ghost_core::session::CookieSameSite;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_2, COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX,
        COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE, COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT,
    };
    use windows::core::{Interface, HSTRING};

    let tx_err = tx.clone();
    let dispatch_res = stage.with_webview(move |platform| {
        let controller = platform.controller();
        let result = (|| -> Result<(usize, usize), String> {
            let core = unsafe { controller.CoreWebView2() }
                .map_err(|_| "WebView2 core unavailable.".to_string())?;
            let wv2 = core
                .cast::<ICoreWebView2_2>()
                .map_err(|_| "WebView2 cookie manager unavailable.".to_string())?;
            let manager = unsafe { wv2.CookieManager() }
                .map_err(|_| "WebView2 cookie manager unavailable.".to_string())?;

            let mut applied = 0usize;
            let mut failed = 0usize;
            for cookie in &cookies {
                let name = HSTRING::from(cookie.name.as_str());
                let value = HSTRING::from(cookie.value.as_str());
                let domain = HSTRING::from(cookie.domain.as_str());
                let path = HSTRING::from(cookie.path.as_str());

                let Ok(wv_cookie) =
                    (unsafe { manager.CreateCookie(&name, &value, &domain, &path) })
                else {
                    failed += 1;
                    continue;
                };

                let same_site = match cookie.same_site {
                    CookieSameSite::Unspecified | CookieSameSite::Lax => {
                        COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX
                    }
                    CookieSameSite::None => COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE,
                    CookieSameSite::Strict => COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT,
                };

                let ok = unsafe {
                    wv_cookie.SetIsHttpOnly(cookie.http_only).is_ok()
                        && wv_cookie.SetIsSecure(cookie.secure).is_ok()
                        && wv_cookie.SetSameSite(same_site).is_ok()
                        && cookie
                            .expiration_date
                            .map(|exp| wv_cookie.SetExpires(exp).is_ok())
                            .unwrap_or(true)
                        && manager.AddOrUpdateCookie(&wv_cookie).is_ok()
                };
                if ok {
                    applied += 1;
                } else {
                    failed += 1;
                }
            }

            let should_reload = current_url
                .as_deref()
                .is_some_and(|cur| is_same_navigation_url(cur, &target_url));
            if should_reload {
                unsafe { core.Reload() }
                    .map_err(|_| "Failed to reload stage webview.".to_string())?;
            } else {
                let nav_url = HSTRING::from(target_url.as_str());
                unsafe { core.Navigate(&nav_url) }
                    .map_err(|_| "Failed to navigate stage webview.".to_string())?;
            }

            Ok((applied, failed))
        })();
        let _ = tx.send(result);
    });

    if dispatch_res.is_err() {
        let _ = tx_err.send(Err("Failed to dispatch cookie injection.".into()));
    }
}

#[cfg(not(windows))]
#[allow(dead_code)]
pub fn enqueue_cookies_and_navigate(
    _stage: &tauri::Webview,
    _current_url: Option<String>,
    _target_url: String,
    _cookies: Vec<ValidatedCookie>,
    tx: std::sync::mpsc::SyncSender<Result<(usize, usize), String>>,
) {
    let _ = tx.send(Err(
        "Native WebView2 cookie injection is only available on Windows.".into(),
    ));
}
