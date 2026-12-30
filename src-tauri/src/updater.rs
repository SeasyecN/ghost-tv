//! Zero-dependency manual update checker using Windows native WinHTTP (`winhttp.dll`)
//! and allowlisted browser launch for GitHub Releases.
//!
//! Security guarantees:
//! - Only contacts hardcoded `https://api.github.com/repos/SeasyecN/ghost-tv/releases/latest`.
//! - Never auto-downloads or executes remote binaries.
//! - Strictly validates any release URL against `https://github.com/SeasyecN/ghost-tv/releases/`
//!   before opening it in the user's default browser.

use crate::i18n;
use ghost_core::config::Locale;
use ghost_core::updater::{
    is_trusted_release_url, parse_github_release_json, UpdateCheckInfo, LATEST_RELEASE_PAGE_URL,
};

#[cfg(windows)]
use ghost_core::updater::{
    GITHUB_RELEASES_API_HOST, GITHUB_RELEASES_API_PATH, MAX_RELEASE_RESPONSE_BYTES,
};

pub fn check_latest_release(locale: Locale) -> Result<UpdateCheckInfo, String> {
    let raw_json = fetch_latest_release_json(locale)?;
    parse_github_release_json(env!("CARGO_PKG_VERSION"), &raw_json)
        .map_err(|_| i18n::err_update_parse(locale).to_string())
}

pub fn open_trusted_release_url(url: Option<&str>, locale: Locale) -> Result<(), String> {
    let target = match url.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => {
            if !is_trusted_release_url(raw) {
                return Err(i18n::err_untrusted_release_url(locale).into());
            }
            raw
        }
        None => LATEST_RELEASE_PAGE_URL,
    };

    #[cfg(windows)]
    {
        use windows::core::{w, HSTRING, PCWSTR};
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let url_wide = HSTRING::from(target);
        let result = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                &url_wide,
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        if (result.0 as isize) <= 32 {
            return Err(i18n::err_open_release_page(locale).into());
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(target)
            .spawn()
            .map(|_| ())
            .map_err(|_| i18n::err_open_release_page(locale).into())
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map(|_| ())
            .map_err(|_| i18n::err_open_release_page(locale).into())
    }
}

#[cfg(windows)]
fn fetch_latest_release_json(locale: Locale) -> Result<String, String> {
    use std::ffi::c_void;
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    struct WinHttpHandle(*mut c_void);

    impl Drop for WinHttpHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let _ = WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    let user_agent = HSTRING::from(format!("GhostTV/{}", env!("CARGO_PKG_VERSION")));
    let session_raw = unsafe {
        WinHttpOpen(
            &user_agent,
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if session_raw.is_null() {
        return Err(i18n::err_update_network(locale).into());
    }
    let session = WinHttpHandle(session_raw);

    unsafe {
        let _ = WinHttpSetTimeouts(session.0, 5_000, 5_000, 5_000, 8_000);
    }

    let host = HSTRING::from(GITHUB_RELEASES_API_HOST);
    let connect_raw = unsafe { WinHttpConnect(session.0, &host, 443, 0) };
    if connect_raw.is_null() {
        return Err(i18n::err_update_network(locale).into());
    }
    let connection = WinHttpHandle(connect_raw);

    let verb = HSTRING::from("GET");
    let path = HSTRING::from(GITHUB_RELEASES_API_PATH);
    let request_raw = unsafe {
        WinHttpOpenRequest(
            connection.0,
            &verb,
            &path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    };
    if request_raw.is_null() {
        return Err(i18n::err_update_network(locale).into());
    }
    let request = WinHttpHandle(request_raw);

    let headers: Vec<u16> =
        "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n"
            .encode_utf16()
            .collect();

    let sent = unsafe { WinHttpSendRequest(request.0, Some(&headers), None, 0, 0, 0) };
    if sent.is_err() {
        return Err(i18n::err_update_network(locale).into());
    }

    let received = unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) };
    if received.is_err() {
        return Err(i18n::err_update_network(locale).into());
    }

    let mut status_code: u32 = 0;
    let mut status_size = std::mem::size_of::<u32>() as u32;
    let status_ok = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status_code as *mut u32).cast::<c_void>()),
            &mut status_size,
            std::ptr::null_mut(),
        )
    };
    if status_ok.is_err() {
        return Err(i18n::err_update_network(locale).into());
    }
    if status_code == 403 || status_code == 429 {
        return Err(i18n::err_update_rate_limit(locale).into());
    }
    if status_code != 200 {
        return Err(i18n::err_update_http(locale, status_code));
    }

    let mut body = Vec::with_capacity(8 * 1024);
    loop {
        let mut available: u32 = 0;
        let query_res = unsafe { WinHttpQueryDataAvailable(request.0, &mut available) };
        if query_res.is_err() {
            return Err(i18n::err_update_network(locale).into());
        }
        if available == 0 {
            break;
        }
        let remaining_cap = MAX_RELEASE_RESPONSE_BYTES.saturating_sub(body.len());
        if remaining_cap == 0 {
            return Err(i18n::err_update_parse(locale).into());
        }
        let to_read = (available as usize).min(remaining_cap).min(16 * 1024);
        let mut chunk = vec![0u8; to_read];
        let mut bytes_read: u32 = 0;
        let read_res = unsafe {
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast::<c_void>(),
                to_read as u32,
                &mut bytes_read,
            )
        };
        if read_res.is_err() {
            return Err(i18n::err_update_network(locale).into());
        }
        if bytes_read == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..bytes_read as usize]);
    }

    String::from_utf8(body).map_err(|_| i18n::err_update_parse(locale).into())
}

#[cfg(not(windows))]
fn fetch_latest_release_json(locale: Locale) -> Result<String, String> {
    Err(i18n::err_update_network(locale).into())
}
