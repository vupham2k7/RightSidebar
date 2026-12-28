#![windows_subsystem = "windows"]

mod webview;
mod win32;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use rightsidebar_core::adblock::AdBlockEngine;
use rightsidebar_core::config::{normalize_http_url, SidebarConfig, SidebarItem, SidebarItemKind};
use rightsidebar_core::presets::catalog_presets;
use rightsidebar_core::vault::{load_encrypted, parse_password_csv, save_encrypted, PasswordEntry};
use serde::Deserialize;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, ICoreWebView2Controller, ICoreWebView2Environment, ICoreWebView2Settings2,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
};
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, DocumentTitleChangedEventHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler,
    WebResourceRequestedEventHandler,
};
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW,
    GetSystemMetrics, LoadCursorW, PostQuitMessage, RegisterClassW, SetForegroundWindow,
    SetWindowPos, ShowWindow, TranslateMessage, CW_USEDEFAULT, HWND_BOTTOM, HWND_TOPMOST,
    IDC_ARROW, MSG, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SW_HIDE, SW_SHOW, WM_CLOSE,
    WM_COMMAND, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_HOTKEY, WM_SIZE, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_OVERLAPPED, WS_POPUP, WS_VISIBLE,
};

use webview::host::{
    configure_settings, create_controller, create_environment, execute_script, navigate,
    navigate_to_string, on_web_message, set_background_color, set_bounds,
};
use win32::appbar::{AppBarManager, RAIL_LOGICAL_WIDTH_DIP};
use win32::backdrop::{apply_backdrop, resolve_dark};
use win32::dpapi::DpapiCipher;
use win32::hotkeys::{register_defaults, unregister_defaults, HOTKEY_TOGGLE_GEMINI, HOTKEY_TOGGLE_PANEL};
use win32::startup::set_start_with_windows;
use win32::tray::{
    TrayIcon, MENU_PIN, MENU_QUIT, MENU_RESET, MENU_SETTINGS, MENU_TOGGLE, MENU_VAULT, WM_TRAY_ICON,
};
use win32::{open_external, to_wide};

const RAIL_HTML: &str = include_str!("ui/rail.html");
const TOPBAR_HTML: &str = include_str!("ui/topbar.html");
const MODAL_HTML: &str = include_str!("ui/modal.html");

const TOPBAR_HEIGHT_DIP: i32 = 40;

#[derive(Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    view: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    mobile_view: bool,
    #[serde(default)]
    settings: Option<SettingsPatch>,
}

#[derive(Deserialize)]
struct SettingsPatch {
    theme: String,
    backdrop: String,
    panel_width_dip: i32,
    max_alive_pages: usize,
    is_pinned: bool,
    auto_hide_on_blur: bool,
    enable_adblocker: bool,
    yield_to_fullscreen: bool,
    start_with_windows: bool,
}

struct ContentTab {
    ctrl: ICoreWebView2Controller,
    core: ICoreWebView2,
    url: String,
    title: String,
    loading: bool,
}

struct AppState {
    config: SidebarConfig,
    config_path: PathBuf,
    vault_path: PathBuf,
    vault: Vec<PasswordEntry>,
    adblock: Rc<AdBlockEngine>,
    appbar: AppBarManager,
    rail_hwnd: HWND,
    panel_hwnd: HWND,
    modal_hwnd: HWND,
    tray: Option<TrayIcon>,
    env: Option<ICoreWebView2Environment>,
    rail_wv: Option<(ICoreWebView2Controller, ICoreWebView2)>,
    topbar_wv: Option<(ICoreWebView2Controller, ICoreWebView2)>,
    modal_wv: Option<(ICoreWebView2Controller, ICoreWebView2)>,
    tabs: HashMap<String, ContentTab>,
    panel_open: bool,
    modal_tab: String,
}

thread_local! {
    static STATE: RefCell<Option<Rc<RefCell<AppState>>>> = const { RefCell::new(None) };
}

fn with_state<F: FnOnce(&Rc<RefCell<AppState>>)>(f: F) {
    STATE.with(|cell| {
        if let Some(rc) = cell.borrow().as_ref() {
            f(rc);
        }
    });
}

