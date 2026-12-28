//! Native Windows AppBar docking manager (`SHAppBarMessage`).

use std::mem::size_of;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABE_RIGHT, ABM_ACTIVATE, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS,
    ABM_WINDOWPOSCHANGED, ABN_FULLSCREENAPP, ABN_POSCHANGED, ABN_STATECHANGE, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    RegisterWindowMessageW, SetWindowPos, HWND_BOTTOM, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, WM_ACTIVATE, WM_WINDOWPOSCHANGED,
};

use super::to_wide;

pub const RAIL_LOGICAL_WIDTH_DIP: i32 = 48;
pub const WM_APPBAR_CALLBACK: u32 = 0x8065;

/// Manages right-edge screen reservation and fullscreen yielding.
pub struct AppBarManager {
    rail_hwnd: Option<HWND>,
    registered: bool,
    updating: bool,
    taskbar_created_msg: u32,
    pub yield_to_fullscreen: bool,
    pub fullscreen_yielded: bool,
    pub dpi_scale: f64,
    pub last_rail_rect: RECT,
}

impl Default for AppBarManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AppBarManager {
    pub fn new() -> Self {
        let msg_name = to_wide("TaskbarCreated");
        let taskbar_created_msg = unsafe { RegisterWindowMessageW(PCWSTR(msg_name.as_ptr())) };
        Self {
            rail_hwnd: None,
            registered: false,
            updating: false,
            taskbar_created_msg,
            yield_to_fullscreen: true,
            fullscreen_yielded: false,
            dpi_scale: 1.0,
            last_rail_rect: RECT::default(),
        }
    }

