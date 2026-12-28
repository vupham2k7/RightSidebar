//! Windows 11 DWM dark mode, corner rounding, and backdrop materials.

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::BOOL;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
};

use super::to_wide;

pub fn is_windows_dark_mode() -> bool {
    let subkey = to_wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value_name = to_wide("AppsUseLightTheme");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            windows::core::PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return true;
        }
        let mut data: u32 = 1;
        let mut size = size_of::<u32>() as u32;
        let status = RegQueryValueExW(
            hkey,
            windows::core::PCWSTR(value_name.as_ptr()),
            None,
            None,
            Some(&mut data as *mut u32 as *mut u8),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if status.is_ok() {
            data == 0
        } else {
            true
        }
    }
}

pub fn resolve_dark(theme_mode: &str) -> bool {
    match theme_mode {
        "dark" => true,
        "light" => false,
        _ => is_windows_dark_mode(),
    }
}

pub fn apply_backdrop(hwnd: HWND, theme_mode: &str, backdrop_mode: &str, round_corners: bool) {
    let dark = resolve_dark(theme_mode);
    let dark_val: BOOL = BOOL::from(dark);
    let corner: i32 = if round_corners { 2 } else { 1 }; // DWMWCP_ROUND / DWMWCP_DONOTROUND
    let backdrop: i32 = match backdrop_mode {
        "solid" => 1,    // DWMSBT_NONE
        "mica" => 2,     // DWMSBT_MAINWINDOW
        "mica_alt" => 4, // DWMSBT_TABBEDWINDOW
        _ => 3,          // DWMSBT_TRANSIENTWINDOW (Acrylic)
    };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const BOOL as *const c_void,
            size_of::<BOOL>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );
    }
}