fn resolve_data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("RIGHTSIDEBAR_DATA_DIR") {
        let p = PathBuf::from(custom);
        let _ = std::fs::create_dir_all(&p);
        return p;
    }
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    let p = base.join("RightSidebar");
    let _ = std::fs::create_dir_all(&p);
    p
}

fn is_dark(st: &AppState) -> bool {
    resolve_dark(&st.config.settings.theme)
}

fn push_rail_state(st: &AppState) {
    let Some((_, core)) = &st.rail_wv else { return };
    let running: Vec<&String> = st.tabs.keys().collect();
    let payload = serde_json::json!({
        "dark": is_dark(st),
        "pinned": st.config.settings.is_pinned,
        "panelOpen": st.panel_open,
        "activeId": st.config.active_shortcut_id,
        "runningIds": running,
        "items": st.config.items,
    });
    execute_script(core, &format!("window.__rsUpdateState && window.__rsUpdateState({payload});"));
}

fn push_topbar_state(st: &AppState) {
    let Some((_, core)) = &st.topbar_wv else { return };
    let active_id = &st.config.active_shortcut_id;
    let sc = st.config.find_shortcut(active_id);
    let tab = st.tabs.get(active_id);
    let payload = serde_json::json!({
        "dark": is_dark(st),
        "title": tab.map(|t| t.title.as_str()).filter(|s| !s.is_empty()).or_else(|| sc.map(|s| s.title.as_str())).unwrap_or("RightSidebar"),
        "blocked": st.adblock.tab_blocked(active_id),
        "loading": tab.is_some_and(|t| t.loading),
        "mobile": sc.is_some_and(|s| s.mobile_view),
        "muted": sc.is_some_and(|s| s.muted),
        "pinned": st.config.settings.is_pinned,
    });
    execute_script(core, &format!("window.__rsUpdateTopbar && window.__rsUpdateTopbar({payload});"));
}

fn push_modal_state(st: &AppState) {
    let Some((_, core)) = &st.modal_wv else { return };
    let presets: Vec<_> = catalog_presets()
        .iter()
        .map(|p| serde_json::json!({"title": p.title, "url": p.url, "subtitle": p.subtitle, "mobile_view": p.mobile_view}))
        .collect();
    let payload = serde_json::json!({
        "dark": is_dark(st),
        "tab": st.modal_tab,
        "settings": st.config.settings,
        "presets": presets,
        "vault": st.vault,
    });
    execute_script(core, &format!("window.__rsUpdateModal && window.__rsUpdateModal({payload});"));
}

fn layout_panel_children(st: &AppState) {
    let mut rc = RECT::default();
    unsafe { let _ = GetClientRect(st.panel_hwnd, &mut rc); }
    let scale = st.appbar.dpi_scale.max(0.75);
    let top_h = (TOPBAR_HEIGHT_DIP as f64 * scale).round() as i32;
    if let Some((ctrl, _)) = &st.topbar_wv {
        set_bounds(ctrl, RECT { left: 0, top: 0, right: rc.right, bottom: top_h }, st.panel_open);
    }
    let content_rc = RECT { left: 0, top: top_h, right: rc.right, bottom: rc.bottom };
    for (id, tab) in &st.tabs {
        let vis = st.panel_open && id == &st.config.active_shortcut_id;
        set_bounds(&tab.ctrl, content_rc, vis);
    }
}

fn sync_appbar(st: &mut AppState) {
    let reserve = if st.config.settings.is_pinned && st.panel_open {
        RAIL_LOGICAL_WIDTH_DIP + st.config.settings.panel_width_dip
    } else {
        RAIL_LOGICAL_WIDTH_DIP
    };
    st.appbar.yield_to_fullscreen = st.config.settings.yield_to_fullscreen;
    st.appbar.update_reservation(reserve);
    st.appbar.position_panel(st.panel_hwnd, st.config.settings.panel_width_dip, st.panel_open);
    let mut rc = RECT::default();
    unsafe { let _ = GetClientRect(st.rail_hwnd, &mut rc); }
    if let Some((ctrl, _)) = &st.rail_wv {
        set_bounds(ctrl, rc, true);
    }
    layout_panel_children(st);
}

