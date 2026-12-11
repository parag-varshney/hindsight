// Platform-specific window invisibility implementations

#[cfg(target_os = "macos")]
pub mod macos {
    pub mod window_invisibility;
}

#[cfg(target_os = "windows")]
pub mod windows {
    pub mod window_invisibility;
}

#[cfg(target_os = "linux")]
pub mod linux {
    pub mod window_invisibility;
}

// Unified interface
#[cfg(target_os = "macos")]
pub use macos::window_invisibility::*;

#[cfg(target_os = "windows")]
pub use windows::window_invisibility::*;

#[cfg(target_os = "linux")]
pub use linux::window_invisibility::*;

// Fallback for unsupported platforms
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub mod fallback {
    use std::error::Error;

    pub fn create_invisible_overlay_window(
        _x: f64,
        _y: f64,
        _width: f64,
        _height: f64,
    ) -> Result<u32, Box<dyn Error>> {
        Err("Unsupported platform".into())
    }

    pub fn make_window_invisible(_window_id: u32) -> Result<(), Box<dyn Error>> {
        Err("Unsupported platform".into())
    }

    pub fn set_click_through(_window_id: u32, _enabled: bool) -> Result<(), Box<dyn Error>> {
        Err("Unsupported platform".into())
    }

    pub fn move_window(_window_id: u32, _x: i32, _y: i32) -> Result<(), Box<dyn Error>> {
        Err("Unsupported platform".into())
    }

    pub fn get_overlay_window() -> Option<u32> {
        None
    }

    pub fn set_overlay_visibility(_visible: bool) {}
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub use fallback::*;