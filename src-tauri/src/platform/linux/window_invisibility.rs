use std::sync::OnceLock;

// Linux window invisibility is complex due to Wayland/X11 differences
// This is a simplified implementation - real implementation would need
// platform detection and separate Wayland/X11 code paths

static OVERLAY_WINDOW_ID: OnceLock<u32> = OnceLock::new();

/// Create an invisible overlay window on Linux
/// Note: Full implementation requires platform-specific code (Wayland vs X11)
pub fn create_invisible_overlay_window(
    _x: i32,
    _y: i32,
    _width: i32,
    _height: i32,
) -> Result<u32, Box<dyn std::error::Error>> {
    // For Wayland: Use zwlr_foreign_toplevel_handle_v1 with app_id exclusion
    // For X11: Use _NET_WM_WINDOW_TYPE_DOCK | _NET_WM_STATE_SKIP_TASKBAR | _NET_WM_STATE_SKIP_PAGER
    // Tauri's WebView handles window creation; we configure it via Tauri config

    // Return a dummy ID for now - actual window is created by Tauri
    // and configured via window config in tauri.conf.json
    let id = 1;
    let _ = OVERLAY_WINDOW_ID.set(id);
    Ok(id)
}

/// Make window invisible to screen sharing (Wayland)
#[cfg(target_os = "linux")]
pub fn make_window_invisible_wayland(_window_id: u32) -> Result<(), Box<dyn std::error::Error>> {
    // Wayland: Use ext-session-lock or zwlr_foreign_toplevel_handle_v1
    // to mark window as not capturable
    // This requires compositor support (GNOME, KDE, wlroots-based)
    Ok(())
}

/// Make window invisible to screen sharing (X11)
#[cfg(target_os = "linux")]
pub fn make_window_invisible_x11(_window_id: u32) -> Result<(), Box<dyn std::error::Error>> {
    // X11: Set window properties
    // _NET_WM_WINDOW_TYPE = _NET_WM_WINDOW_TYPE_DOCK
    // _NET_WM_STATE = _NET_WM_STATE_SKIP_TASKBAR | _NET_WM_STATE_SKIP_PAGER | _NET_WM_STATE_ABOVE
    // override_redirect = True
    Ok(())
}

/// Set click-through mode
pub fn set_click_through(_window_id: u32, _enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    // X11: Set input shape to empty region for click-through
    // Wayland: Not directly supported, use input regions
    Ok(())
}

/// Move window
pub fn move_window(_window_id: u32, _x: i32, _y: i32) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

/// Get overlay window ID
pub fn get_overlay_window_id() -> Option<u32> {
    OVERLAY_WINDOW_ID.get().copied()
}

/// Show/hide overlay
pub fn set_overlay_visibility(_visible: bool) {
    // Handled by Tauri frontend
}