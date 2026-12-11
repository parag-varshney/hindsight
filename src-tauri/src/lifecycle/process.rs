// Process lifecycle and single instance management

use tauri::{AppHandle, Manager};
use std::sync::Mutex;
use std::sync::OnceLock;

static INSTANCE_LOCK: OnceLock<Mutex<bool>> = OnceLock::new();

pub async fn ensure_single_instance(app_handle: &tauri::AppHandle) -> Result<(), String> {
    let lock = INSTANCE_LOCK.get_or_init(|| Mutex::new(false));
    let mut locked = lock.lock().map_err(|e| e.to_string())?;
    
    if *locked {
        return Err("Application is already running".to_string());
    }
    
    *locked = true;
    Ok(())
}

/// Initialize single instance handling
pub fn init_single_instance(app_handle: &tauri::AppHandle) -> Result<(), String> {
    // The tauri-plugin-single-instance handles this automatically
    Ok(())
}

/// Request graceful shutdown
pub fn request_shutdown(app_handle: &tauri::AppHandle) {
    app_handle.exit(0);
}

/// Get current process ID
pub fn get_pid() -> u32 {
    std::process::id()
}