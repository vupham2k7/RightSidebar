//! Global Windows hotkeys (`Alt+S` and `Alt+G`).

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_NOREPEAT,
};

pub const HOTKEY_TOGGLE_PANEL: i32 = 1;
pub const HOTKEY_TOGGLE_GEMINI: i32 = 2;

const VK_S: u32 = 0x53;
const VK_G: u32 = 0x47;

pub fn register_defaults(hwnd: HWND) {
    unsafe {
        let _ = RegisterHotKey(Some(hwnd), HOTKEY_TOGGLE_PANEL, MOD_ALT | MOD_NOREPEAT, VK_S);
        let _ = RegisterHotKey(Some(hwnd), HOTKEY_TOGGLE_GEMINI, MOD_ALT | MOD_NOREPEAT, VK_G);
    }
}

pub fn unregister_defaults(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_TOGGLE_PANEL);
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_TOGGLE_GEMINI);
    }
}
