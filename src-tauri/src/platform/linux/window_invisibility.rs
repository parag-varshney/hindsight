// Linux window management stub
// Full implementation would require Wayland/X11 specific code paths.

use std::sync::OnceLock;

static WINDOW_ID: OnceLock<u32> = OnceLock::new();

/// Create a window - actual window is created by Tauri
pub fn create_invisible_overlay_window(
    _x: i32,
    _y: i32,
    _width: i32,
    _height: i32,
) -> Result<u32, Box<dyn std::error::Error>> {
    let id = 1;
    let _ = WINDOW_ID.set(id);
    Ok(id)
}

/// Apply standard window style (no-op on Linux, handled by Tauri config)
pub fn make_window_invisible(_window_id: u32) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

/// Set click-through mode (not implemented on Linux)
pub fn set_click_through(_window_id: u32, _enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

/// Move window (handled by Tauri)
pub fn move_window(_window_id: u32, _x: i32, _y: i32) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

/// Get window ID
pub fn get_overlay_window_id() -> Option<u32> {
    WINDOW_ID.get().copied()
}

/// Show/hide window (handled by Tauri)
pub fn set_overlay_visibility(_visible: bool) {}