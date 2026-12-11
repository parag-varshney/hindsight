use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, MonitorFromWindow, SetWindowDisplayAffinity, SetWindowLongPtrW,
    SetWindowPos, GWL_EXSTYLE, GWL_STYLE, HWND_TOPMOST, MONITOR_DEFAULTTONEAREST,
    SWP_NOSIZE, SWP_NOZORDER, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};
use std::sync::OnceLock;

static OVERLAY_HWND: OnceLock<HWND> = OnceLock::new();

/// Create an invisible overlay window on Windows
/// Uses WDA_EXCLUDEFROMCAPTURE (Windows 10 2004+) to exclude from screen capture
pub fn create_invisible_overlay_window(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<HWND, Box<dyn std::error::Error>> {
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, RegisterClassExW, WNDCLASSEXW, CS_HREDRAW, CS_VREDRAW,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::core::{PCWSTR, HSTRING};

    unsafe {
        let hinstance = GetModuleHandleW(None)?;

        // Register window class
        let class_name = HSTRING::from("HindsightOverlayClass");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: hinstance.into(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };

        RegisterClassExW(&wc);

        // Extended styles for overlay window
        let ex_style = WS_EX_LAYERED
            | WS_EX_NOACTIVATE
            | WS_EX_TOOLWINDOW
            | WS_EX_TOPMOST
            | WS_EX_TRANSPARENT; // Click-through

        let style = WS_POPUP;

        let hwnd = CreateWindowExW(
            ex_style,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(HSTRING::from("HindsightOverlay").as_ptr()),
            style,
            x,
            y,
            width,
            height,
            None,
            None,
            hinstance,
            None,
        )?;

        // CRITICAL: Exclude from screen capture (Windows 10 2004+)
        // WDA_EXCLUDEFROMCAPTURE prevents window from appearing in screen sharing
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)?;

        // Make window transparent for click-through
        // Note: WS_EX_TRANSPARENT in ex_style handles click-through
        // For layered window with alpha, use:
        // SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA)?;

        // Store reference
        let _ = OVERLAY_HWND.set(hwnd);

        // Show window
        windows::Win32::UI::WindowsAndMessaging::ShowWindow(hwnd, 8); // SW_SHOWNOACTIVATE

        Ok(hwnd)
    }
}

/// Make an existing window invisible to screen sharing
pub fn make_window_invisible(hwnd: HWND) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)?;
    }
    Ok(())
}

/// Re-enable screen capture for window
pub fn make_window_capturable(hwnd: HWND) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        SetWindowDisplayAffinity(hwnd, WDA_NONE)?;
    }
    Ok(())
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

/// Show/hide the overlay window
pub fn set_overlay_visibility(visible: bool) {
    if let Some(hwnd) = get_overlay_hwnd() {
        unsafe {
            windows::Win32::UI::WindowsAndMessaging::ShowWindow(
                hwnd,
                if visible { 8 } else { 0 }, // SW_SHOWNOACTIVATE : SW_HIDE
            );
        }
    }
}

/// Window procedure for the overlay window
extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}