    pub fn register(&mut self, rail_hwnd: HWND) {
        if self.registered && self.rail_hwnd == Some(rail_hwnd) {
            return;
        }
        if self.registered {
            self.unregister();
        }
        self.rail_hwnd = Some(rail_hwnd);
        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: rail_hwnd,
            uCallbackMessage: WM_APPBAR_CALLBACK,
            ..Default::default()
        };
        unsafe {
            SHAppBarMessage(ABM_NEW, &mut abd);
        }
        self.registered = true;
    }

    pub fn unregister(&mut self) {
        if !self.registered {
            return;
        }
        if let Some(hwnd) = self.rail_hwnd.take() {
            let mut abd = APPBARDATA {
                cbSize: size_of::<APPBARDATA>() as u32,
                hWnd: hwnd,
                ..Default::default()
            };
            unsafe {
                SHAppBarMessage(ABM_REMOVE, &mut abd);
            }
        }
        self.registered = false;
    }

    pub fn current_dpi_scale(&self, hwnd: HWND) -> f64 {
        let dpi = unsafe { GetDpiForWindow(hwnd) };
        if dpi > 0 {
            dpi as f64 / 96.0
        } else {
            1.0
        }
    }

    pub fn update_reservation(&mut self, logical_reserve_dip: i32) {
        if !self.registered || self.updating {
            return;
        }
        let Some(hwnd) = self.rail_hwnd else {
            return;
        };
        self.updating = true;
        self.dpi_scale = self.current_dpi_scale(hwnd).max(0.75);

        let mut hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        if hmon.0.is_null() {
            hmon = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
        }
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let ok = unsafe { GetMonitorInfoW(hmon, &mut mi).as_bool() };
        if !ok {
            self.updating = false;
            return;
        }

        let mon_w = (mi.rcMonitor.right - mi.rcMonitor.left).max(640);
        let max_reserve = (mon_w as f64 * 0.60).round() as i32;
        let rail_px = ((RAIL_LOGICAL_WIDTH_DIP as f64) * self.dpi_scale).round() as i32;
        let reserve_px = (((logical_reserve_dip as f64) * self.dpi_scale).round() as i32)
            .clamp(rail_px.max(36), max_reserve.max(rail_px));

        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uEdge: ABE_RIGHT,
            rc: RECT {
                left: mi.rcMonitor.right - reserve_px,
                top: mi.rcMonitor.top,
                right: mi.rcMonitor.right,
                bottom: mi.rcMonitor.bottom,
            },
            ..Default::default()
        };

        unsafe {
            SHAppBarMessage(ABM_QUERYPOS, &mut abd);
            abd.rc.left = abd.rc.right - reserve_px;
            SHAppBarMessage(ABM_SETPOS, &mut abd);
        }

        let rail_rect = RECT {
            left: abd.rc.right - rail_px.max(36),
            top: abd.rc.top,
            right: abd.rc.right,
            bottom: abd.rc.bottom,
        };
        self.last_rail_rect = rail_rect;

        let z = if self.fullscreen_yielded {
            HWND_BOTTOM
        } else {
            HWND_TOPMOST
        };
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(z),
                rail_rect.left,
                rail_rect.top,
                rail_rect.right - rail_rect.left,
                rail_rect.bottom - rail_rect.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        self.updating = false;
    }

    pub fn compute_panel_rect(&self, panel_logical_dip: i32) -> RECT {
        let scale = self.dpi_scale.max(0.75);
        let panel_px = ((panel_logical_dip as f64) * scale).round() as i32;
        let rail = self.last_rail_rect;
        let left = (rail.left - panel_px).max(0);
        RECT {
            left,
            top: rail.top,
            right: rail.left,
            bottom: rail.bottom,
        }
    }

    pub fn position_panel(&self, panel_hwnd: HWND, panel_logical_dip: i32, show: bool) {
        let rc = self.compute_panel_rect(panel_logical_dip);
        let z = if self.fullscreen_yielded {
            HWND_BOTTOM
        } else {
            HWND_TOPMOST
        };
        let flags = if show {
            SWP_NOACTIVATE | SWP_SHOWWINDOW
        } else {
            SWP_NOACTIVATE
        };
        unsafe {
            let _ = SetWindowPos(
                panel_hwnd,
                Some(z),
                rc.left,
                rc.top,
                (rc.right - rc.left).max(300),
                (rc.bottom - rc.top).max(200),
                flags,
            );
        }
    }

    /// Handles AppBar window messages. Returns `(needs_reposition, fullscreen_changed)`.
    pub fn handle_message(&mut self, msg: u32, wparam: WPARAM, lparam: LPARAM) -> (bool, Option<bool>) {
        if self.taskbar_created_msg != 0 && msg == self.taskbar_created_msg {
            if let Some(hwnd) = self.rail_hwnd {
                self.registered = false;
                self.register(hwnd);
                return (true, None);
            }
        }
        if !self.registered {
            return (false, None);
        }
        let Some(hwnd) = self.rail_hwnd else {
            return (false, None);
        };
        if msg == WM_ACTIVATE {
            let mut abd = APPBARDATA {
                cbSize: size_of::<APPBARDATA>() as u32,
                hWnd: hwnd,
                ..Default::default()
            };
            unsafe {
                SHAppBarMessage(ABM_ACTIVATE, &mut abd);
            }
        } else if msg == WM_WINDOWPOSCHANGED && !self.updating {
            let mut abd = APPBARDATA {
                cbSize: size_of::<APPBARDATA>() as u32,
                hWnd: hwnd,
                ..Default::default()
            };
            unsafe {
                SHAppBarMessage(ABM_WINDOWPOSCHANGED, &mut abd);
            }
        } else if msg == WM_APPBAR_CALLBACK {
            let notify = wparam.0 as u32;
            if notify == ABN_POSCHANGED || notify == ABN_STATECHANGE {
                return (true, None);
            } else if notify == ABN_FULLSCREENAPP {
                let entering = lparam.0 != 0;
                let should_yield = self.yield_to_fullscreen && entering;
                if self.fullscreen_yielded != should_yield {
                    self.fullscreen_yielded = should_yield;
                    let z = if should_yield { HWND_BOTTOM } else { HWND_TOPMOST };
                    unsafe {
                        let _ = SetWindowPos(
                            hwnd,
                            Some(z),
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                        );
                    }
                    return (false, Some(should_yield));
                }
            }
        }
        (false, None)
    }
}

impl Drop for AppBarManager {
    fn drop(&mut self) {
        self.unregister();
    }
}
