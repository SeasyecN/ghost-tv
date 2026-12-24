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
    take_pwstr, NavigationStartingEventHandler, SourceChangedEventHandler,
    WebResourceRequestedEventHandler,
};
use windows::core::{w, Interface, PWSTR};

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

fn update_active_url(slot: &Mutex<String>, url: String) {
    if url.is_empty() {
        return;
    }
    if let Ok(mut guard) = slot.lock() {
        *guard = url;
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

    // Track main-frame URL across full navigations (before commit) and SPA pushState/hash changes
    // without mutating AppState or config.last_url.
    let active_page_url = Arc::new(Mutex::new(read_source_url(core).unwrap_or_default()));

    let url_for_nav = Arc::clone(&active_page_url);
    let mut nav_token: i64 = 0;
    let nav_handler = NavigationStartingEventHandler::create(Box::new(move |_wv, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut ptr = PWSTR::null();
        if unsafe { args.Uri(&mut ptr) }.is_ok() {
            update_active_url(&url_for_nav, take_pwstr(ptr));
        }
        Ok(())
    }));
    unsafe {
        let _ = core.add_NavigationStarting(&nav_handler, &mut nav_token);
    }

    let url_for_source = Arc::clone(&active_page_url);
    let mut source_token: i64 = 0;
    let source_handler = SourceChangedEventHandler::create(Box::new(move |wv, _args| {
        if let Some(url) = wv.as_ref().and_then(read_source_url) {
            update_active_url(&url_for_source, url);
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
            .map(|guard| guard.clone())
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
