//! WebView2 environment and controller helpers for chrome and keep-alive pages.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Controller2, ICoreWebView2Environment, ICoreWebView2EnvironmentOptions,
    ICoreWebView2Settings, COREWEBVIEW2_COLOR,
};
use webview2_com::{
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    WebMessageReceivedEventHandler,
};
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, RECT};

use crate::win32::to_wide;

/// Initializes a shared WebView2 environment inside `user_data_dir`.
pub fn create_environment<F>(user_data_dir: &Path, on_ready: F)
where
    F: FnOnce(ICoreWebView2Environment) + 'static,
{
    let _ = std::fs::create_dir_all(user_data_dir);
    let data_dir = to_wide(&user_data_dir.to_string_lossy());
    let cb = Rc::new(RefCell::new(Some(on_ready)));

    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |res, env| {
            if res.is_ok() {
                if let Some(env) = env {
                    if let Some(f) = cb.borrow_mut().take() {
                        f(env);
                    }
                }
            }
            Ok(())
        },
    ));

    unsafe {
        let opts: Option<&ICoreWebView2EnvironmentOptions> = None;
        let _ = CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            PCWSTR(data_dir.as_ptr()),
            opts,
            &handler,
        );
    }
}

/// Creates a WebView2 controller attached to `hwnd` and invokes `on_ready`.
pub fn create_controller<F>(env: &ICoreWebView2Environment, hwnd: HWND, on_ready: F)
where
    F: FnOnce(ICoreWebView2Controller, ICoreWebView2) + 'static,
{
    let cb = Rc::new(RefCell::new(Some(on_ready)));
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |res, controller| {
            if res.is_ok() {
                if let Some(ctrl) = controller {
                    let core = unsafe { ctrl.CoreWebView2() }?;
                    if let Some(f) = cb.borrow_mut().take() {
                        f(ctrl, core);
                    }
                }
            }
            Ok(())
        },
    ));
    unsafe {
        let _ = env.CreateCoreWebView2Controller(hwnd, &handler);
    }
}

/// Sets controller bounds and visibility.
pub fn set_bounds(ctrl: &ICoreWebView2Controller, rect: RECT, visible: bool) {
    unsafe {
        let _ = ctrl.SetBounds(rect);
        let _ = ctrl.SetIsVisible(visible);
    }
}

/// Sets default background color to avoid white flashes on dark themes.
pub fn set_background_color(ctrl: &ICoreWebView2Controller, dark: bool) {
    if let Ok(ctrl2) = ctrl.cast::<ICoreWebView2Controller2>() {
        let color = if dark {
            COREWEBVIEW2_COLOR { A: 255, R: 15, G: 15, B: 16 }
        } else {
            COREWEBVIEW2_COLOR { A: 255, R: 244, G: 244, B: 245 }
        };
        unsafe {
            let _ = ctrl2.SetDefaultBackgroundColor(color);
        }
    }
}

/// Applies clean browser settings for sidebar chrome or content views.
pub fn configure_settings(core: &ICoreWebView2, is_chrome: bool) {
    let settings: windows::core::Result<ICoreWebView2Settings> = unsafe { core.Settings() };
    if let Ok(s) = settings {
        unsafe {
            let _ = s.SetIsStatusBarEnabled(false);
            let _ = s.SetAreDefaultContextMenusEnabled(!is_chrome);
            let _ = s.SetAreDevToolsEnabled(!is_chrome);
            let _ = s.SetIsZoomControlEnabled(!is_chrome);
        }
    }
}

/// Registers a callback for JSON messages posted from JS via `chrome.webview.postMessage`.
pub fn on_web_message<F>(core: &ICoreWebView2, callback: F)
where
    F: Fn(String) + 'static,
{
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            let mut raw = windows::core::PWSTR::null();
            if unsafe { args.TryGetWebMessageAsString(&mut raw) }.is_ok() && !raw.is_null() {
                let s = unsafe { raw.to_string() }.unwrap_or_default();
                callback(s);
            }
        }
        Ok(())
    }));
    unsafe {
        let mut token = 0i64;
        let _ = core.add_WebMessageReceived(&handler, &mut token);
    }
}

/// Navigates a WebView2 to a URL.
pub fn navigate(core: &ICoreWebView2, url: &str) {
    let w = to_wide(url);
    unsafe {
        let _ = core.Navigate(PCWSTR(w.as_ptr()));
    }
}

/// Loads raw HTML directly into a WebView2.
pub fn navigate_to_string(core: &ICoreWebView2, html: &str) {
    let w = to_wide(html);
    unsafe {
        let _ = core.NavigateToString(PCWSTR(w.as_ptr()));
    }
}

/// Executes JavaScript inside a WebView2 without awaiting return values.
pub fn execute_script(core: &ICoreWebView2, script: &str) {
    let h = HSTRING::from(script);
    unsafe {
        let _ = core.ExecuteScript(&h, None);
    }
}
