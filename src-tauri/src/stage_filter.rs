//! Native Windows WebView2 request filtering for the `stage` webview.
//!
//! Only registers `WebResourceRequested` filters for `IMAGE`, `XML_HTTP_REQUEST`, `FETCH`, and
//! `PING` contexts so media streams, documents, scripts, stylesheets, and WebSockets incur zero
//! callback overhead. Delegates all blocking policy to `ghost_core::resource_filter`.

use crate::state::AppState;
use ghost_core::resource_filter::{should_block_resource, ResourceKind};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, ICoreWebView2_2, COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
};
use webview2_com::{
    take_pwstr, NavigationCompletedEventHandler, NavigationStartingEventHandler,
    SourceChangedEventHandler, WebResourceRequestedEventHandler,
};
use windows::core::{w, BOOL, Interface, PWSTR};

const FILTER_CONTEXTS: [COREWEBVIEW2_WEB_RESOURCE_CONTEXT; 4] = [
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING,
];

fn map_resource_context(ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> ResourceKind {
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => ResourceKind::Image,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
        | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => ResourceKind::FetchOrXhr,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => ResourceKind::Ping,
        _ => ResourceKind::Other,
    }
}

fn read_source_url(core_wv: &ICoreWebView2) -> Option<String> {
    let mut ptr = PWSTR::null();
    unsafe { core_wv.Source(&mut ptr) }.ok()?;
    let url = take_pwstr(ptr);
    (!url.is_empty()).then_some(url)
}

/// Tracks the active main-frame URL across pre-commit navigation starts, SPA source changes,
/// and completed/failed navigations so a cancelled or failed navigation rolls back cleanly without
/// clobbering a newer in-flight navigation.
#[derive(Debug, Default)]
struct ActivePageUrlTracker {
    committed_url: String,
    active_url: String,
    pending_nav: Option<(u64, String)>,
}

impl ActivePageUrlTracker {
    fn new(initial_url: String) -> Self {
        Self {
            committed_url: initial_url.clone(),
            active_url: initial_url,
            pending_nav: None,
        }
    }

    fn on_nav_start(&mut self, nav_id: u64, url: String) {
        if url.is_empty() {
            return;
        }
        self.pending_nav = Some((nav_id, url.clone()));
        self.active_url = url;
    }

    fn on_source_changed(&mut self, url: String) {
        if url.is_empty() {
            return;
        }
        self.committed_url = url.clone();
        self.active_url = url;
        self.pending_nav = None;
    }

    fn on_nav_completed(&mut self, nav_id: u64, is_success: bool, live_source_url: Option<String>) {
        if let Some((pending_id, _)) = self.pending_nav.as_ref() {
            if *pending_id != nav_id {
                return;
            }
        } else if !is_success {
            return;
        }
        self.pending_nav = None;
        if is_success {
            let next = live_source_url
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| self.active_url.clone());
            if !next.is_empty() {
                self.committed_url = next.clone();
                self.active_url = next;
            }
        } else {
            let rollback = live_source_url
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| self.committed_url.clone());
            self.committed_url = rollback.clone();
            self.active_url = rollback;
        }
    }

    fn current(&self) -> String {
        self.active_url.clone()
    }
}