fn apply_tab_settings(core: &ICoreWebView2, sc: &SidebarItem) {
    if let Ok(settings) = unsafe { core.Settings() } {
        if let Ok(s2) = settings.cast::<ICoreWebView2Settings2>() {
            let ua = if sc.mobile_view {
                "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36"
            } else {
                ""
            };
            if !ua.is_empty() {
                let w = to_wide(ua);
                unsafe { let _ = s2.SetUserAgent(PCWSTR(w.as_ptr())); }
            }
        }
    }
}

fn save_config(st: &mut AppState) {
    let path = &st.config_path;
    let _ = st.config.save_to_path(path);
}

fn open_shortcut(state_rc: &Rc<RefCell<AppState>>, id: &str) {
    let (env, sc_opt, already_exists, panel_hwnd) = {
        let mut st = state_rc.borrow_mut();
        let Some(sc) = st.config.find_shortcut(id).cloned() else { return };
        st.config.active_shortcut_id = sc.id.clone();
        save_config(&mut st);
        st.panel_open = true;
        unsafe {
            let _ = ShowWindow(st.panel_hwnd, SW_SHOW);
        }
        sync_appbar(&mut st);
        push_rail_state(&st);
        push_topbar_state(&st);
        let exists = st.tabs.contains_key(&sc.id);
        (st.env.clone(), Some(sc), exists, st.panel_hwnd)
    };
    if already_exists {
        return;
    }
    let Some(env) = env else { return };
    let Some(sc) = sc_opt else { return };
    let state_for_cb = Rc::clone(state_rc);
    let tab_id = sc.id.clone();
    let start_url = sc.url.clone();
    let start_title = sc.title.clone();
    let env_outer = env.clone();
    create_controller(&env_outer, panel_hwnd, move |ctrl, core| {
        configure_settings(&core, false);
        apply_tab_settings(&core, &sc);
        let (adblock_enabled, whitelist, dark, adblock_engine) = {
            let st = state_for_cb.borrow();
            (
                st.config.settings.enable_adblocker,
                st.config.settings.adblock_whitelist.clone(),
                is_dark(&st),
                Rc::clone(&st.adblock),
            )
        };
        set_background_color(&ctrl, dark);

        let filter = to_wide("*");
        unsafe {
            let _ = core.AddWebResourceRequestedFilter(
                PCWSTR(filter.as_ptr()),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
        }
        let env_clone = env.clone();
        let id_req = tab_id.clone();
        let page_url_req = start_url.clone();
        let wl_req = whitelist.clone();
        let req_handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
            let _ = unsafe { args.ResourceContext(&mut ctx) };
            if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
                return Ok(());
            }
            let Ok(req) = (unsafe { args.Request() }) else { return Ok(()) };
            let mut uri_ptr = windows::core::PWSTR::null();
            if unsafe { req.Uri(&mut uri_ptr) }.is_ok() && !uri_ptr.is_null() {
                let uri = unsafe { uri_ptr.to_string() }.unwrap_or_default();
                if adblock_engine.should_block(&uri, &page_url_req, adblock_enabled, &wl_req) {
                    let hdr = HSTRING::from("Content-Type: text/plain");
                    if let Ok(resp) = unsafe {
                        env_clone.CreateWebResourceResponse(None, 204, &HSTRING::from("No Content"), &hdr)
                    } {
                        let _ = unsafe { args.SetResponse(&resp) };
                        adblock_engine.record_blocked(&id_req);
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            let mut tok = 0i64;
            let _ = core.add_WebResourceRequested(&req_handler, &mut tok);
        }

        let script = AdBlockEngine::build_document_start_script(adblock_enabled, &whitelist);
        let sh = HSTRING::from(script);
        let doc_cb = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe { let _ = core.AddScriptToExecuteOnDocumentCreated(&sh, &doc_cb); }

        let s_nav = Rc::clone(&state_for_cb);
        let id_nav = tab_id.clone();
        let h_start = NavigationStartingEventHandler::create(Box::new(move |_, _| {
            let mut st = s_nav.borrow_mut();
            st.adblock.reset_tab(&id_nav);
            if let Some(t) = st.tabs.get_mut(&id_nav) { t.loading = true; }
            push_topbar_state(&st);
            Ok(())
        }));
        let s_done = Rc::clone(&state_for_cb);
        let id_done = tab_id.clone();
        let h_done = NavigationCompletedEventHandler::create(Box::new(move |sender, _| {
            let mut st = s_done.borrow_mut();
            if let Some(t) = st.tabs.get_mut(&id_done) {
                t.loading = false;
                if let Some(c) = sender {
                    let mut p = windows::core::PWSTR::null();
                    if unsafe { c.Source(&mut p) }.is_ok() && !p.is_null() {
                        t.url = unsafe { p.to_string() }.unwrap_or_default();
                    }
                }
            }
            push_topbar_state(&st);
            Ok(())
        }));
        let s_title = Rc::clone(&state_for_cb);
        let id_title = tab_id.clone();
        let h_title = DocumentTitleChangedEventHandler::create(Box::new(move |sender, _| {
            let mut st = s_title.borrow_mut();
            if let (Some(t), Some(c)) = (st.tabs.get_mut(&id_title), sender) {
                let mut p = windows::core::PWSTR::null();
                if unsafe { c.DocumentTitle(&mut p) }.is_ok() && !p.is_null() {
                    let title = unsafe { p.to_string() }.unwrap_or_default();
                    if !title.is_empty() { t.title = title; }
                }
            }
            push_topbar_state(&st);
            Ok(())
        }));
        unsafe {
            let mut tok = 0i64;
            let _ = core.add_NavigationStarting(&h_start, &mut tok);
            let _ = core.add_NavigationCompleted(&h_done, &mut tok);
            let _ = core.add_DocumentTitleChanged(&h_title, &mut tok);
        }

        navigate(&core, &start_url);
        let mut st = state_for_cb.borrow_mut();
        st.tabs.insert(
            tab_id,
            ContentTab { ctrl, core, url: start_url, title: start_title, loading: true },
        );
        layout_panel_children(&st);
        push_rail_state(&st);
        push_topbar_state(&st);
    });
}

fn collapse_panel(state_rc: &Rc<RefCell<AppState>>) {
    let mut st = state_rc.borrow_mut();
    st.panel_open = false;
    unsafe { let _ = ShowWindow(st.panel_hwnd, SW_HIDE); }
    sync_appbar(&mut st);
    push_rail_state(&st);
}

fn toggle_pin(state_rc: &Rc<RefCell<AppState>>) {
    let active_id = {
        let mut st = state_rc.borrow_mut();
        st.config.settings.is_pinned = !st.config.settings.is_pinned;
        save_config(&mut st);
        let should_open = st.config.settings.is_pinned && !st.panel_open;
        let aid = st.config.active_shortcut_id.clone();
        if !should_open {
            sync_appbar(&mut st);
            push_rail_state(&st);
            push_topbar_state(&st);
        }
        if should_open { Some(aid) } else { None }
    };
    if let Some(id) = active_id {
        open_shortcut(state_rc, &id);
    }
}

fn open_modal(state_rc: &Rc<RefCell<AppState>>, tab: &str) {
    let mut st = state_rc.borrow_mut();
    st.modal_tab = tab.to_string();
    apply_backdrop(st.modal_hwnd, &st.config.settings.theme, &st.config.settings.backdrop, true);
    let sw = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let sh = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    let mw = 520;
    let mh = 660;
    unsafe {
        let _ = SetWindowPos(
            st.modal_hwnd,
            Some(HWND_TOPMOST),
            (sw - mw) / 2,
            (sh - mh) / 2,
            mw,
            mh,
            SWP_NOACTIVATE,
        );
        let _ = ShowWindow(st.modal_hwnd, SW_SHOW);
        let _ = SetForegroundWindow(st.modal_hwnd);
    }
    let mut rc = RECT::default();
    unsafe { let _ = GetClientRect(st.modal_hwnd, &mut rc); }
    if let Some((ctrl, _)) = &st.modal_wv {
        set_bounds(ctrl, rc, true);
    }
    push_modal_state(&st);
}

fn pick_csv_file(owner: HWND) -> Option<PathBuf> {
    let mut buf = vec![0u16; 1024];
    let filter: Vec<u16> = "CSV files (*.csv)\0*.csv\0All files (*.*)\0*.*\0\0".encode_utf16().collect();
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    if unsafe { GetOpenFileNameW(&mut ofn).as_bool() } {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
    } else {
        None
    }
}

fn handle_ipc(state_rc: &Rc<RefCell<AppState>>, raw: &str) {
    let Ok(msg) = serde_json::from_str::<IpcMessage>(raw) else { return };
    match msg.cmd.as_str() {
        "ready" => {
            let st = state_rc.borrow();
            match msg.view.as_str() {
                "rail" => push_rail_state(&st),
                "topbar" => push_topbar_state(&st),
                "modal" => push_modal_state(&st),
                _ => {}
            }
        }
        "open_shortcut" => open_shortcut(state_rc, &msg.id),
        "toggle_folder" => {
            let mut st = state_rc.borrow_mut();
            if let Some(f) = st.config.items.iter_mut().find(|x| x.id == msg.id && x.item_type == SidebarItemKind::Folder) {
                f.expanded = !f.expanded;
            }
            save_config(&mut st);
            push_rail_state(&st);
        }
        "toggle_pin" => toggle_pin(state_rc),
        "collapse" => collapse_panel(state_rc),
        "open_settings" => open_modal(state_rc, "settings"),
        "open_add" => open_modal(state_rc, "add"),
        "open_vault" => open_modal(state_rc, "vault"),
        "close_modal" => {
            let st = state_rc.borrow();
            unsafe { let _ = ShowWindow(st.modal_hwnd, SW_HIDE); }
        }
        "nav_back" => {
            let st = state_rc.borrow();
            if let Some(t) = st.tabs.get(&st.config.active_shortcut_id) { unsafe { let _ = t.core.GoBack(); } }
        }
        "nav_forward" => {
            let st = state_rc.borrow();
            if let Some(t) = st.tabs.get(&st.config.active_shortcut_id) { unsafe { let _ = t.core.GoForward(); } }
        }
        "nav_reload" => {
            let st = state_rc.borrow();
            if let Some(t) = st.tabs.get(&st.config.active_shortcut_id) { unsafe { let _ = t.core.Reload(); } }
        }
        "toggle_mobile" => {
            let mut st = state_rc.borrow_mut();
            let id = st.config.active_shortcut_id.clone();
            if let Some(sc) = st.config.find_shortcut_mut(&id) {
                sc.mobile_view = !sc.mobile_view;
                let sc_clone = sc.clone();
                if let Some(t) = st.tabs.get(&id) {
                    apply_tab_settings(&t.core, &sc_clone);
                    unsafe { let _ = t.core.Reload(); }
                }
            }
            save_config(&mut st);
            push_topbar_state(&st);
        }
        "toggle_mute" => {
            let mut st = state_rc.borrow_mut();
            let id = st.config.active_shortcut_id.clone();
            if let Some(sc) = st.config.find_shortcut_mut(&id) {
                sc.muted = !sc.muted;
                let js = format!("document.querySelectorAll('video,audio').forEach(el=>el.muted={});", sc.muted);
                if let Some(t) = st.tabs.get(&id) { execute_script(&t.core, &js); }
            }
            save_config(&mut st);
            push_topbar_state(&st);
        }
        "open_external" => {
            let st = state_rc.borrow();
            let url = st.tabs.get(&st.config.active_shortcut_id).map(|t| t.url.clone())
                .or_else(|| st.config.find_shortcut(&st.config.active_shortcut_id).map(|s| s.url.clone()));
            if let Some(u) = url { open_external(&u); }
        }
        "save_settings" => {
            if let Some(patch) = msg.settings {
                let mut st = state_rc.borrow_mut();
                st.config.settings.theme = patch.theme;
                st.config.settings.backdrop = patch.backdrop;
                st.config.settings.panel_width_dip = patch.panel_width_dip.clamp(320, 820);
                st.config.settings.max_alive_pages = patch.max_alive_pages.clamp(2, 10);
                st.config.settings.is_pinned = patch.is_pinned;
                st.config.settings.auto_hide_on_blur = patch.auto_hide_on_blur;
                st.config.settings.enable_adblocker = patch.enable_adblocker;
                st.config.settings.yield_to_fullscreen = patch.yield_to_fullscreen;
                st.config.settings.start_with_windows = patch.start_with_windows;
                set_start_with_windows(patch.start_with_windows);
                save_config(&mut st);
                let theme = st.config.settings.theme.clone();
                let backdrop = st.config.settings.backdrop.clone();
                let dark = is_dark(&st);
                apply_backdrop(st.rail_hwnd, &theme, &backdrop, false);
                apply_backdrop(st.panel_hwnd, &theme, &backdrop, false);
                apply_backdrop(st.modal_hwnd, &theme, &backdrop, true);
                if let Some((c, _)) = &st.rail_wv { set_background_color(c, dark); }
                if let Some((c, _)) = &st.topbar_wv { set_background_color(c, dark); }
                sync_appbar(&mut st);
                push_rail_state(&st);
                push_topbar_state(&st);
                push_modal_state(&st);
                unsafe { let _ = ShowWindow(st.modal_hwnd, SW_HIDE); }
            }
        }
        "add_shortcut" => {
            let url = normalize_http_url(&msg.url);
            if url.is_empty() { return; }
            let id = rightsidebar_core::config::new_id("sc");
            {
                let mut st = state_rc.borrow_mut();
                st.config.items.push(SidebarItem::shortcut(&id, &msg.title, &url, msg.mobile_view));
                save_config(&mut st);
                push_rail_state(&st);
                unsafe { let _ = ShowWindow(st.modal_hwnd, SW_HIDE); }
            }
            open_shortcut(state_rc, &id);
        }
        "import_vault_csv" => {
            let owner = state_rc.borrow().modal_hwnd;
            if let Some(path) = pick_csv_file(owner) {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    let parsed = parse_password_csv(&content);
                    let mut st = state_rc.borrow_mut();
                    st.vault.extend(parsed);
                    let _ = save_encrypted(&st.vault_path, &st.vault, &DpapiCipher);
                    push_modal_state(&st);
                }
            }
        }
        "delete_vault_entry" => {
            let mut st = state_rc.borrow_mut();
            st.vault.retain(|e| e.id != msg.id);
            let _ = save_encrypted(&st.vault_path, &st.vault, &DpapiCipher);
            push_modal_state(&st);
        }
        _ => {}
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        with_state(|rc| {
            let Ok(mut st) = rc.try_borrow_mut() else { return };
            if hwnd == st.rail_hwnd {
                unregister_defaults(st.rail_hwnd);
                st.appbar.unregister();
                st.tray.take();
                PostQuitMessage(0);
            }
        });
        return LRESULT(0);
    }
    if msg == WM_CLOSE {
        let mut hide_only = false;
        with_state(|rc| {
            let Ok(st) = rc.try_borrow() else { return };
            if hwnd == st.modal_hwnd || hwnd == st.panel_hwnd {
                unsafe { let _ = ShowWindow(hwnd, SW_HIDE); }
                hide_only = true;
            }
        });
        if hide_only { return LRESULT(0); }
    }
    if msg == WM_SIZE {
        with_state(|rc| {
            let Ok(st) = rc.try_borrow() else { return };
            let mut r = RECT::default();
            unsafe { let _ = GetClientRect(hwnd, &mut r); }
            if hwnd == st.rail_hwnd {
                if let Some((c, _)) = &st.rail_wv { set_bounds(c, r, true); }
            } else if hwnd == st.panel_hwnd {
                layout_panel_children(&st);
            } else if hwnd == st.modal_hwnd {
                if let Some((c, _)) = &st.modal_wv { set_bounds(c, r, true); }
            }
        });
    }
    if msg == WM_DISPLAYCHANGE || msg == WM_DPICHANGED {
        with_state(|rc| {
            let Ok(mut st) = rc.try_borrow_mut() else { return };
            sync_appbar(&mut st);
        });
    }
    if msg == WM_HOTKEY {
        let id = wparam.0 as i32;
        let mut action: Option<String> = None;
        with_state(|rc| {
            let Ok(st) = rc.try_borrow() else { return };
            if id == HOTKEY_TOGGLE_PANEL {
                action = if st.panel_open { Some("__collapse".into()) } else { Some(st.config.active_shortcut_id.clone()) };
            } else if id == HOTKEY_TOGGLE_GEMINI {
                action = if st.panel_open && st.config.active_shortcut_id == "gemini" { Some("__collapse".into()) } else { Some("gemini".into()) };
            }
        });
        if let Some(a) = action {
            with_state(|rc| {
                if a == "__collapse" { collapse_panel(rc); } else { open_shortcut(rc, &a); }
            });
        }
        return LRESULT(0);
    }
    if msg == WM_TRAY_ICON {
        let event = lparam.0 as u32;
        if event == 0x0202 { // WM_LBUTTONUP
            let mut action = None;
            with_state(|rc| {
                let Ok(st) = rc.try_borrow() else { return };
                action = Some((st.panel_open, st.config.active_shortcut_id.clone()));
            });
            if let Some((open, id)) = action {
                with_state(|rc| if open { collapse_panel(rc); } else { open_shortcut(rc, &id); });
            }
        } else if event == 0x0205 { // WM_RBUTTONUP
            let cmd = {
                let mut c = 0usize;
                with_state(|rc| {
                    if let Ok(st) = rc.try_borrow() {
                        if let Some(t) = &st.tray { c = t.show_menu(); }
                    }
                });
                c
            };
            match cmd {
                MENU_TOGGLE => with_state(|rc| {
                    let (open, id) = {
                        let Ok(st) = rc.try_borrow() else { return };
                        (st.panel_open, st.config.active_shortcut_id.clone())
                    };
                    if open { collapse_panel(rc); } else { open_shortcut(rc, &id); }
                }),
                MENU_PIN => with_state(toggle_pin),
                MENU_VAULT => with_state(|rc| open_modal(rc, "vault")),
                MENU_SETTINGS => with_state(|rc| open_modal(rc, "settings")),
                MENU_RESET => with_state(|rc| {
                    if let Ok(mut st) = rc.try_borrow_mut() { sync_appbar(&mut st); }
                }),
                MENU_QUIT => {
                    with_state(|rc| {
                        if let Ok(mut st) = rc.try_borrow_mut() { st.appbar.unregister(); }
                    });
                    unsafe { PostQuitMessage(0); }
                }
                _ => {}
            }
        }
        return LRESULT(0);
    }
    if msg == WM_COMMAND {
        return LRESULT(0);
    }
    with_state(|rc| {
        let Ok(mut st) = rc.try_borrow_mut() else { return };
        if hwnd == st.rail_hwnd {
            let appbar_evt = st.appbar.handle_message(msg, wparam, lparam);
            if appbar_evt.0 { sync_appbar(&mut st); }
            if let Some(entering) = appbar_evt.1 {
                let z = if entering { HWND_BOTTOM } else { HWND_TOPMOST };
                unsafe {
                    let _ = SetWindowPos(st.panel_hwnd, Some(z), 0, 0, 0, 0, SWP_NOACTIVATE);
                }
            }
        }
    });
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn create_tool_window(class_name: &str, title: &str, style: u32, ex_style: u32) -> HWND {
    let cls = to_wide(class_name);
    let ttl = to_wide(title);
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(ex_style),
            PCWSTR(cls.as_ptr()),
            PCWSTR(ttl.as_ptr()),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(style),
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            48,
            600,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .unwrap_or_default()
    }
}

fn main() {
    let mutex_name = to_wide("RightSidebar_SingleInstance_Mutex_v2");
    unsafe {
        let _ = CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr()));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let data_dir = resolve_data_dir();
    let config_path = data_dir.join("config.json");
    let vault_path = data_dir.join("vault.dat");
    let config = SidebarConfig::load_from_path(&config_path);
    let vault = load_encrypted(&vault_path, &DpapiCipher).unwrap_or_default();

    let class_name = to_wide("RightSidebarNativeWnd");
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
    }

    let rail_hwnd = create_tool_window(
        "RightSidebarNativeWnd",
        "RightSidebar Rail",
        WS_POPUP.0 | WS_VISIBLE.0,
        WS_EX_TOOLWINDOW.0,
    );
    let panel_hwnd = create_tool_window(
        "RightSidebarNativeWnd",
        "RightSidebar Panel",
        WS_POPUP.0,
        WS_EX_TOOLWINDOW.0,
    );
    let modal_hwnd = create_tool_window(
        "RightSidebarNativeWnd",
        "RightSidebar",
        WS_OVERLAPPED.0 | 0x00C00000 | 0x00080000, // CAPTION | SYSMENU
        0,
    );

    apply_backdrop(rail_hwnd, &config.settings.theme, &config.settings.backdrop, false);
    apply_backdrop(panel_hwnd, &config.settings.theme, &config.settings.backdrop, false);
    apply_backdrop(modal_hwnd, &config.settings.theme, &config.settings.backdrop, true);

    let mut appbar = AppBarManager::new();
    appbar.yield_to_fullscreen = config.settings.yield_to_fullscreen;
    appbar.register(rail_hwnd);
    register_defaults(rail_hwnd);
    let tray = Some(TrayIcon::new(rail_hwnd));

    let state = Rc::new(RefCell::new(AppState {
        config,
        config_path,
        vault_path,
        vault,
        adblock: Rc::new(AdBlockEngine::new()),
        appbar,
        rail_hwnd,
        panel_hwnd,
        modal_hwnd,
        tray,
        env: None,
        rail_wv: None,
        topbar_wv: None,
        modal_wv: None,
        tabs: HashMap::new(),
        panel_open: false,
        modal_tab: "settings".to_string(),
    }));
    STATE.with(|c| *c.borrow_mut() = Some(Rc::clone(&state)));

    sync_appbar(&mut state.borrow_mut());

    let state_env = Rc::clone(&state);
    let auto_open = std::env::args().any(|a| a == "--open")
        || state.borrow().config.settings.is_pinned;
    let open_settings_arg = std::env::args().any(|a| a == "--settings");

    create_environment(&data_dir.join("WebView2Data"), move |env| {
        {
            state_env.borrow_mut().env = Some(env.clone());
        }
        // Rail chrome
        let s_r = Rc::clone(&state_env);
        create_controller(&env, rail_hwnd, move |ctrl, core| {
            configure_settings(&core, true);
            set_background_color(&ctrl, is_dark(&s_r.borrow()));
            let s_msg = Rc::clone(&s_r);
            on_web_message(&core, move |raw| handle_ipc(&s_msg, &raw));
            navigate_to_string(&core, RAIL_HTML);
            let mut st = s_r.borrow_mut();
            st.rail_wv = Some((ctrl, core));
            sync_appbar(&mut st);
        });
        // Topbar chrome
        let s_t = Rc::clone(&state_env);
        let env_outer = env.clone();
    create_controller(&env_outer, panel_hwnd, move |ctrl, core| {
            configure_settings(&core, true);
            set_background_color(&ctrl, is_dark(&s_t.borrow()));
            let s_msg = Rc::clone(&s_t);
            on_web_message(&core, move |raw| handle_ipc(&s_msg, &raw));
            navigate_to_string(&core, TOPBAR_HTML);
            let mut st = s_t.borrow_mut();
            st.topbar_wv = Some((ctrl, core));
            layout_panel_children(&st);
            if auto_open {
                let active = st.config.active_shortcut_id.clone();
                drop(st);
                open_shortcut(&s_t, &active);
            }
        });
        // Modal chrome
        let s_m = Rc::clone(&state_env);
        create_controller(&env, modal_hwnd, move |ctrl, core| {
            configure_settings(&core, true);
            set_background_color(&ctrl, is_dark(&s_m.borrow()));
            let s_msg = Rc::clone(&s_m);
            on_web_message(&core, move |raw| handle_ipc(&s_msg, &raw));
            navigate_to_string(&core, MODAL_HTML);
            let mut st = s_m.borrow_mut();
            st.modal_wv = Some((ctrl, core));
            if open_settings_arg {
                drop(st);
                open_modal(&s_m, "settings");
            }
        });
    });

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }
}
