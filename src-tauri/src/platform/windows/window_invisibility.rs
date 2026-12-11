// Windows window management
// Note: Screen-sharing evasion code removed per requirements.
// This module now only provides standard window management utilities.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, MonitorFromWindow, SetWindowLongPtrW,
    SetWindowPos, GWL_EXSTYLE, GWL_STYLE, HWND_TOPMOST, MONITOR_DEFAULTTONEAREST,
    SWP_NOSIZE, SWP_NOZORDER, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WS_OVERLAPPEDWINDOW,
    WS_VISIBLE,
};
use std::sync::OnceLock;

static OVERLAY_HWND: OnceLock<HWND> = OnceLock::new();

/// Apply standard window style for the Hindsight compact window
pub fn apply_standard_window_style(hwnd: HWND) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        // Remove transparent/click-through styles, add standard window styles
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new_ex_style = ex_style
            & !(WS_EX_LAYERED as isize)
            & !(WS_EX_TRANSPARENT as isize)
            & !(WS_EX_TOOLWINDOW as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);

        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let new_style = (style | WS_OVERLAPPEDWINDOW as isize) & !(WS_POPUP as isize);
        SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);

        // Ensure window is visible
        windows::Win32::UI::WindowsAndMessaging::ShowWindow(hwnd, 5); // SW_SHOW

        Ok(())
    }
}

/// Apply standard window style (alias for make_window_invisible to maintain compatibility)
pub fn make_window_invisible(hwnd: HWND) -> Result<(), Box<dyn std::error::Error>> {
    apply_standard_window_style(hwnd)
}

/// Set click-through mode
pub fn set_click_through(hwnd: HWND, enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new_ex_style = if enabled {
            ex_style | WS_EX_TRANSPARENT as isize
        } else {
            ex_style & !(WS_EX_TRANSPARENT as isize)
        };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);
    }
    Ok(())
}

/// Move window to position
pub fn move_window(hwnd: HWND, x: i32, y: i32) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER)?;
    }
    Ok(())
}

/// Get the overlay window handle
pub fn get_overlay_hwnd() -> Option<HWND> {
    OVERLAY_HWND.get().copied()
}

/// Show/hide the window
pub fn set_overlay_visibility(hwnd: HWND, visible: bool) {
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::ShowWindow(
            hwnd,
            if visible { 5 } else { 0 }, // SW_SHOW : SW_HIDE
        );
    }
}

/// Window procedure for the window
extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}