/// Attaches a fail-safe, low-overhead resource filter to `stage`'s `ICoreWebView2`.
pub(crate) fn attach_stage_resource_filter(app: &AppHandle, core: &ICoreWebView2) {
    let mut registered_any = false;
    for context in FILTER_CONTEXTS {
        if unsafe { core.AddWebResourceRequestedFilter(w!("*"), context) }.is_ok() {
            registered_any = true;
        }
    }
    if !registered_any {
        return;
    }

    // Track main-frame URL across full navigations (before commit), failed/cancelled rollbacks,
    // and SPA pushState/hash changes without mutating AppState or config.last_url.
    let active_page_url = Arc::new(Mutex::new(ActivePageUrlTracker::new(
        read_source_url(core).unwrap_or_default(),
    )));

    let url_for_nav = Arc::clone(&active_page_url);
    let mut nav_token: i64 = 0;
    let nav_handler = NavigationStartingEventHandler::create(Box::new(move |_wv, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut nav_id: u64 = 0;
        if unsafe { args.NavigationId(&mut nav_id) }.is_err() {
            return Ok(());
        }
        let mut ptr = PWSTR::null();
        if unsafe { args.Uri(&mut ptr) }.is_ok() {
            let uri = take_pwstr(ptr);
            if let Ok(mut guard) = url_for_nav.lock() {
                guard.on_nav_start(nav_id, uri);
            }
        }
        Ok(())
    }));
    unsafe {
        let _ = core.add_NavigationStarting(&nav_handler, &mut nav_token);
    }

    let url_for_complete = Arc::clone(&active_page_url);
    let mut complete_token: i64 = 0;
    let complete_handler =
        NavigationCompletedEventHandler::create(Box::new(move |wv, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let mut nav_id: u64 = 0;
            let mut is_success = BOOL(0);
            if unsafe { args.NavigationId(&mut nav_id) }.is_err()
                || unsafe { args.IsSuccess(&mut is_success) }.is_err()
            {
                return Ok(());
            }
            let live_source = wv.as_ref().and_then(read_source_url);
            if let Ok(mut guard) = url_for_complete.lock() {
                guard.on_nav_completed(nav_id, is_success.as_bool(), live_source);
            }
            Ok(())
        }));
    unsafe {
        let _ = core.add_NavigationCompleted(&complete_handler, &mut complete_token);
    }

    let url_for_source = Arc::clone(&active_page_url);
    let mut source_token: i64 = 0;
    let source_handler = SourceChangedEventHandler::create(Box::new(move |wv, _args| {
        if let Some(url) = wv.as_ref().and_then(read_source_url) {
            if let Ok(mut guard) = url_for_source.lock() {
                guard.on_source_changed(url);
            }
        }
        Ok(())
    }));
    unsafe {
        let _ = core.add_SourceChanged(&source_handler, &mut source_token);
    }

    let app_for_filter = app.clone();
    let url_for_filter = Arc::clone(&active_page_url);
    let mut filter_token: i64 = 0;
    let filter_handler = WebResourceRequestedEventHandler::create(Box::new(move |wv, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let (pure_mode, memory_saver) = {
            let Some(state) = app_for_filter.try_state::<AppState>() else {
                return Ok(());
            };
            let Ok(rt) = state.runtime.lock() else {
                return Ok(());
            };
            (rt.config.pure_mode, rt.config.memory_saver)
        };
        if !pure_mode || !memory_saver {
            return Ok(());
        }

        let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
        if unsafe { args.ResourceContext(&mut context) }.is_err() {
            return Ok(());
        }
        let Ok(request) = (unsafe { args.Request() }) else {
            return Ok(());
        };
        let mut uri_ptr = PWSTR::null();
        if unsafe { request.Uri(&mut uri_ptr) }.is_err() {
            return Ok(());
        }
        let resource_url = take_pwstr(uri_ptr);
        if resource_url.is_empty() {
            return Ok(());
        }

        let mut page_url = url_for_filter
            .lock()
            .map(|guard| guard.current())
            .unwrap_or_default();
        if page_url.is_empty() {
            page_url = wv.as_ref().and_then(read_source_url).unwrap_or_default();
        }
        if page_url.is_empty() {
            page_url = app_for_filter
                .try_state::<AppState>()
                .and_then(|state| state.runtime.lock().ok().map(|rt| rt.current_url.clone()))
                .unwrap_or_default();
        }
        if page_url.is_empty() {
            return Ok(());
        }

        let kind = map_resource_context(context);
        if !should_block_resource(&page_url, &resource_url, kind, pure_mode, memory_saver) {
            return Ok(());
        }

        let Some(core_wv) = wv else {
            return Ok(());
        };
        let Ok(wv2) = core_wv.cast::<ICoreWebView2_2>() else {
            return Ok(());
        };
        let Ok(env) = (unsafe { wv2.Environment() }) else {
            return Ok(());
        };
        let Ok(response) =
            (unsafe { env.CreateWebResourceResponse(None, 204, w!("No Content"), w!("")) })
        else {
            return Ok(());
        };
        unsafe {
            let _ = args.SetResponse(&response);
        }
        Ok(())
    }));
    unsafe {
        let _ = core.add_WebResourceRequested(&filter_handler, &mut filter_token);
    }
}

#[cfg(test)]
mod tests {
    use super::ActivePageUrlTracker;

    #[test]
    fn rolls_back_failed_navigation_without_clobbering_newer_nav() {
        let mut tracker =
            ActivePageUrlTracker::new("https://www.bilibili.com/video/BV1xx411c7mD".into());

        // Nav 1 starts and fails -> rolls back to live source (or committed URL if unavailable).
        tracker.on_nav_start(1, "https://www.youtube.com/watch?v=failed123".into());
        assert_eq!(tracker.current(), "https://www.youtube.com/watch?v=failed123");
        tracker.on_nav_completed(1, false, None);
        assert_eq!(tracker.current(), "https://www.bilibili.com/video/BV1xx411c7mD");

        // Nav 2 starts, then Nav 3 supersedes it; stale failure of Nav 2 must not roll back Nav 3.
        tracker.on_nav_start(2, "https://www.twitch.tv/cancelled".into());
        tracker.on_nav_start(3, "https://www.youtube.com/watch?v=active456".into());
        tracker.on_nav_completed(2, false, Some("https://www.bilibili.com/video/BV1xx411c7mD".into()));
        assert_eq!(tracker.current(), "https://www.youtube.com/watch?v=active456");

        // Nav 3 fails with live source available -> rolls back to live source.
        tracker.on_nav_completed(3, false, Some("https://www.bilibili.com/".into()));
        assert_eq!(tracker.current(), "https://www.bilibili.com/");

        // Nav 4 succeeds -> updates committed URL, then Nav 5 fails back to Nav 4.
        tracker.on_nav_start(4, "https://www.twitch.tv/shroud".into());
        tracker.on_nav_completed(4, true, Some("https://www.twitch.tv/shroud".into()));
        tracker.on_nav_start(5, "https://www.youtube.com/watch?v=bad999".into());
        tracker.on_nav_completed(5, false, None);
        assert_eq!(tracker.current(), "https://www.twitch.tv/shroud");

        // SPA source change updates committed & active directly.
        tracker.on_source_changed("https://www.twitch.tv/directory".into());
        assert_eq!(tracker.current(), "https://www.twitch.tv/directory");
    }
}
