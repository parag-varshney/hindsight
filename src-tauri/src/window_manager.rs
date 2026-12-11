use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder, Position, PhysicalPosition};
use std::os::raw::c_void;

static MAIN_WINDOW_LABEL: &str = "main";

/// Initialize the window manager
pub fn init(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("[WINDOW_MANAGER] init called");
    
    // Get or create the main window
    let window = if let Some(window) = app_handle.get_webview_window(MAIN_WINDOW_LABEL) {
        eprintln!("[WINDOW_MANAGER] Main window already exists, applying standard style...");
        window
    } else {
        eprintln!("[WINDOW_MANAGER] Creating main window...");
        let window = create_main_window(app_handle)?;
        eprintln!("[WINDOW_MANAGER] Main window created");
        window
    };
    
    // Apply platform-specific standard style
    eprintln!("[WINDOW_MANAGER] Applying platform standard style...");
    apply_platform_style(&window)?;
    eprintln!("[WINDOW_MANAGER] Platform standard style applied");
    
    // Load and restore saved window position
    restore_window_position(&window)?;
    
    Ok(())
}

/// Create the main compact window
fn create_main_window(app_handle: &AppHandle) -> Result<tauri::WebviewWindow, Box<dyn std::error::Error>> {
    // Get primary monitor size for initial positioning
    let monitor = app_handle.primary_monitor()?.ok_or("No primary monitor")?;
    let size = monitor.size();
    let scale = monitor.scale_factor();

    let width = 420.0;
    let height = 600.0;
    let x = (size.width as f64 / scale) - width - 20.0;
    let y = 20.0;

    // Create window with Tauri
    let window = WebviewWindowBuilder::new(
        app_handle,
        MAIN_WINDOW_LABEL,
        tauri::WebviewUrl::App("/".into()),
    )
    .title("Hindsight")
    .inner_size(width, height)
    .position(x, y)
    .decorations(true)
    .transparent(false)
    .always_on_top(false)
    .skip_taskbar(false)
    .visible(false) // Start hidden for background mode
    .resizable(false)
    .focused(true)
    .build()?;

    Ok(window)
}

/// Apply platform-specific standard window style
fn apply_platform_style(window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    {
        use crate::platform::macos::window_invisibility::{apply_standard_window_style, ns_window_from_raw};

        match window.ns_window() {
            Ok(ns_window_ptr) => {
                eprintln!("[DEBUG] Got NSWindow pointer: {:p}", ns_window_ptr);
                if !ns_window_ptr.is_null() {
                    if let Some(ns_window) = ns_window_from_raw(ns_window_ptr) {
                        eprintln!("[DEBUG] Successfully created Retained<NSWindow>");
                        apply_standard_window_style(&ns_window);
                        eprintln!("[DEBUG] Applied macOS standard window style");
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
        use crate::platform::windows::window_invisibility::apply_standard_window_style;

        if let Ok(hwnd) = window.hwnd() {
            if hwnd.0 != 0 {
                apply_standard_window_style(hwnd)?;
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        // Linux handled via Tauri config
    }

    Ok(())
}

/// Get the main window
pub fn get_main_window(app_handle: &AppHandle) -> Option<tauri::WebviewWindow> {
    app_handle.get_webview_window(MAIN_WINDOW_LABEL)
}

/// Show the main window
pub fn show_main_window(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = get_main_window(app_handle) {
        window.show()?;
        window.set_focus()?;
        save_window_position(&window)?;
    }
    Ok(())
}

/// Hide the main window
pub fn hide_main_window(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = get_main_window(app_handle) {
        window.hide()?;
        save_window_position(&window)?;
    }
    Ok(())
}

/// Toggle main window visibility
pub fn toggle_main_window(app_handle: &AppHandle) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(window) = get_main_window(app_handle) {
        let visible = window.is_visible()?;
        if visible {
            window.hide()?;
        } else {
            window.show()?;
            window.set_focus()?;
        }
        save_window_position(&window)?;
        Ok(!visible)
    } else {
        // Create window if it doesn't exist
        let window = create_main_window(app_handle)?;
        apply_platform_style(&window)?;
        window.show()?;
        window.set_focus()?;
        save_window_position(&window)?;
        Ok(true)
    }
}

/// Move window to position
pub fn move_window(app_handle: &AppHandle, x: f64, y: f64) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = get_main_window(app_handle) {
        window.set_position(Position::Physical(PhysicalPosition { 
            x: x as i32, 
            y: y as i32 
        }))?;
        save_window_position(&window)?;
    }
    Ok(())
}

/// Save window position to config
fn save_window_position(window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    let position = window.outer_position()?;
    let monitor = window.current_monitor()?.ok_or("No monitor")?;
    let scale = monitor.scale_factor();
    
    // Save logical position (independent of scale factor)
    let logical_x = position.x as f64 / scale;
    let logical_y = position.y as f64 / scale;
    
    crate::config::save_window_position(logical_x, logical_y)?;
    Ok(())
}

/// Restore window position from config
fn restore_window_position(window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    if let Some((x, y)) = crate::config::load_window_position()? {
        let monitor = window.current_monitor()?.ok_or("No monitor")?;
        let scale = monitor.scale_factor();
        
        let physical_x = (x * scale) as i32;
        let physical_y = (y * scale) as i32;
        
        // Ensure window is within screen bounds
        let monitor_size = monitor.size();
        let window_size = window.outer_size()?;
        
        let max_x = monitor_size.width as i32 - window_size.width as i32;
        let max_y = monitor_size.height as i32 - window_size.height as i32;
        
        let clamped_x = physical_x.clamp(0, max_x);
        let clamped_y = physical_y.clamp(0, max_y);
        
        window.set_position(Position::Physical(PhysicalPosition { 
            x: clamped_x, 
            y: clamped_y 
        }))?;
    }
    Ok(())
}

/// Set click-through mode
pub fn set_click_through(app_handle: &AppHandle, enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    {
        use crate::platform::macos::window_invisibility::{set_click_through as mac_set_click_through, ns_window_from_raw};

        if let Some(window) = get_main_window(app_handle) {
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

        if let Some(window) = get_main_window(app_handle) {
            if let Ok(hwnd) = window.hwnd() {
                if hwnd.0 != 0 {
                    win_set_click_through(hwnd, enabled)?;
                }
            }
        }
    }

    Ok(())
}

/// Set always-on-top state
pub fn set_always_on_top(app_handle: &AppHandle, enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = get_main_window(app_handle) {
        window.set_always_on_top(enabled)?;
    }
    Ok(())
}