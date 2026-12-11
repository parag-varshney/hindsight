use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};
use std::os::raw::c_void;

static OVERLAY_WINDOW_LABEL: &str = "overlay";

/// Initialize the window manager and create the overlay window
pub fn init(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("[WINDOW_MANAGER] init called");
    
    // Get or create the overlay window
    let window = if let Some(window) = app_handle.get_webview_window(OVERLAY_WINDOW_LABEL) {
        eprintln!("[WINDOW_MANAGER] Overlay window already exists, applying invisibility...");
        window
    } else {
        eprintln!("[WINDOW_MANAGER] Creating overlay window...");
        let window = create_overlay_window(app_handle)?;
        eprintln!("[WINDOW_MANAGER] Overlay window created");
        window
    };
    
    // Apply platform-specific invisibility (do this every time, not just on creation)
    eprintln!("[WINDOW_MANAGER] Applying platform invisibility...");
    apply_platform_invisibility(&window)?;
    eprintln!("[WINDOW_MANAGER] Platform invisibility applied");
    
    Ok(())
}

/// Create the invisible overlay window
fn create_overlay_window(app_handle: &AppHandle) -> Result<WebviewWindow, Box<dyn std::error::Error>> {
    // Get primary monitor size for initial positioning
    let monitor = app_handle.primary_monitor()?.ok_or("No primary monitor")?;
    let size = monitor.size();
    let scale = monitor.scale_factor();

    let width = 400.0;
    let height = 600.0;
    let x = (size.width as f64 / scale) - width - 20.0;
    let y = 20.0;

    // Create window with Tauri
    let window = WebviewWindowBuilder::new(
        app_handle,
        OVERLAY_WINDOW_LABEL,
        tauri::WebviewUrl::App("/overlay".into()),
    )
    .title("Hindsight Overlay")
    .inner_size(width, height)
    .position(x, y)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .visible(false) // Start hidden
    .resizable(false)
    .focused(false)
    .build()?;

    Ok(window)
}

/// Apply platform-specific window invisibility settings
fn apply_platform_invisibility(window: &WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    {
        use crate::platform::macos::window_invisibility::{make_window_invisible, ns_window_from_raw};

        // Get the NSWindow from the Tauri window
        // In Tauri v2, ns_window() returns Result<*mut c_void>
        match window.ns_window() {
            Ok(ns_window_ptr) => {
                eprintln!("[DEBUG] Got NSWindow pointer: {:p}", ns_window_ptr);
                if !ns_window_ptr.is_null() {
                    if let Some(ns_window) = ns_window_from_raw(ns_window_ptr) {
                        eprintln!("[DEBUG] Successfully created Retained<NSWindow>");
                        make_window_invisible(&ns_window);
                        eprintln!("[DEBUG] Applied macOS invisibility settings");
                    } else {
                        eprintln!("[ERROR] Failed to create Retained<NSWindow> from pointer");
                    }
                } else {
                    eprintln!("[ERROR] NSWindow pointer is null");
                }
            }
            Err(e) => {
                eprintln!("[ERROR] Failed to get NSWindow: {}", e);
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use crate::platform::windows::window_invisibility::make_window_invisible;
        use windows::Win32::Foundation::HWND;

        if let Ok(hwnd) = window.hwnd() {
            // Tauri v2 returns Result<HWND>
            if hwnd.0 != 0 {
                make_window_invisible(hwnd)?;
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        // Linux handled via Tauri config (Wayland/X11 properties)
    }

    Ok(())
}

/// Get the overlay window
pub fn get_overlay_window(app_handle: &AppHandle) -> Option<WebviewWindow> {
    app_handle.get_webview_window(OVERLAY_WINDOW_LABEL)
}

/// Show the overlay window
pub fn show_overlay(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = get_overlay_window(app_handle) {
        window.show()?;
        window.set_focus()?;
    }
    Ok(())
}

/// Hide the overlay window
pub fn hide_overlay(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = get_overlay_window(app_handle) {
        window.hide()?;
    }
    Ok(())
}

/// Toggle overlay visibility
pub fn toggle_overlay(app_handle: &AppHandle) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(window) = get_overlay_window(app_handle) {
        let visible = window.is_visible()?;
        if visible {
            window.hide()?;
        } else {
            window.show()?;
        }
        Ok(!visible)
    } else {
        create_overlay_window(app_handle)?;
        Ok(true)
    }
}

/// Move overlay window
pub fn move_overlay(app_handle: &AppHandle, x: f64, y: f64) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = get_overlay_window(app_handle) {
        window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { 
            x: x as i32, 
            y: y as i32 
        }))?;
    }
    Ok(())
}

/// Set click-through mode
pub fn set_click_through(app_handle: &AppHandle, enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    {
        use crate::platform::macos::window_invisibility::{set_click_through as mac_set_click_through, ns_window_from_raw};

        if let Some(window) = get_overlay_window(app_handle) {
            if let Ok(ns_window_ptr) = window.ns_window() {
                if !ns_window_ptr.is_null() {
                    if let Some(ns_window) = ns_window_from_raw(ns_window_ptr) {
                        mac_set_click_through(&ns_window, enabled);
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use crate::platform::windows::window_invisibility::set_click_through as win_set_click_through;
        use windows::Win32::Foundation::HWND;

        if let Some(window) = get_overlay_window(app_handle) {
            if let Ok(hwnd) = window.hwnd() {
                if hwnd.0 != 0 {
                    win_set_click_through(hwnd, enabled)?;
                }
            }
        }
    }

    Ok(())
}